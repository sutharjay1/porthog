//! Puts one snapshot together: who listens where, and what it costs.

use std::collections::{BTreeMap, HashMap};
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::Serialize;

use crate::describe::{self, Group};
use crate::icon;
use crate::system;

/// CPU use is a rate, so it needs two readings with some time between them.
const SAMPLE: Duration = Duration::from_millis(300);
/// Readings closer together than this say little.
const SHORTEST: Duration = Duration::from_millis(250);
/// An older reading would average over time nobody was looking.
const LONGEST: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Port {
    pub port: u16,
    pub addresses: Vec<String>,
    /// Other devices on the network can try to connect.
    pub open: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Process {
    pub pid: i32,
    pub name: String,
    pub group: Group,
    pub project: Option<String>,
    pub folder: Option<String>,
    pub command: String,
    /// The icon file of an installed app.
    pub icon: Option<String>,
    /// Percent of one core, so a busy process can pass 100.
    pub cpu: f64,
    /// Bytes.
    pub memory: u64,
    /// Seconds.
    pub uptime: u64,
    pub ports: Vec<Port>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub cores: usize,
    pub total_memory: u64,
    /// `macos`, `linux` or `windows`.
    pub system: &'static str,
    pub processes: Vec<Process>,
    /// Ports in use by processes that only an administrator can see.
    pub hidden: Vec<u16>,
}

/// Keeps the last CPU reading of each process, so that a second snapshot
/// does not have to wait.
#[derive(Default)]
pub struct Scanner {
    last: Option<(Instant, HashMap<i32, u64>)>,
}

impl Scanner {
    pub fn snapshot(&mut self) -> Snapshot {
        let system::Listening {
            processes: listening,
            hidden,
        } = system::listening();

        let stale = !matches!(&self.last, Some((at, _)) if at.elapsed() < LONGEST);
        if stale {
            self.last = Some((Instant::now(), read_cpu(&listening)));
            sleep(SAMPLE);
        }
        let (then, before) = self.last.as_ref().expect("set above");
        if then.elapsed() < SHORTEST {
            sleep(SHORTEST - then.elapsed());
        }
        let elapsed = then.elapsed();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |time| time.as_secs());
        let home = std::env::home_dir()
            .map(|home| home.to_string_lossy().into_owned())
            .unwrap_or_default();

        let pids = pids(&listening);
        let usages = system::usages(&pids);
        let starts = system::starts(&pids);
        let mut after = HashMap::new();
        let mut processes = Vec::new();
        for (pid, listeners) in listening {
            // A process can end while we look at it.
            let Some(usage) = usages.get(&pid) else {
                continue;
            };
            after.insert(pid, usage.cpu_nanos);
            let program = system::program(pid).unwrap_or_default();
            let arguments = system::arguments(pid);
            let folder = system::working_folder(pid);
            processes.push(Process {
                pid,
                name: describe::name(&program, &arguments),
                group: describe::group(&program),
                project: folder
                    .as_deref()
                    .and_then(|folder| describe::project(folder, &home)),
                folder,
                icon: icon::file(&program),
                command: if arguments.is_empty() {
                    program
                } else {
                    arguments.join(" ").trim().to_string()
                },
                cpu: before.get(&pid).map_or(0.0, |before| {
                    cpu_percent(usage.cpu_nanos.saturating_sub(*before), elapsed)
                }),
                memory: usage.memory,
                uptime: starts
                    .get(&pid)
                    .map_or(0, |start| now.saturating_sub(*start)),
                ports: merge(&listeners),
            });
        }
        self.last = Some((Instant::now(), after));

        Snapshot {
            cores: std::thread::available_parallelism().map_or(1, |cores| cores.get()),
            total_memory: system::total_memory(),
            system: std::env::consts::OS,
            processes,
            hidden,
        }
    }
}

fn read_cpu(listening: &[(i32, Vec<system::Listener>)]) -> HashMap<i32, u64> {
    system::usages(&pids(listening))
        .into_iter()
        .map(|(pid, usage)| (pid, usage.cpu_nanos))
        .collect()
}

fn pids(listening: &[(i32, Vec<system::Listener>)]) -> Vec<i32> {
    listening.iter().map(|(pid, _)| *pid).collect()
}

/// Rounded to one decimal, which is all a short sample can tell.
fn cpu_percent(nanos: u64, elapsed: Duration) -> f64 {
    let percent = nanos as f64 / elapsed.as_nanos().max(1) as f64 * 100.0;
    (percent * 10.0).round() / 10.0
}

/// A server often opens the same port on IPv4 and IPv6. That is one port.
fn merge(listeners: &[system::Listener]) -> Vec<Port> {
    let mut ports: BTreeMap<u16, Port> = BTreeMap::new();
    for listener in listeners {
        let entry = ports.entry(listener.port).or_insert_with(|| Port {
            port: listener.port,
            addresses: Vec::new(),
            open: false,
        });
        let address = listener.address.to_string();
        if !entry.addresses.contains(&address) {
            entry.addresses.push(address);
        }
        entry.open |= !listener.address.is_loopback();
    }
    ports.into_values().collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    Memory,
    Cpu,
    Port,
}

pub fn sort(processes: &mut [Process], by: Sort) {
    processes.sort_by(|a, b| {
        let by_port = a.ports[0].port.cmp(&b.ports[0].port);
        match by {
            Sort::Memory => b.memory.cmp(&a.memory),
            Sort::Cpu => b.cpu.total_cmp(&a.cpu),
            Sort::Port => by_port,
        }
        .then(by_port)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::system::Listener;

    fn listener(port: u16, address: &str) -> Listener {
        Listener {
            port,
            address: address.parse().unwrap(),
        }
    }

    #[test]
    fn joins_ipv4_and_ipv6_on_one_port() {
        let ports = merge(&[
            listener(3000, "127.0.0.1"),
            listener(3000, "::1"),
            listener(80, "0.0.0.0"),
            listener(80, "0.0.0.0"),
        ]);
        assert_eq!(ports.len(), 2);
        assert_eq!((ports[0].port, ports[0].open), (80, true));
        assert_eq!(ports[0].addresses, ["0.0.0.0"]);
        assert_eq!((ports[1].port, ports[1].open), (3000, false));
        assert_eq!(ports[1].addresses, ["127.0.0.1", "::1"]);
    }

    #[test]
    fn cpu_is_a_share_of_one_core() {
        let second = Duration::from_secs(1);
        assert_eq!(cpu_percent(500_000_000, second), 50.0);
        assert_eq!(cpu_percent(2_000_000_000, second), 200.0);
        assert_eq!(cpu_percent(0, Duration::ZERO), 0.0);
    }

    #[test]
    fn a_second_snapshot_does_not_wait_for_a_new_sample() {
        let _socket = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let mut scanner = Scanner::default();
        scanner.snapshot();
        sleep(SHORTEST);
        let start = Instant::now();
        let snapshot = scanner.snapshot();
        assert!(start.elapsed() < SAMPLE, "took {:?}", start.elapsed());
        let pid = std::process::id() as i32;
        assert!(snapshot.processes.iter().any(|process| process.pid == pid));
    }
}
