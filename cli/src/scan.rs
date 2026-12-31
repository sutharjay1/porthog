//! Puts one snapshot together: who listens where, and what it costs.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::Serialize;

use crate::describe::{self, Group};
use crate::icon;
use crate::network::{self, Network};
use crate::origin::{Origin, Origins, Subject};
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
#[serde(rename_all = "camelCase")]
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
    /// Seconds of work on one core since the process started.
    pub cpu_time: f64,
    /// Bytes. Leaves out the child processes.
    pub memory: u64,
    pub children: Children,
    /// Seconds.
    pub uptime: u64,
    pub ports: Vec<Port>,
    pub network: Network,
    pub origin: Origin,
}

/// The processes that a process started, those that they started, and so on.
/// One of them can listen on a port too, and is then also in the list itself.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Children {
    pub pids: Vec<i32>,
    /// These three are sums, in the units of `Process`.
    pub cpu: f64,
    pub cpu_time: f64,
    pub memory: u64,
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
/// does not have to wait, and what it found out about each one.
#[derive(Default)]
pub struct Scanner {
    last: Option<(Instant, HashMap<i32, u64>)>,
    origins: Origins,
}

impl Scanner {
    pub fn snapshot(&mut self) -> Snapshot {
        let system::Listening {
            processes: listening,
            hidden,
            connections,
        } = system::listening();

        let pids: Vec<i32> = listening.iter().map(|(pid, _)| *pid).collect();
        let parents = system::parents();
        let below = descendants(&pids, &parents, system::starts);
        let everyone: Vec<i32> = pids
            .iter()
            .chain(below.values().flatten())
            .copied()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();

        let stale = !matches!(&self.last, Some((at, _)) if at.elapsed() < LONGEST);
        if stale {
            self.last = Some((Instant::now(), read_cpu(&everyone)));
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

        let usages = system::usages(&everyone);
        let starts = system::starts(&pids);
        let cpu = |pid: i32, usage: &system::Usage| {
            before.get(&pid).map_or(0.0, |before| {
                cpu_percent(usage.cpu_nanos.saturating_sub(*before), elapsed)
            })
        };
        let mut processes = Vec::new();
        for (pid, listeners) in &listening {
            let pid = *pid;
            // A process can end while we look at it.
            let Some(usage) = usages.get(&pid) else {
                continue;
            };
            let program = system::program(pid).unwrap_or_default();
            let arguments = system::arguments(pid);
            let folder = system::working_folder(pid);
            let started = starts.get(&pid).copied();
            let origin = self.origins.read(
                &Subject {
                    pid,
                    started,
                    program: &program,
                    arguments: &arguments,
                    folder: folder.as_deref(),
                },
                &parents,
                &home,
            );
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
                cpu: cpu(pid, usage),
                cpu_time: seconds(usage.cpu_nanos),
                memory: usage.memory,
                children: children(&below[&pid], &usages, cpu),
                uptime: started.map_or(0, |start| now.saturating_sub(start)),
                ports: merge(listeners),
                network: Network::default(),
                origin,
            });
        }
        self.origins.keep(|pid| pids.contains(&pid));
        let listening = listening.into_iter().collect();
        network::connect(&mut processes, &listening, &connections, &home);
        self.last = Some((Instant::now(), cpu_times(&usages)));

        Snapshot {
            cores: std::thread::available_parallelism().map_or(1, |cores| cores.get()),
            total_memory: system::total_memory(),
            system: std::env::consts::OS,
            processes,
            hidden,
        }
    }
}

fn read_cpu(pids: &[i32]) -> HashMap<i32, u64> {
    cpu_times(&system::usages(pids))
}

fn cpu_times(usages: &HashMap<i32, system::Usage>) -> HashMap<i32, u64> {
    usages
        .iter()
        .map(|(pid, usage)| (*pid, usage.cpu_nanos))
        .collect()
}

/// Everything below each of `pids`, at any depth.
///
/// The number of a parent that has ended can go to a newer process, which
/// would then get children that are not its own. A real parent started first.
fn descendants(
    pids: &[i32],
    parents: &HashMap<i32, i32>,
    starts: impl Fn(&[i32]) -> HashMap<i32, u64>,
) -> HashMap<i32, Vec<i32>> {
    let mut children: HashMap<i32, Vec<i32>> = HashMap::new();
    for (child, parent) in parents {
        children.entry(*parent).or_default().push(*child);
    }
    let everyone: BTreeSet<i32> = pids
        .iter()
        .flat_map(|pid| [vec![*pid], walk(*pid, &children)].concat())
        .collect();
    let starts = starts(&everyone.into_iter().collect::<Vec<_>>());
    for (parent, children) in &mut children {
        children.retain(|child| match (starts.get(parent), starts.get(child)) {
            (Some(parent), Some(child)) => parent <= child,
            _ => false,
        });
        children.sort_unstable();
    }
    pids.iter()
        .map(|pid| (*pid, walk(*pid, &children)))
        .collect()
}

fn walk(pid: i32, children: &HashMap<i32, Vec<i32>>) -> Vec<i32> {
    let mut found = vec![pid];
    let mut next = 0;
    while let Some(parent) = found.get(next) {
        let more: Vec<i32> = children
            .get(parent)
            .into_iter()
            .flatten()
            .filter(|child| !found.contains(child))
            .copied()
            .collect();
        found.extend(more);
        next += 1;
    }
    found.split_off(1)
}

/// A process can end while we look at it, and then has no usage.
fn children(
    pids: &[i32],
    usages: &HashMap<i32, system::Usage>,
    cpu: impl Fn(i32, &system::Usage) -> f64,
) -> Children {
    let mut sum = Children::default();
    let mut nanos = 0;
    for pid in pids {
        let Some(usage) = usages.get(pid) else {
            continue;
        };
        sum.pids.push(*pid);
        sum.cpu += cpu(*pid, usage);
        nanos += usage.cpu_nanos;
        sum.memory += usage.memory;
    }
    sum.cpu = one_decimal(sum.cpu);
    sum.cpu_time = seconds(nanos);
    sum
}

fn seconds(nanos: u64) -> f64 {
    nanos as f64 / 1e9
}

/// Rounded to one decimal, which is all a short sample can tell.
fn cpu_percent(nanos: u64, elapsed: Duration) -> f64 {
    one_decimal(nanos as f64 / elapsed.as_nanos().max(1) as f64 * 100.0)
}

fn one_decimal(number: f64) -> f64 {
    (number * 10.0).round() / 10.0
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
    fn finds_children_of_children() {
        let parents = HashMap::from([(2, 1), (3, 2), (4, 2), (5, 9), (6, 3), (7, 7)]);
        // Number 3 was given out again after its child 6 had started.
        let starts = |pids: &[i32]| {
            let start = |pid: &i32| (*pid, if *pid == 3 { 50 } else { *pid as u64 });
            pids.iter().map(start).collect()
        };
        let mut found = descendants(&[1, 2, 5, 7], &parents, starts);
        found.values_mut().for_each(|pids| pids.sort_unstable());
        assert_eq!(found[&1], [2, 3, 4]);
        assert_eq!(found[&2], [3, 4]);
        assert!(found[&5].is_empty());
        assert!(found[&7].is_empty());
    }

    #[test]
    fn adds_up_the_children_that_are_still_there() {
        let usage = system::Usage {
            cpu_nanos: 1_500_000_000,
            memory: 10,
        };
        let usages = HashMap::from([(2, usage), (3, usage)]);
        let sum = children(&[2, 3, 4], &usages, |_, _| 5.0);
        assert_eq!(sum.pids, [2, 3]);
        assert_eq!((sum.cpu, sum.cpu_time, sum.memory), (10.0, 3.0, 20));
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
