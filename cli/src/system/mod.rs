//! What Porthog asks the operating system. Each system has its own file with
//! the same functions, and the tests here run on all of them.

#[cfg(unix)]
use std::collections::HashMap;
use std::net::IpAddr;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
pub use linux::*;
#[cfg(target_os = "macos")]
pub use macos::*;
#[cfg(windows)]
pub use windows::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Listener {
    pub port: u16,
    pub address: IpAddr,
}

/// Who listens where.
#[derive(Debug, Default)]
pub struct Listening {
    pub processes: Vec<(i32, Vec<Listener>)>,
    /// Ports that are in use while the system does not say by whom, because
    /// the process belongs to another user.
    pub hidden: Vec<u16>,
}

/// What one process has used since it started.
#[derive(Debug, Clone, Copy)]
pub struct Usage {
    pub cpu_nanos: u64,
    /// Bytes, as the system's own monitor counts them.
    pub memory: u64,
}

/// Leaves out processes that have ended. Windows answers for all processes at
/// once, so it has its own version of this and of `starts`.
#[cfg(unix)]
pub fn usages(pids: &[i32]) -> HashMap<i32, Usage> {
    pids.iter()
        .filter_map(|pid| Some((*pid, usage(*pid)?)))
        .collect()
}

/// Seconds since 1970 when each process started.
#[cfg(unix)]
pub fn starts(pids: &[i32]) -> HashMap<i32, u64> {
    pids.iter()
        .filter_map(|pid| Some((*pid, started_at(*pid)?)))
        .collect()
}

/// The process that started each process. Leaves out those that the system
/// says nothing about. A parent can have ended, and its number can then
/// belong to a newer process.
#[cfg(unix)]
pub fn parents() -> HashMap<i32, i32> {
    pids()
        .into_iter()
        .filter_map(|pid| Some((pid, parent(pid)?)))
        .collect()
}

/// How many characters fit on one line.
#[cfg(unix)]
pub fn terminal_width() -> Option<usize> {
    // SAFETY: the call fills in the struct or reports an error.
    unsafe {
        let mut size: libc::winsize = std::mem::zeroed();
        let read = libc::ioctl(libc::STDOUT_FILENO, libc::TIOCGWINSZ, &mut size);
        (read == 0 && size.ws_col > 0).then_some(size.ws_col as usize)
    }
}

#[cfg(unix)]
pub fn terminal_has_color() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn usage(pid: i32) -> Option<Usage> {
        usages(&[pid]).remove(&pid)
    }

    fn started_at(pid: i32) -> Option<u64> {
        starts(&[pid]).remove(&pid)
    }

    fn own_pid() -> i32 {
        std::process::id() as i32
    }

    #[test]
    fn reads_its_own_process() {
        let pid = own_pid();
        let memory = usage(pid).unwrap().memory;
        assert!((100_000..total_memory()).contains(&memory), "{memory}");
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let started = started_at(pid).unwrap();
        assert!(
            (now - 600..=now + 1).contains(&started),
            "{started}, now {now}"
        );
        assert_eq!(
            working_folder(pid).unwrap(),
            std::env::current_dir().unwrap().to_str().unwrap()
        );
        assert_eq!(
            program(pid).unwrap(),
            std::env::current_exe().unwrap().to_str().unwrap()
        );
        assert_eq!(arguments(pid), std::env::args().collect::<Vec<_>>());
    }

    #[test]
    fn knows_the_parent_of_a_process() {
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--ignored", "--exact", "system::tests::waits"])
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let parents = parents();
        child.kill().unwrap();
        child.wait().unwrap();
        assert_eq!(parents.get(&(child.id() as i32)), Some(&own_pid()));
    }

    /// Not a test. It is the child process of the one above.
    #[test]
    #[ignore = "only waits"]
    fn waits() {
        std::thread::sleep(std::time::Duration::from_secs(10));
    }

    #[test]
    fn has_nothing_to_say_about_a_missing_process() {
        let pid = i32::MAX - 1;
        assert!(usage(pid).is_none());
        assert!(started_at(pid).is_none());
        assert!(working_folder(pid).is_none());
        assert!(program(pid).is_none());
        assert!(arguments(pid).is_empty());
    }

    #[test]
    fn finds_ipv4_and_ipv6_listeners() {
        let sockets = ["127.0.0.1:0", "0.0.0.0:0", "[::1]:0", "[::]:0"]
            .map(|address| std::net::TcpListener::bind(address).unwrap());
        let listening = listening();
        let (_, found) = listening
            .processes
            .iter()
            .find(|(pid, _)| *pid == own_pid())
            .unwrap();
        for socket in sockets {
            let expected = socket.local_addr().unwrap();
            let expected = Listener {
                port: expected.port(),
                address: expected.ip(),
            };
            assert!(found.contains(&expected), "{expected:?} not in {found:?}");
            assert!(!listening.hidden.contains(&expected.port));
        }
    }

    #[test]
    fn leaves_out_connections() {
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let client = std::net::TcpStream::connect(server.local_addr().unwrap()).unwrap();
        let port = client.local_addr().unwrap().port();
        let listening = listening();
        let mut ports = listening.processes.iter().flat_map(|(_, found)| found);
        assert!(!ports.any(|listener| listener.port == port));
    }

    #[test]
    fn measures_cpu_time_in_nanoseconds() {
        let before = usage(own_pid()).unwrap().cpu_nanos;
        let start = std::time::Instant::now();
        while start.elapsed().as_millis() < 300 {
            std::hint::spin_loop();
        }
        let used = (usage(own_pid()).unwrap().cpu_nanos - before) as f64 / 1e6;
        // Other tests share this process, so only the lower bound is tight.
        assert!((100.0..5000.0).contains(&used), "measured {used} ms");
    }
}
