//! Reads sockets and processes straight from the macOS kernel.
//!
//! `lsof` and `ps` give the same facts, but starting them takes far longer
//! than asking the kernel.

use std::ffi::CStr;
use std::mem::{size_of, zeroed};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::ptr::null_mut;

use libc::{c_int, c_void};

const PROC_PIDLISTFDS: c_int = 1;
const PROC_PIDTBSDINFO: c_int = 3;
const PROC_PIDVNODEPATHINFO: c_int = 9;
const PROC_PIDFDSOCKETINFO: c_int = 3;
const FD_TYPE_SOCKET: u32 = 2;
const SOCKET_KIND_TCP: i32 = 2;
const TCP_LISTEN: i32 = 1;
const VERSION_IPV6: u8 = 2;

/// Where the fields sit in `struct socket_fdinfo` from `sys/proc_info.h`.
/// The libc crate does not declare that struct.
mod socket_layout {
    pub const SIZE: usize = 792;
    const INFO: usize = 24;
    pub const KIND: usize = INFO + 232;
    const TCP: usize = INFO + 240;
    pub const LOCAL_PORT: usize = TCP + 4;
    pub const VERSION: usize = TCP + 24;
    pub const LOCAL_ADDRESS: usize = TCP + 48;
    pub const STATE: usize = TCP + 80;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Listener {
    pub port: u16,
    pub address: IpAddr,
}

/// What one process has used since it started.
#[derive(Debug, Clone, Copy)]
pub struct Usage {
    pub cpu_nanos: u64,
    /// The number Activity Monitor shows in its Memory column.
    pub memory: u64,
}

pub fn pids() -> Vec<i32> {
    // SAFETY: the first call only asks for a count. The second one gets the
    // real size of the buffer in bytes.
    unsafe {
        let count = libc::proc_listallpids(null_mut(), 0).max(0) as usize;
        // Leave room for processes that start between the two calls.
        let mut pids = vec![0i32; count + 64];
        let bytes = (pids.len() * size_of::<i32>()) as c_int;
        let found = libc::proc_listallpids(pids.as_mut_ptr().cast(), bytes).max(0) as usize;
        pids.truncate(found);
        pids.retain(|pid| *pid > 0);
        pids
    }
}

/// Every TCP socket the process listens on. Empty when the process belongs
/// to another user, because the kernel does not show those.
pub fn listeners(pid: i32) -> Vec<Listener> {
    let mut found = Vec::new();
    for fd in socket_fds(pid) {
        let mut info = [0u8; socket_layout::SIZE];
        // SAFETY: the buffer is as large as the size passed along with it.
        let read = unsafe {
            libc::proc_pidfdinfo(
                pid,
                fd,
                PROC_PIDFDSOCKETINFO,
                info.as_mut_ptr().cast(),
                info.len() as c_int,
            )
        };
        if read as usize == info.len()
            && let Some(listener) = parse_listener(&info)
        {
            found.push(listener);
        }
    }
    found
}

fn socket_fds(pid: i32) -> Vec<i32> {
    let each = size_of::<libc::proc_fdinfo>();
    // SAFETY: as in `pids`, one call for the size and one for the data.
    unsafe {
        let bytes = libc::proc_pidinfo(pid, PROC_PIDLISTFDS, 0, null_mut(), 0);
        if bytes <= 0 {
            return Vec::new();
        }
        let mut fds: Vec<libc::proc_fdinfo> = vec![zeroed(); bytes as usize / each + 16];
        let bytes = libc::proc_pidinfo(
            pid,
            PROC_PIDLISTFDS,
            0,
            fds.as_mut_ptr().cast(),
            (fds.len() * each) as c_int,
        );
        fds.truncate(bytes.max(0) as usize / each);
        fds.iter()
            .filter(|fd| fd.proc_fdtype == FD_TYPE_SOCKET)
            .map(|fd| fd.proc_fd)
            .collect()
    }
}

fn parse_listener(info: &[u8; socket_layout::SIZE]) -> Option<Listener> {
    let int = |at: usize| i32::from_ne_bytes(info[at..at + 4].try_into().unwrap());
    if int(socket_layout::KIND) != SOCKET_KIND_TCP || int(socket_layout::STATE) != TCP_LISTEN {
        return None;
    }
    // The port is in network byte order, in the low half of an int.
    let port = u16::from_be(int(socket_layout::LOCAL_PORT) as u16);
    let at = socket_layout::LOCAL_ADDRESS;
    let address = if info[socket_layout::VERSION] & VERSION_IPV6 != 0 {
        let bytes: [u8; 16] = info[at..at + 16].try_into().unwrap();
        Ipv6Addr::from(bytes).to_canonical()
    } else {
        // An IPv4 address sits in the last four of the sixteen bytes.
        let bytes: [u8; 4] = info[at + 12..at + 16].try_into().unwrap();
        Ipv4Addr::from(bytes).into()
    };
    (port != 0).then_some(Listener { port, address })
}

pub fn usage(pid: i32) -> Option<Usage> {
    // SAFETY: the buffer is the struct that this flavor fills in.
    let info = unsafe {
        let mut info: libc::rusage_info_v4 = zeroed();
        let buffer = (&raw mut info).cast();
        if libc::proc_pid_rusage(pid, libc::RUSAGE_INFO_V4, buffer) != 0 {
            return None;
        }
        info
    };
    Some(Usage {
        cpu_nanos: ticks_to_nanos(info.ri_user_time + info.ri_system_time),
        memory: info.ri_phys_footprint,
    })
}

/// CPU time comes in ticks. One tick is a nanosecond on Intel Macs and about
/// 42 nanoseconds on Apple silicon.
#[allow(deprecated)] // The replacement is another crate for this one call.
fn ticks_to_nanos(ticks: u64) -> u64 {
    static SCALE: std::sync::OnceLock<(u32, u32)> = std::sync::OnceLock::new();
    let (numer, denom) = *SCALE.get_or_init(|| {
        let mut base = libc::mach_timebase_info { numer: 0, denom: 0 };
        // SAFETY: the call only writes to the struct it gets.
        unsafe { libc::mach_timebase_info(&mut base) };
        (base.numer.max(1), base.denom.max(1))
    });
    (ticks as u128 * numer as u128 / denom as u128) as u64
}

/// Seconds since 1970 when the process started.
pub fn started_at(pid: i32) -> Option<u64> {
    pid_info::<libc::proc_bsdinfo>(pid, PROC_PIDTBSDINFO).map(|info| info.pbi_start_tvsec)
}

pub fn working_folder(pid: i32) -> Option<String> {
    let info = pid_info::<libc::proc_vnodepathinfo>(pid, PROC_PIDVNODEPATHINFO)?;
    // SAFETY: the kernel ends the path with a zero byte inside the array.
    let path = unsafe { CStr::from_ptr((&raw const info.pvi_cdir.vip_path).cast()) };
    let path = path.to_string_lossy().into_owned();
    (!path.is_empty()).then_some(path)
}

fn pid_info<T>(pid: i32, flavor: c_int) -> Option<T> {
    let size = size_of::<T>() as c_int;
    // SAFETY: only called with the plain C struct that `flavor` fills in, and
    // the value is dropped unless the kernel wrote all of it.
    unsafe {
        let mut info: T = zeroed();
        let read = libc::proc_pidinfo(pid, flavor, 0, (&raw mut info).cast(), size);
        (read == size).then_some(info)
    }
}

pub fn program(pid: i32) -> Option<String> {
    let mut path = [0u8; 4096];
    // SAFETY: the buffer is as large as the size passed along with it.
    let length = unsafe { libc::proc_pidpath(pid, path.as_mut_ptr().cast(), path.len() as u32) };
    (length > 0).then(|| String::from_utf8_lossy(&path[..length as usize]).into_owned())
}

/// The command line. A program can replace it with a title of its own.
pub fn arguments(pid: i32) -> Vec<String> {
    let mut name = [libc::CTL_KERN, libc::KERN_PROCARGS2, pid];
    let mut read = |buffer: *mut c_void, size: &mut usize| {
        // SAFETY: `size` holds the size of `buffer`, or `buffer` is null and
        // the call only reports how much room it needs.
        unsafe { libc::sysctl(name.as_mut_ptr(), 3, buffer, size, null_mut(), 0) == 0 }
    };
    let mut size = 0;
    if !read(null_mut(), &mut size) {
        return Vec::new();
    }
    let mut buffer = vec![0u8; size];
    if !read(buffer.as_mut_ptr().cast(), &mut size) {
        return Vec::new();
    }
    buffer.truncate(size);
    parse_arguments(&buffer)
}

/// The buffer holds a count, the program's path, zero padding, the arguments
/// and then the environment. The environment can hold secrets, so the count
/// decides where to stop.
fn parse_arguments(buffer: &[u8]) -> Vec<String> {
    let Some((count, rest)) = buffer.split_first_chunk::<4>() else {
        return Vec::new();
    };
    let count = i32::from_ne_bytes(*count).max(0) as usize;
    let Some(path_end) = rest.iter().position(|byte| *byte == 0) else {
        return Vec::new();
    };
    let rest = &rest[path_end..];
    let Some(start) = rest.iter().position(|byte| *byte != 0) else {
        return Vec::new();
    };
    rest[start..]
        .split(|byte| *byte == 0)
        .take(count)
        .map(|argument| String::from_utf8_lossy(argument).into_owned())
        .collect()
}

pub fn total_memory() -> u64 {
    let mut memory = 0u64;
    let mut size = size_of::<u64>();
    // SAFETY: `hw.memsize` is a 64-bit number and `size` says so.
    unsafe {
        libc::sysctlbyname(
            c"hw.memsize".as_ptr(),
            (&raw mut memory).cast(),
            &mut size,
            null_mut(),
            0,
        );
    }
    memory
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stops_before_the_environment() {
        let mut buffer = 2i32.to_ne_bytes().to_vec();
        buffer.extend(b"/usr/bin/node\0\0\0\0node\0server.js\0TOKEN=secret\0");
        assert_eq!(parse_arguments(&buffer), ["node", "server.js"]);
    }

    #[test]
    fn survives_a_short_buffer() {
        assert!(parse_arguments(&[]).is_empty());
        assert!(parse_arguments(&[1, 0, 0, 0]).is_empty());
        assert!(parse_arguments(&[1, 0, 0, 0, b'a', 0, 0]).is_empty());
    }

    #[test]
    fn reads_its_own_process() {
        let pid = std::process::id() as i32;
        assert!(pids().contains(&pid));
        assert!(usage(pid).unwrap().memory > 0);
        assert!(started_at(pid).unwrap() > 1_600_000_000);
        assert_eq!(
            working_folder(pid).unwrap(),
            std::env::current_dir().unwrap().to_str().unwrap()
        );
        assert_eq!(arguments(pid).len(), std::env::args().count());
    }

    #[test]
    fn finds_ipv4_and_ipv6_listeners() {
        let v4 = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let v6 = std::net::TcpListener::bind("[::1]:0").unwrap();
        let found = listeners(std::process::id() as i32);
        for socket in [v4, v6] {
            let expected = socket.local_addr().unwrap();
            assert!(
                found.contains(&Listener {
                    port: expected.port(),
                    address: expected.ip()
                }),
                "{expected} is missing from {found:?}"
            );
        }
    }

    #[test]
    fn measures_cpu_time_in_nanoseconds() {
        let pid = std::process::id() as i32;
        let before = usage(pid).unwrap().cpu_nanos;
        let start = std::time::Instant::now();
        while start.elapsed().as_millis() < 200 {
            std::hint::spin_loop();
        }
        let used = (usage(pid).unwrap().cpu_nanos - before) as f64 / 1e6;
        // Other tests share this process, so only the lower bound is tight.
        assert!((100.0..3000.0).contains(&used), "measured {used} ms");
    }
}
