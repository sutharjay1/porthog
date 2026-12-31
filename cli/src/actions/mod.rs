//! What the buttons in an open row do. Everything here starts because someone
//! pressed a button, and works on a process that Porthog lists itself.

mod open;
mod tunnel;
mod website;

use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};

use crate::{server, system};

pub use tunnel::{GUARD, Tunnel, Tunnels, guard};

/// What this system has to offer.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Offer {
    /// The name of the program that shows folders.
    files: Option<&'static str>,
    apps: Vec<open::Offered>,
    /// Nothing starts while Porthog runs as an administrator, because it would
    /// get the same rights.
    administrator: bool,
    /// `cloudflared` is there.
    tunnel: bool,
}

/// One port of one process, as the page names it. Nothing else that the page
/// sends is used, so a request cannot pick a folder or a program.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct Target {
    pub pid: i32,
    pub port: u16,
}

#[derive(Debug, Deserialize)]
pub struct OpenRequest {
    #[serde(flatten)]
    target: Target,
    /// `files`, or the id of an app from the offer.
    with: String,
}

#[derive(Debug, Deserialize)]
pub struct TunnelRequest {
    #[serde(flatten)]
    target: Target,
    on: bool,
}

/// Why a button did nothing, in words for the page.
pub type Refusal = &'static str;

const GONE: Refusal = "This process has stopped.";
const ADMINISTRATOR: Refusal =
    "Porthog runs as an administrator, so it does not start other programs.";

pub fn offer() -> Offer {
    let administrator = is_administrator();
    Offer {
        files: open::files().filter(|_| !administrator),
        apps: if administrator {
            Vec::new()
        } else {
            open::apps()
        },
        administrator,
        tunnel: tunnel::program().is_some(),
    }
}

/// `http` or `https` when a browser can open this port.
pub fn website(target: Target) -> Option<&'static str> {
    let address = address(target)?;
    // Porthog answers its own system only.
    if server::is_running(target.port) {
        return None;
    }
    website::scheme(address, target.port)
}

pub fn open(request: &OpenRequest) -> Result<(), Refusal> {
    if is_administrator() {
        return Err(ADMINISTRATOR);
    }
    address(request.target).ok_or(GONE)?;
    let folder = system::working_folder(request.target.pid)
        .map(PathBuf::from)
        .filter(|folder| folder.is_absolute() && folder.is_dir())
        .ok_or("The folder is not there any more.")?;
    open::open(&request.with, &folder)
}

pub fn tunnel(tunnels: &Tunnels, request: &TunnelRequest) -> Result<(), Refusal> {
    let target = request.target;
    if !request.on {
        tunnels.close(target.port);
        return Ok(());
    }
    if is_administrator() {
        return Err(ADMINISTRATOR);
    }
    let address = address(target).ok_or(GONE)?;
    let scheme = website(target).ok_or("Nothing on this port answers a browser.")?;
    tunnels.open(target, address, scheme)
}

/// Where to reach a port from this system. None when the process does not
/// listen on it, or not any more.
fn address(target: Target) -> Option<IpAddr> {
    let addresses: Vec<_> = system::listening()
        .processes
        .into_iter()
        .filter(|(pid, _)| *pid == target.pid)
        .flat_map(|(_, listeners)| listeners)
        .filter(|listener| listener.port == target.port)
        .map(|listener| listener.address)
        .collect();
    reachable(&addresses)
}

/// A server on every address answers on the local one too.
fn reachable(addresses: &[IpAddr]) -> Option<IpAddr> {
    let local = |address: &IpAddr| match address {
        IpAddr::V4(v4) if v4.is_unspecified() => std::net::Ipv4Addr::LOCALHOST.into(),
        IpAddr::V6(v6) if v6.is_unspecified() => std::net::Ipv6Addr::LOCALHOST.into(),
        other => *other,
    };
    addresses
        .iter()
        .map(local)
        .min_by_key(|address| (!address.is_loopback(), address.is_ipv6()))
}

/// Looks for a program in the folders of `PATH` and in `others`. Folders that
/// depend on where Porthog was started do not count.
fn find(name: &str, others: &[PathBuf]) -> Option<PathBuf> {
    let file = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .chain(others.iter().cloned())
        .filter(|folder| folder.is_absolute())
        .map(|folder| folder.join(&file))
        .find(|path| is_program(path))
}

#[cfg(unix)]
fn is_program(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.metadata()
        .is_ok_and(|file| file.is_file() && file.permissions().mode() & 0o111 != 0)
}

#[cfg(windows)]
fn is_program(path: &Path) -> bool {
    path.is_file()
}

#[cfg(unix)]
fn is_administrator() -> bool {
    // SAFETY: the call only returns a number.
    unsafe { libc::geteuid() == 0 }
}

#[cfg(windows)]
fn is_administrator() -> bool {
    // SAFETY: the call only returns an answer.
    unsafe { windows_sys::Win32::UI::Shell::IsUserAnAdmin() != 0 }
}

/// Lets a program outlive Porthog, and keeps Control C away from it.
pub fn detach(command: &mut Command) -> &mut Command {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(command, 0);
    command
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    #[test]
    fn picks_the_address_that_answers_here() {
        let pick = |texts: &[&str]| {
            let addresses: Vec<_> = texts.iter().map(|text| text.parse().unwrap()).collect();
            reachable(&addresses).map(|address| address.to_string())
        };
        assert_eq!(pick(&["::", "0.0.0.0"]).as_deref(), Some("127.0.0.1"));
        assert_eq!(pick(&["::"]).as_deref(), Some("::1"));
        assert_eq!(pick(&["192.0.2.4", "::1"]).as_deref(), Some("::1"));
        assert_eq!(pick(&["192.0.2.4"]).as_deref(), Some("192.0.2.4"));
        assert_eq!(pick(&[]), None);
    }

    #[test]
    fn only_takes_a_port_with_its_own_process() {
        let socket = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = socket.local_addr().unwrap().port();
        let pid = std::process::id() as i32;
        assert!(address(Target { pid, port }).is_some());
        assert!(address(Target { pid: 1, port }).is_none());
        assert!(address(Target { pid, port: 1 }).is_none());
    }

    #[test]
    fn a_request_names_no_folder() {
        let read = |text: &str| serde_json::from_str::<OpenRequest>(text);
        let request = read(r#"{"pid":1,"port":2,"with":"files","folder":"/etc"}"#).unwrap();
        assert_eq!(request.target, Target { pid: 1, port: 2 });
        assert_eq!(request.with, "files");
        assert!(read(r#"{"folder":"/etc","with":"files"}"#).is_err());
    }
}
