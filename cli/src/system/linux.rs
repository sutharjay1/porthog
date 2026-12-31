//! Reads sockets and processes from `/proc`.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::OnceLock;

use super::{Connection, Listener, Listening, Usage};

const TCP_ESTABLISHED: &str = "01";
const TCP_LISTEN: &str = "0A";

/// The socket table has the addresses and a number for each socket. The open
/// files of a process say which of those numbers it holds.
pub fn listening() -> Listening {
    let mut sockets: HashMap<String, Listener> = HashMap::new();
    let mut connections: HashMap<String, Connection> = HashMap::new();
    for table in ["/proc/net/tcp", "/proc/net/tcp6"] {
        for (inode, socket) in parse_table(&fs::read_to_string(table).unwrap_or_default()) {
            match socket {
                Socket::Listens(listener) => {
                    sockets.insert(inode, listener);
                }
                Socket::Connected(connection) => {
                    connections.insert(inode, connection);
                }
            }
        }
    }

    let mut seen = HashSet::new();
    let mut processes = Vec::new();
    for pid in pids() {
        let mut found = Vec::new();
        for inode in socket_inodes(pid) {
            // A socket can be open twice in one process.
            if let Some(connection) = connections.get_mut(&inode)
                && connection.pids.last() != Some(&pid)
            {
                connection.pids.push(pid);
            }
            if let Some(listener) = sockets.get(&inode)
                && !found.contains(listener)
            {
                found.push(*listener);
                seen.insert(inode);
            }
        }
        if !found.is_empty() {
            processes.push((pid, found));
        }
    }

    let known: HashSet<u16> = seen.iter().map(|inode| sockets[inode].port).collect();
    let mut hidden: Vec<u16> = sockets
        .values()
        .map(|listener| listener.port)
        .filter(|port| !known.contains(port))
        .collect();
    hidden.sort_unstable();
    hidden.dedup();
    Listening {
        processes,
        hidden,
        connections: connections.into_values().collect(),
    }
}

pub(super) fn pids() -> Vec<i32> {
    let Ok(entries) = fs::read_dir("/proc") else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter_map(|entry| entry.file_name().to_str()?.parse().ok())
        .collect()
}

/// Empty for a process of another user, which Linux keeps to itself.
fn socket_inodes(pid: i32) -> Vec<String> {
    let Ok(files) = fs::read_dir(format!("/proc/{pid}/fd")) else {
        return Vec::new();
    };
    files
        .flatten()
        .filter_map(|file| {
            let target = fs::read_link(file.path()).ok()?;
            let inode = target.to_str()?.strip_prefix("socket:[")?;
            Some(inode.strip_suffix(']')?.to_string())
        })
        .collect()
}

#[derive(Debug, PartialEq)]
enum Socket {
    Listens(Listener),
    Connected(Connection),
}

/// The sockets that listen or are connected, by number.
fn parse_table(table: &str) -> Vec<(String, Socket)> {
    let read = |line: &str| {
        let mut fields = line.split_ascii_whitespace();
        let end = |text: &str| {
            let (address, port) = text.split_once(':')?;
            let port = u16::from_str_radix(port, 16).ok()?;
            Some(SocketAddr::new(parse_address(address)?, port))
        };
        let (local, remote) = (end(fields.nth(1)?)?, end(fields.next()?)?);
        let socket = match fields.next()? {
            TCP_LISTEN => Socket::Listens(Listener {
                port: local.port(),
                address: local.ip(),
            }),
            TCP_ESTABLISHED => Socket::Connected(Connection {
                local,
                remote,
                pids: Vec::new(),
            }),
            _ => return None,
        };
        Some((fields.nth(5)?.to_string(), socket))
    };
    table.lines().skip(1).filter_map(read).collect()
}

/// Four or sixteen bytes in network order, printed as numbers of four bytes
/// each. Which end of a number comes first depends on the processor.
fn parse_address(text: &str) -> Option<IpAddr> {
    let word = |at: usize| {
        let number = u32::from_str_radix(text.get(at..at + 8)?, 16).ok()?;
        Some(number.to_ne_bytes())
    };
    match text.len() {
        8 => Some(Ipv4Addr::from(word(0)?).into()),
        32 => {
            let mut bytes = [0; 16];
            for (index, part) in bytes.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                part.copy_from_slice(&word(index * 8)?);
            }
            Some(Ipv6Addr::from(bytes).to_canonical())
        }
        _ => None,
    }
}

pub(super) fn usage(pid: i32) -> Option<Usage> {
    let stat = Stat::read(pid)?;
    // The resident size, which `top` shows as RES.
    let pages: u64 = fs::read_to_string(format!("/proc/{pid}/statm"))
        .ok()?
        .split(' ')
        .nth(1)?
        .parse()
        .ok()?;
    Some(Usage {
        cpu_nanos: stat.cpu_ticks * (1_000_000_000 / ticks_per_second()),
        memory: pages * setting(libc::_SC_PAGESIZE, 4096),
    })
}

/// Seconds since 1970 when the process started.
pub(super) fn started_at(pid: i32) -> Option<u64> {
    static BOOT: OnceLock<Option<u64>> = OnceLock::new();
    let boot = (*BOOT.get_or_init(|| {
        let stat = fs::read_to_string("/proc/stat").ok()?;
        let line = stat.lines().find_map(|line| line.strip_prefix("btime "))?;
        line.trim().parse().ok()
    }))?;
    Some(boot + Stat::read(pid)?.start_ticks / ticks_per_second())
}

pub(super) fn parent(pid: i32) -> Option<i32> {
    Some(Stat::read(pid)?.parent)
}

struct Stat {
    parent: i32,
    cpu_ticks: u64,
    /// Since the computer started.
    start_ticks: u64,
}

impl Stat {
    fn read(pid: i32) -> Option<Self> {
        Self::parse(&fs::read_to_string(format!("/proc/{pid}/stat")).ok()?)
    }

    /// The name of the program comes second, in brackets, and can hold spaces
    /// and brackets of its own. The numbers start after the last bracket.
    fn parse(text: &str) -> Option<Self> {
        let (_, numbers) = text.rsplit_once(") ")?;
        let numbers: Vec<_> = numbers.split_ascii_whitespace().collect();
        let number = |at: usize| numbers.get(at)?.parse::<u64>().ok();
        Some(Self {
            parent: number(1)? as i32,
            cpu_ticks: number(11)? + number(12)?,
            start_ticks: number(19)?,
        })
    }
}

fn ticks_per_second() -> u64 {
    setting(libc::_SC_CLK_TCK, 100)
}

fn setting(name: libc::c_int, fallback: u64) -> u64 {
    // SAFETY: the call takes a number and returns one.
    match unsafe { libc::sysconf(name) } {
        value if value > 0 => value as u64,
        _ => fallback,
    }
}

pub fn working_folder(pid: i32) -> Option<String> {
    link(pid, "cwd")
}

pub fn program(pid: i32) -> Option<String> {
    link(pid, "exe")
}

fn link(pid: i32, name: &str) -> Option<String> {
    let target = fs::read_link(format!("/proc/{pid}/{name}")).ok()?;
    let target = target.to_string_lossy();
    // Linux adds this after an update replaces the file.
    let target = target.strip_suffix(" (deleted)").unwrap_or(&target);
    Some(target.to_string())
}

/// The command line. A program can replace it with a title of its own.
pub fn arguments(pid: i32) -> Vec<String> {
    fs::read(format!("/proc/{pid}/cmdline")).map_or(Vec::new(), |line| parse_arguments(&line))
}

/// Every argument ends with a zero byte. A title leaves more of them behind.
fn parse_arguments(line: &[u8]) -> Vec<String> {
    let end = line.iter().rposition(|byte| *byte != 0);
    let Some(end) = end else {
        return Vec::new();
    };
    line[..=end]
        .split(|byte| *byte == 0)
        .map(|argument| String::from_utf8_lossy(argument).into_owned())
        .collect()
}

pub fn total_memory() -> u64 {
    setting(libc::_SC_PHYS_PAGES, 0) * setting(libc::_SC_PAGESIZE, 4096)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(target_endian = "little")]
    fn reads_the_socket_table() {
        let table = "\
  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode
   0: 0100007F:1F90 00000000:0000 0A 00000000:00000000 00:00000000 00000000  1000        0 41 1 0 100 0 0 10 0
   1: 0100007F:1F90 0100007F:C350 01 00000000:00000000 00:00000000 00000000  1000        0 42 1 0 20 4 0 10 -1
   2: 00000000000000000000000001000000:0BB8 00000000000000000000000000000000:0000 0A 00000000:00000000 00:00000000 00000000  1000        0 43 1 0 100 0 0 10 0
   3: broken";
        let listener = |port, address: &str| {
            Socket::Listens(Listener {
                port,
                address: address.parse().unwrap(),
            })
        };
        let connection = Socket::Connected(Connection {
            local: "127.0.0.1:8080".parse().unwrap(),
            remote: "127.0.0.1:50000".parse().unwrap(),
            pids: Vec::new(),
        });
        assert_eq!(
            parse_table(table),
            [
                ("41".to_string(), listener(8080, "127.0.0.1")),
                ("42".to_string(), connection),
                ("43".to_string(), listener(3000, "::1")),
            ]
        );
    }

    #[test]
    fn a_program_name_can_hold_brackets() {
        let numbers = "S 1 2 3 4 5 6 7 8 9 10 250 50 13 14 15 16 17 18 9000 20";
        let stat = Stat::parse(&format!("7 (a) b (c)) {numbers}")).unwrap();
        assert_eq!((stat.cpu_ticks, stat.start_ticks), (300, 9000));
        assert_eq!(stat.parent, 1);
        assert!(Stat::parse("7 (a) S 1").is_none());
        assert!(Stat::parse("").is_none());
    }

    #[test]
    fn a_title_leaves_no_empty_arguments() {
        assert_eq!(parse_arguments(b"node\0server.js\0"), ["node", "server.js"]);
        assert_eq!(
            parse_arguments(b"next-server (v16)\0\0\0"),
            ["next-server (v16)"]
        );
        assert_eq!(parse_arguments(b"a\0\0b\0"), ["a", "", "b"]);
        assert!(parse_arguments(b"").is_empty());
    }
}
