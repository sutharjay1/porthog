//! Reads sockets and processes through the Windows API.

use std::collections::HashMap;
use std::ffi::c_void;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::ptr::null_mut;

use windows_sys::Wdk::System::SystemInformation::{
    NtQuerySystemInformation, SystemProcessInformation,
};
use windows_sys::Wdk::System::Threading::{
    NtQueryInformationProcess, ProcessBasicInformation, ProcessCommandLineInformation,
};
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, LocalFree, UNICODE_STRING};
use windows_sys::Win32::NetworkManagement::IpHelper::{
    GAA_FLAG_INCLUDE_GATEWAYS, GAA_FLAG_SKIP_ANYCAST, GAA_FLAG_SKIP_DNS_SERVER,
    GAA_FLAG_SKIP_MULTICAST, GetAdaptersAddresses, GetExtendedTcpTable, IF_TYPE_PPP,
    IF_TYPE_PROP_VIRTUAL, IF_TYPE_TUNNEL, IP_ADAPTER_ADDRESSES_LH, MIB_TCP_STATE_ESTAB,
    MIB_TCP_STATE_LISTEN, MIB_TCP6ROW_OWNER_PID, MIB_TCPROW_OWNER_PID, TCP_TABLE_OWNER_PID_ALL,
};
use windows_sys::Win32::NetworkManagement::Ndis::IfOperStatusUp;
use windows_sys::Win32::Networking::WinSock::{SOCKADDR_IN, SOCKADDR_IN6};
use windows_sys::Win32::Storage::FileSystem::{
    GetFileVersionInfoSizeW, GetFileVersionInfoW, VS_FIXEDFILEINFO, VerQueryValueW,
};
use windows_sys::Win32::System::Console::{
    CONSOLE_SCREEN_BUFFER_INFO, ENABLE_VIRTUAL_TERMINAL_PROCESSING, GetConsoleMode,
    GetConsoleScreenBufferInfo, GetStdHandle, STD_OUTPUT_HANDLE, SetConsoleMode,
};
use windows_sys::Win32::System::Diagnostics::Debug::ReadProcessMemory;
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows_sys::Win32::System::Threading::{
    OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_VM_READ, QueryFullProcessImageNameW,
};
use windows_sys::Win32::UI::Shell::CommandLineToArgvW;

use super::{Address, Connection, Listener, Listening, Usage, is_for_others};

const AF_INET: u32 = 2;
const AF_INET6: u32 = 23;
/// Windows counts time in steps of 100 nanoseconds, from the year 1601.
const NANOS_PER_TICK: u64 = 100;
const TICKS_PER_SECOND: u64 = 10_000_000;
const SECONDS_FROM_1601_TO_1970: u64 = 11_644_473_600;

/// Windows names the owner of every port, so none are hidden.
pub fn listening() -> Listening {
    let ipv4 = tcp_table::<MIB_TCPROW_OWNER_PID>(AF_INET);
    let ipv6 = tcp_table::<MIB_TCP6ROW_OWNER_PID>(AF_INET6);
    let ipv4 = ipv4.iter().map(|row| {
        let address = |ip: u32| IpAddr::from(Ipv4Addr::from(ip.to_ne_bytes()));
        (
            row.dwOwningPid,
            row.dwState,
            end(address(row.dwLocalAddr), row.dwLocalPort),
            end(address(row.dwRemoteAddr), row.dwRemotePort),
        )
    });
    let ipv6 = ipv6.iter().map(|row| {
        let address = |ip: [u8; 16]| Ipv6Addr::from(ip).to_canonical();
        (
            row.dwOwningPid,
            row.dwState,
            end(address(row.ucLocalAddr), row.dwLocalPort),
            end(address(row.ucRemoteAddr), row.dwRemotePort),
        )
    });

    let mut processes: HashMap<i32, Vec<Listener>> = HashMap::new();
    let mut connections = Vec::new();
    for (pid, state, local, remote) in ipv4.chain(ipv6) {
        let pid = pid as i32;
        match state as i32 {
            MIB_TCP_STATE_LISTEN => processes.entry(pid).or_default().push(Listener {
                port: local.port(),
                address: local.ip(),
            }),
            MIB_TCP_STATE_ESTAB => connections.push(Connection {
                local,
                remote,
                pids: vec![pid],
            }),
            _ => {}
        }
    }
    Listening {
        processes: processes.into_iter().collect(),
        hidden: Vec::new(),
        connections,
    }
}

/// The port is two bytes in network order, inside a larger number.
fn end(address: IpAddr, port: u32) -> SocketAddr {
    SocketAddr::new(address, u16::from_be(port as u16))
}

/// The addresses of every network that is up. Asks nobody but the system.
pub fn addresses() -> Vec<Address> {
    let flags = GAA_FLAG_INCLUDE_GATEWAYS
        | GAA_FLAG_SKIP_ANYCAST
        | GAA_FLAG_SKIP_DNS_SERVER
        | GAA_FLAG_SKIP_MULTICAST;
    let mut size = 32 * 1024;
    // The list can grow between two calls.
    for _ in 0..5 {
        let mut buffer = vec![0u64; (size as usize).div_ceil(8)];
        let first = buffer.as_mut_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>();
        // SAFETY: the buffer is at least `size` bytes long. Zero asks for
        // IPv4 and IPv6.
        if unsafe { GetAdaptersAddresses(0, flags, null_mut(), first, &mut size) } == 0 {
            // SAFETY: Windows filled in the list, and the buffer holds it.
            return unsafe { read_adapters(first) };
        }
    }
    Vec::new()
}

/// # Safety
/// `next` must be null or start a list from `GetAdaptersAddresses` that is
/// still in memory.
unsafe fn read_adapters(mut next: *const IP_ADAPTER_ADDRESSES_LH) -> Vec<Address> {
    let mut found = Vec::new();
    // SAFETY: every pointer in the list is null or leads to the next entry,
    // and the family says which struct an address is.
    unsafe {
        while let Some(adapter) = next.as_ref() {
            next = adapter.Next;
            let vpn = [IF_TYPE_PPP, IF_TYPE_PROP_VIRTUAL, IF_TYPE_TUNNEL].contains(&adapter.IfType);
            // Hyper-V, WSL and other virtual machines have networks that no
            // other device is on. Those lead nowhere, so they have no gateway.
            let leads_on = !adapter.FirstGatewayAddress.is_null();
            if adapter.OperStatus != IfOperStatusUp || !(vpn || leads_on) {
                continue;
            }
            let mut unicast = adapter.FirstUnicastAddress;
            while let Some(entry) = unicast.as_ref() {
                unicast = entry.Next;
                let address = entry.Address.lpSockaddr;
                let Some(family) = address.as_ref().map(|address| address.sa_family) else {
                    continue;
                };
                let ip = match u32::from(family) {
                    AF_INET => {
                        let address = &*address.cast::<SOCKADDR_IN>();
                        IpAddr::from(address.sin_addr.S_un.S_addr.to_ne_bytes())
                    }
                    AF_INET6 => {
                        let address = &*address.cast::<SOCKADDR_IN6>();
                        IpAddr::from(address.sin6_addr.u.Byte)
                    }
                    _ => continue,
                };
                if is_for_others(ip) {
                    found.push(Address { ip, vpn });
                }
            }
        }
    }
    found
}

/// Every TCP socket. `Row` must be the row that goes with `family`.
fn tcp_table<Row: Copy>(family: u32) -> Vec<Row> {
    let mut size = 16 * 1024;
    // The table can grow between two calls.
    for _ in 0..5 {
        let mut table = vec![0u32; (size as usize).div_ceil(4)];
        // SAFETY: the table is at least `size` bytes long.
        let result = unsafe {
            GetExtendedTcpTable(
                table.as_mut_ptr().cast(),
                &mut size,
                0,
                family,
                TCP_TABLE_OWNER_PID_ALL,
                0,
            )
        };
        if result == 0 {
            // The number of rows comes first, then the rows.
            let room = (table.len() - 1) * 4 / size_of::<Row>();
            let count = (table[0] as usize).min(room);
            // SAFETY: Windows filled in this many rows, and they are plain
            // numbers that need no more alignment than the table has.
            return unsafe { std::slice::from_raw_parts(table[1..].as_ptr().cast(), count) }
                .to_vec();
        }
    }
    Vec::new()
}

/// The start of what Windows says about each process.
#[repr(C)]
#[derive(Clone, Copy)]
struct ProcessRecord {
    next: u32,
    threads: u32,
    private_working_set: i64,
    hard_faults: u32,
    most_threads: u32,
    cycles: u64,
    created: i64,
    user_time: i64,
    kernel_time: i64,
    name: UNICODE_STRING,
    priority: i32,
    pid: usize,
    parent: usize,
}

/// Calls `read` for every process. This also covers the processes of the
/// system, which do not open for anyone else.
fn each_process(mut read: impl FnMut(&ProcessRecord)) {
    let mut size = 512 * 1024;
    for _ in 0..5 {
        let mut buffer = vec![0u64; (size as usize).div_ceil(8)];
        let room = (buffer.len() * 8) as u32;
        // SAFETY: the buffer is `room` bytes long.
        let status = unsafe {
            NtQuerySystemInformation(
                SystemProcessInformation,
                buffer.as_mut_ptr().cast(),
                room,
                &mut size,
            )
        };
        if status < 0 {
            // Some room for processes that start in the meantime.
            size = size.max(room) + 64 * 1024;
            continue;
        }
        let mut at = 0;
        while at + size_of::<ProcessRecord>() <= room as usize {
            // SAFETY: the record lies inside the buffer, which outlives the
            // name that the record points to.
            let record = unsafe {
                let start = buffer.as_ptr().cast::<u8>().add(at);
                start.cast::<ProcessRecord>().read_unaligned()
            };
            read(&record);
            if record.next == 0 {
                break;
            }
            at += record.next as usize;
        }
        return;
    }
}

/// The CPU time and memory of every process, in one question to Windows.
pub fn usages(_pids: &[i32]) -> HashMap<i32, Usage> {
    let mut usages = HashMap::new();
    each_process(|record| {
        let usage = Usage {
            cpu_nanos: (record.user_time + record.kernel_time) as u64 * NANOS_PER_TICK,
            // What Task Manager shows as Memory.
            memory: record.private_working_set as u64,
        };
        usages.insert(record.pid as i32, usage);
    });
    usages
}

/// Seconds since 1970 when each process started.
pub fn starts(_pids: &[i32]) -> HashMap<i32, u64> {
    let mut starts = HashMap::new();
    each_process(|record| {
        let seconds = record.created as u64 / TICKS_PER_SECOND;
        if let Some(start) = seconds.checked_sub(SECONDS_FROM_1601_TO_1970) {
            starts.insert(record.pid as i32, start);
        }
    });
    starts
}

/// The process that started each process. Windows keeps the number of a
/// parent that has ended, and can give that number to a newer process.
pub fn parents() -> HashMap<i32, i32> {
    let mut parents = HashMap::new();
    each_process(|record| {
        parents.insert(record.pid as i32, record.parent as i32);
    });
    parents
}

/// A process that Windows let us look into.
struct Process(HANDLE);

impl Process {
    fn open(pid: i32, access: u32) -> Option<Self> {
        // SAFETY: the call takes numbers and returns a handle or null.
        let handle = unsafe { OpenProcess(access, 0, pid as u32) };
        (!handle.is_null()).then_some(Self(handle))
    }

    fn read<T: Copy>(&self, address: usize) -> Option<T> {
        let mut value = std::mem::MaybeUninit::<T>::uninit();
        let place = value.as_mut_ptr().cast();
        // SAFETY: the value is as long as we say, and only used when the call
        // filled all of it. Callers read plain numbers.
        unsafe {
            self.read_bytes(address, place, size_of::<T>())
                .then(|| value.assume_init())
        }
    }

    fn read_text(&self, text: &UNICODE_STRING) -> Option<String> {
        let mut units = vec![0u16; text.Length as usize / 2];
        // SAFETY: the vector holds this many bytes.
        let read = unsafe {
            self.read_bytes(
                text.Buffer as usize,
                units.as_mut_ptr().cast(),
                units.len() * 2,
            )
        };
        read.then(|| String::from_utf16_lossy(&units))
    }

    /// # Safety
    /// `place` must have room for `length` bytes.
    unsafe fn read_bytes(&self, address: usize, place: *mut c_void, length: usize) -> bool {
        // SAFETY: Windows checks the address in the other process itself.
        unsafe {
            ReadProcessMemory(self.0, address as *const c_void, place, length, null_mut()) != 0
        }
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        // SAFETY: the handle came from `OpenProcess`.
        unsafe { CloseHandle(self.0) };
    }
}

/// Windows has no call for this, but every process keeps it at a fixed place
/// in its own memory, the same one on x86-64 and ARM64.
pub fn working_folder(pid: i32) -> Option<String> {
    const PARAMETERS: usize = 0x20;
    const CURRENT_FOLDER: usize = 0x38;

    let process = Process::open(pid, PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ)?;
    // Six numbers. The second one is the address of the process block.
    let mut basic = [0usize; 6];
    // SAFETY: the array is as long as we say.
    let status = unsafe {
        NtQueryInformationProcess(
            process.0,
            ProcessBasicInformation,
            basic.as_mut_ptr().cast(),
            size_of_val(&basic) as u32,
            null_mut(),
        )
    };
    if status < 0 || basic[1] == 0 {
        return None;
    }
    let parameters: usize = process.read(basic[1] + PARAMETERS)?;
    let folder: UNICODE_STRING = process.read(parameters + CURRENT_FOLDER)?;
    let folder = process.read_text(&folder)?;
    // Windows ends it with a backslash, which only `C:\` needs.
    let short = folder.trim_end_matches('\\');
    let folder = if short.ends_with(':') { &folder } else { short };
    (!folder.is_empty()).then(|| folder.to_string())
}

/// The path, or only the file name when the process does not open for us.
pub fn program(pid: i32) -> Option<String> {
    program_path(pid).or_else(|| {
        let mut name = None;
        each_process(|record| {
            if record.pid == pid as usize && !record.name.Buffer.is_null() {
                let length = record.name.Length as usize / 2;
                // SAFETY: the name lies in the buffer that `each_process` holds.
                let units = unsafe { std::slice::from_raw_parts(record.name.Buffer, length) };
                name = Some(String::from_utf16_lossy(units));
            }
        });
        name
    })
}

fn program_path(pid: i32) -> Option<String> {
    let process = Process::open(pid, PROCESS_QUERY_LIMITED_INFORMATION)?;
    let mut path = vec![0u16; 32 * 1024];
    let mut length = path.len() as u32;
    // SAFETY: the path has room for `length` units.
    let read =
        unsafe { QueryFullProcessImageNameW(process.0, 0, path.as_mut_ptr(), &mut length) != 0 };
    read.then(|| String::from_utf16_lossy(&path[..length as usize]))
}

/// The first three numbers of the version that a program's file carries.
pub fn file_version(path: &str) -> Option<[u32; 3]> {
    let path: Vec<u16> = path.encode_utf16().chain([0]).collect();
    // SAFETY: the path and the backslash end with a zero. The buffer is as
    // long as we say, and `info` points into it while we read from it.
    unsafe {
        let size = GetFileVersionInfoSizeW(path.as_ptr(), null_mut());
        let mut buffer = vec![0u32; (size as usize).div_ceil(4)];
        let place = buffer.as_mut_ptr().cast();
        if size == 0 || GetFileVersionInfoW(path.as_ptr(), 0, size, place) == 0 {
            return None;
        }
        let mut info: *mut c_void = null_mut();
        let mut length = 0;
        let root = [u16::from(b'\\'), 0];
        let found = VerQueryValueW(
            buffer.as_ptr().cast(),
            root.as_ptr(),
            &mut info,
            &mut length,
        );
        if found == 0 || (length as usize) < size_of::<VS_FIXEDFILEINFO>() {
            return None;
        }
        let info = info.cast::<VS_FIXEDFILEINFO>().read_unaligned();
        let (first, last) = (info.dwFileVersionMS, info.dwFileVersionLS);
        Some([first >> 16, first & 0xffff, last >> 16])
    }
}

pub fn arguments(pid: i32) -> Vec<String> {
    command_line(pid).map_or(Vec::new(), |line| split(&line))
}

fn command_line(pid: i32) -> Option<Vec<u16>> {
    let process = Process::open(pid, PROCESS_QUERY_LIMITED_INFORMATION)?;
    // The longest command line, and the text's own length and address.
    let mut buffer = vec![0u64; (64 * 1024 + 64) / 8];
    // SAFETY: the buffer is as long as we say. Windows puts the address and
    // length of the text first, and the text itself later in the buffer.
    unsafe {
        let status = NtQueryInformationProcess(
            process.0,
            ProcessCommandLineInformation,
            buffer.as_mut_ptr().cast(),
            (buffer.len() * 8) as u32,
            null_mut(),
        );
        if status < 0 {
            return None;
        }
        let text = buffer.as_ptr().cast::<UNICODE_STRING>().read();
        if text.Buffer.is_null() {
            return None;
        }
        Some(std::slice::from_raw_parts(text.Buffer, text.Length as usize / 2).to_vec())
    }
}

/// A command line is one text on Windows. This splits it as programs do.
fn split(line: &[u16]) -> Vec<String> {
    let line: Vec<u16> = line.iter().copied().chain([0]).collect();
    // Windows would answer with our own path.
    if line[0] == 0 {
        return Vec::new();
    }
    let mut count = 0;
    // SAFETY: the line ends with a zero. Windows returns `count` texts that
    // end with a zero too, in memory that we give back.
    unsafe {
        let parts = CommandLineToArgvW(line.as_ptr(), &mut count);
        if parts.is_null() {
            return Vec::new();
        }
        let arguments = (0..count as usize)
            .map(|index| {
                let part = *parts.add(index);
                let length = (0..).take_while(|at| *part.add(*at) != 0).count();
                String::from_utf16_lossy(std::slice::from_raw_parts(part, length))
            })
            .collect();
        LocalFree(parts.cast());
        arguments
    }
}

pub fn total_memory() -> u64 {
    // SAFETY: the struct is plain numbers, and it says how long it is.
    unsafe {
        let mut status: MEMORYSTATUSEX = std::mem::zeroed();
        status.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
        GlobalMemoryStatusEx(&mut status);
        status.ullTotalPhys
    }
}

/// How many characters fit on one line.
pub fn terminal_width() -> Option<usize> {
    // SAFETY: the call fills in the struct or reports an error.
    unsafe {
        let mut info: CONSOLE_SCREEN_BUFFER_INFO = std::mem::zeroed();
        let read = GetConsoleScreenBufferInfo(GetStdHandle(STD_OUTPUT_HANDLE), &mut info);
        let width = i32::from(info.srWindow.Right) - i32::from(info.srWindow.Left) + 1;
        (read != 0 && width > 0).then_some(width as usize)
    }
}

/// Older consoles print color codes as text until someone turns them on.
pub fn terminal_has_color() -> bool {
    // SAFETY: the calls take a handle and numbers.
    unsafe {
        let output = GetStdHandle(STD_OUTPUT_HANDLE);
        let mut mode = 0;
        GetConsoleMode(output, &mut mode) != 0
            && SetConsoleMode(output, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING) != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_a_command_line() {
        let units: Vec<u16> = r#""C:\Program Files\nodejs\node.exe" server.js "a b""#
            .encode_utf16()
            .collect();
        assert_eq!(
            split(&units),
            [r"C:\Program Files\nodejs\node.exe", "server.js", "a b"]
        );
        assert!(split(&[]).is_empty());
    }

    #[test]
    fn reads_the_version_of_a_program() {
        let version = file_version(r"C:\Windows\System32\cmd.exe").unwrap();
        assert!(version[0] >= 6, "{version:?}");
        assert_eq!(file_version(r"C:\no-such-file.exe"), None);
    }

    #[test]
    fn knows_the_name_of_a_process_that_does_not_open() {
        // The system itself always has this number.
        assert_eq!(program(4).as_deref(), Some("System"));
        assert!(usages(&[4]).contains_key(&4));
    }
}
