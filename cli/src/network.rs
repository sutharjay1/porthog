//! Who can reach a port, who is connected to it, and which other ports belong
//! to the same project. All of it comes from the system itself.

use std::collections::HashMap;
use std::net::IpAddr;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::describe::{self, Group};
use crate::git;
use crate::scan::Process;
use crate::system::{self, Address, Connection, Listener};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Network {
    /// One for each port of the process, in the same order.
    pub ports: Vec<PortUse>,
    /// The processes with other ports of the same project.
    pub related: Vec<i32>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct PortUse {
    pub port: u16,
    /// Open TCP connections right now. None when the system hides some.
    pub connections: Option<usize>,
    /// Those that do not come from this computer.
    pub outside: Option<usize>,
    /// Where another device can try to connect.
    pub reachable: Vec<Reachable>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Reachable {
    /// Goes into a URL as it is, so IPv6 has its brackets.
    pub host: String,
    /// Only devices on the same VPN can use it.
    pub vpn: bool,
}

/// Fills in `network` of every process, except for the addresses.
pub fn connect(
    processes: &mut [Process],
    listening: &HashMap<i32, Vec<Listener>>,
    connections: &[Connection],
    home: &str,
) {
    let counts = count(listening, connections);
    let projects: Vec<_> = processes
        .iter()
        .map(|process| project(process, Path::new(home)))
        .collect();
    let pids: Vec<_> = processes.iter().map(|process| process.pid).collect();
    for (index, process) in processes.iter_mut().enumerate() {
        // On Linux, Docker sends most traffic past this process, so its own
        // connections say little.
        let known = !(cfg!(target_os = "linux") && process.name == "docker-proxy");
        let ports = process.ports.iter().map(|port| {
            let (all, outside) = counts
                .get(&(process.pid, port.port))
                .copied()
                .unwrap_or_default();
            PortUse {
                port: port.port,
                connections: known.then_some(all),
                outside: known.then_some(outside),
                reachable: Vec::new(),
            }
        });
        process.network = Network {
            ports: ports.collect(),
            related: match &projects[index] {
                None => Vec::new(),
                own => (0..pids.len())
                    .filter(|other| *other != index && projects[*other] == *own)
                    .map(|other| pids[other])
                    .collect(),
            },
        };
    }
}

/// Adds the addresses that other devices can use. This is a step of its own
/// because Linux only tells them through a socket, and the plain list of
/// ports opens none.
pub fn find_addresses(processes: &mut [Process]) {
    let any = processes
        .iter()
        .any(|process| process.ports.iter().any(|port| port.open));
    if !any {
        return;
    }
    let own = system::addresses();
    for process in processes {
        for (port, network) in process.ports.iter().zip(&mut process.network.ports) {
            let bound: Vec<IpAddr> = port
                .addresses
                .iter()
                .filter_map(|address| address.parse().ok())
                .collect();
            network.reachable = reachable(&bound, &own);
        }
    }
}

/// How many connections each port of each process has, and how many of those
/// come from elsewhere.
fn count(
    listening: &HashMap<i32, Vec<Listener>>,
    connections: &[Connection],
) -> HashMap<(i32, u16), (usize, usize)> {
    let mut listeners: HashMap<u16, Vec<(i32, IpAddr)>> = HashMap::new();
    for (pid, found) in listening {
        for listener in found {
            let entry = listeners.entry(listener.port).or_default();
            entry.push((*pid, listener.address));
        }
    }
    let mut counts: HashMap<(i32, u16), (usize, usize)> = HashMap::new();
    for connection in connections {
        let port = connection.local.port();
        let Some(listeners) = listeners.get(&port) else {
            continue;
        };
        // Two processes can use one port on different addresses. The system
        // gives a connection to the closest match.
        let rank = |address: IpAddr| closeness(address, connection.local.ip());
        let best = listeners.iter().map(|(_, at)| rank(*at)).max().unwrap_or(0);
        if best == 0 {
            continue;
        }
        let mut pids: Vec<i32> = listeners
            .iter()
            .filter(|(_, address)| rank(*address) == best)
            .map(|(pid, _)| *pid)
            .collect();
        pids.sort_unstable();
        pids.dedup();
        // Some servers hand a connection to a worker that does not listen
        // itself. That one counts for the server.
        if pids.iter().any(|pid| connection.pids.contains(pid)) {
            pids.retain(|pid| connection.pids.contains(pid));
        }
        for pid in pids {
            let (all, outside) = counts.entry((pid, port)).or_default();
            *all += 1;
            *outside += usize::from(is_outside(connection));
        }
    }
    counts
}

/// Zero when a socket on `listener` cannot take a connection to `local`.
fn closeness(listener: IpAddr, local: IpAddr) -> u8 {
    match listener {
        _ if listener == local => 3,
        _ if !listener.is_unspecified() => 0,
        _ if listener.is_ipv4() == local.is_ipv4() => 2,
        // An IPv6 socket can take IPv4 connections too, not the reverse.
        IpAddr::V6(_) => 1,
        IpAddr::V4(_) => 0,
    }
}

/// A computer that connects to its own address has it on both ends.
fn is_outside(connection: &Connection) -> bool {
    let from = connection.remote.ip();
    !from.is_loopback() && from != connection.local.ip()
}

/// The hosts that lead to a port, with VPNs last. IPv6 addresses are long and
/// change often, so they only show up when there is nothing else.
fn reachable(bound: &[IpAddr], own: &[Address]) -> Vec<Reachable> {
    let everywhere = |ipv4: bool| {
        bound
            .iter()
            .any(|address| address.is_unspecified() && address.is_ipv4() == ipv4)
    };
    // Nearly every IPv6 socket on all addresses takes IPv4 as well, and not
    // every system says which do not.
    let ipv4 = everywhere(true) || everywhere(false);
    let mut found: Vec<Address> = own
        .iter()
        .filter(|address| address.ip.is_ipv4() && ipv4)
        .copied()
        .collect();
    if found.is_empty() && everywhere(false) {
        found.extend(own.iter().filter(|address| address.ip.is_ipv6()));
    }
    // A server can also pick single addresses.
    for ip in bound {
        if !ip.is_unspecified()
            && system::is_for_others(*ip)
            && !found.iter().any(|address| address.ip == *ip)
        {
            let vpn = own.iter().any(|address| address.ip == *ip && address.vpn);
            found.push(Address { ip: *ip, vpn });
        }
    }
    found.sort_by_key(|address| address.vpn);
    found
        .into_iter()
        .map(|Address { ip, vpn }| Reachable {
            host: match ip {
                IpAddr::V4(ip) => ip.to_string(),
                IpAddr::V6(ip) => format!("[{ip}]"),
            },
            vpn,
        })
        .collect()
}

/// The top folder of what a process works on. Without a Git repository or a
/// file such as `package.json` there is no telling, so it is None.
fn project(process: &Process, home: &Path) -> Option<PathBuf> {
    if process.group == Group::App {
        return None;
    }
    let folder = Path::new(process.folder.as_deref()?);
    let top = match git::checkout(folder, home) {
        Some(checkout) => checkout.folder,
        None => describe::project_folder(folder, home)?.to_path_buf(),
    };
    // Homebrew is a repository itself, and its databases run inside it.
    (!top.join("bin/brew").exists()).then_some(top)
}

#[cfg(test)]
mod tests {
    use std::net::SocketAddr;

    use super::*;

    fn connection(local: &str, remote: &str, pid: i32) -> Connection {
        Connection {
            local: local.parse().unwrap(),
            remote: remote.parse().unwrap(),
            pids: vec![pid],
        }
    }

    fn listener(address: &str) -> Listener {
        let address: SocketAddr = address.parse().unwrap();
        Listener {
            port: address.port(),
            address: address.ip(),
        }
    }

    fn addresses(list: &[(&str, bool)]) -> Vec<Address> {
        list.iter()
            .map(|(ip, vpn)| Address {
                ip: ip.parse().unwrap(),
                vpn: *vpn,
            })
            .collect()
    }

    fn hosts(bound: &[&str], own: &[Address]) -> Vec<String> {
        let bound: Vec<_> = bound.iter().map(|ip| ip.parse().unwrap()).collect();
        let found = reachable(&bound, own);
        found.into_iter().map(|address| address.host).collect()
    }

    #[test]
    fn counts_the_server_side_only() {
        let listening = HashMap::from([(1, vec![listener("[::]:3000")])]);
        let counts = count(
            &listening,
            &[
                connection("127.0.0.1:3000", "127.0.0.1:50000", 1),
                // The browser's end of the same connection.
                connection("127.0.0.1:50000", "127.0.0.1:3000", 9),
                connection("192.0.2.5:3000", "192.0.2.5:50001", 1),
                connection("192.0.2.5:3000", "192.0.2.9:50002", 1),
            ],
        );
        assert_eq!(counts, HashMap::from([((1, 3000), (3, 1))]));
    }

    #[test]
    fn a_connection_belongs_to_the_closest_listener() {
        let listening = HashMap::from([
            (1, vec![listener("127.0.0.1:3000")]),
            (2, vec![listener("0.0.0.0:3000"), listener("[::]:3000")]),
            (3, vec![listener("[::1]:3000")]),
        ]);
        let counts = count(
            &listening,
            &[
                connection("127.0.0.1:3000", "127.0.0.1:50000", 1),
                connection("192.0.2.5:3000", "192.0.2.9:50000", 2),
                connection("[::1]:3000", "[::1]:50000", 3),
            ],
        );
        assert_eq!(
            counts,
            HashMap::from([
                ((1, 3000), (1, 0)),
                ((2, 3000), (1, 1)),
                ((3, 3000), (1, 0)),
            ])
        );
    }

    #[test]
    fn a_worker_counts_for_its_server() {
        let listening = HashMap::from([(1, vec![listener("127.0.0.1:5432")])]);
        let worker = connection("127.0.0.1:5432", "127.0.0.1:50000", 7);
        assert_eq!(count(&listening, &[worker])[&(1, 5432)], (1, 0));
    }

    #[test]
    fn lists_networks_before_vpns() {
        let own = addresses(&[
            ("100.64.0.7", true),
            ("192.0.2.5", false),
            ("198.51.100.5", false),
            ("2001:db8::5", false),
        ]);
        let all = ["192.0.2.5", "198.51.100.5", "100.64.0.7"];
        assert_eq!(hosts(&["0.0.0.0"], &own), all);
        assert_eq!(hosts(&["0.0.0.0", "::"], &own), all);
        assert_eq!(hosts(&["127.0.0.1", "198.51.100.5"], &own), [all[1]]);
        assert!(hosts(&["127.0.0.1", "::1"], &own).is_empty());
        assert!(hosts(&["0.0.0.0"], &[]).is_empty());
    }

    #[test]
    fn shows_ipv6_when_there_is_nothing_else() {
        let own = addresses(&[("2001:db8::5", false)]);
        assert_eq!(hosts(&["::"], &own), ["[2001:db8::5]"]);
        assert!(hosts(&["0.0.0.0"], &own).is_empty());
    }
}
