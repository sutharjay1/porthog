//! A public link to one port, through a Quick Tunnel of Cloudflare. Porthog
//! itself sends nothing there, and only looks up the name of the link. It starts
//! `cloudflared`, when that is installed and someone asked for the link, and
//! ends it again.
//!
//! The link must never outlive Porthog, not even when Porthog is killed. So
//! `cloudflared` runs under a second Porthog, the guard, that reads from a pipe
//! the first one holds. The system closes that pipe when the first one ends,
//! however it ends, and the guard then stops `cloudflared`.

use std::io::{BufRead, BufReader, Read};
use std::net::{IpAddr, ToSocketAddrs};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, ExitCode, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;

use super::{Refusal, Target, address, find, website};

/// The hidden first argument that makes a guard.
pub const GUARD: &str = "tunnel-guard";
/// How often the guard and the watch look around.
const PAUSE: Duration = Duration::from_millis(200);
const WATCH: Duration = Duration::from_secs(2);
/// Cloudflare usually answers within five seconds.
const LONGEST_START: Duration = Duration::from_secs(40);
/// Cloudflare can take minutes to publish the name of a new link. Someone who
/// asks for it too early is told that it does not exist, and their network
/// remembers that for a minute. So nobody gets the link before it works.
const LOOK_UP: Duration = Duration::from_secs(8);
/// The log line that says traffic can come in.
const CONNECTED: &str = "Registered tunnel connection";

/// What the page shows about a tunnel.
#[derive(Debug, Clone, Serialize)]
pub struct Tunnel {
    pub pid: i32,
    pub port: u16,
    /// The port is public from the moment this is set. None while it starts.
    pub url: Option<String>,
    /// Other devices can find the address.
    pub ready: bool,
    /// Why it is off again, when nobody turned it off.
    pub error: Option<Refusal>,
}

struct Entry {
    id: u64,
    shown: Tunnel,
    /// The guard ends when this closes.
    pipe: Option<ChildStdin>,
}

#[derive(Default)]
struct State {
    last: u64,
    entries: Vec<Entry>,
}

#[derive(Clone, Default)]
pub struct Tunnels(Arc<Mutex<State>>);

impl Tunnels {
    pub fn list(&self) -> Vec<Tunnel> {
        let state = self.state();
        state
            .entries
            .iter()
            .map(|entry| entry.shown.clone())
            .collect()
    }

    pub fn open(
        &self,
        target: Target,
        address: IpAddr,
        scheme: &'static str,
    ) -> Result<(), Refusal> {
        let program = program().ok_or("cloudflared is not installed.")?;
        let own = std::env::current_exe().map_err(|_| "It did not start.")?;
        let place = std::net::SocketAddr::new(address, target.port);
        let mut command = Command::new(own);
        command
            .arg(GUARD)
            .arg(program)
            .arg(format!("{scheme}://{place}"));
        // Most dev servers work better when they hear the public name. This
        // is for those that turn it away.
        if scheme == "http" && website::refuses_names(address, target.port) {
            command.arg(format!("localhost:{}", target.port));
        }
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        alone(&mut command);

        let mut state = self.state();
        let busy = |entry: &Entry| entry.shown.port == target.port && entry.pipe.is_some();
        if state.entries.iter().any(busy) {
            return Ok(());
        }
        let mut guard = command.spawn().map_err(|_| "It did not start.")?;
        let log = guard.stderr.take().expect("piped above");
        state
            .entries
            .retain(|entry| entry.shown.port != target.port);
        state.last += 1;
        let id = state.last;
        state.entries.push(Entry {
            id,
            shown: Tunnel {
                pid: target.pid,
                port: target.port,
                url: None,
                ready: false,
                error: None,
            },
            pipe: guard.stdin.take(),
        });
        drop(state);

        let tunnels = self.clone();
        thread::spawn(move || tunnels.follow(id, target.port, log, guard));
        let tunnels = self.clone();
        thread::spawn(move || tunnels.watch(id, target));
        Ok(())
    }

    pub fn close(&self, port: u16) {
        self.state().entries.retain(|entry| {
            let keep = entry.shown.port != port;
            if !keep && entry.shown.url.is_some() && entry.pipe.is_some() {
                println!("Port {port} is no longer public.");
            }
            keep
        });
    }

    /// Reads what `cloudflared` says until it ends.
    fn follow(&self, id: u64, port: u16, log: impl Read, mut guard: Child) {
        let mut url = None;
        let mut said = Vec::new();
        for line in BufReader::new(log).lines().map_while(Result::ok) {
            url = url.or_else(|| public_url(&line));
            if line.contains(CONNECTED)
                && let Some(url) = &url
                && let Some(entry) = self.state().entry(id)
                && entry.shown.url.is_none()
            {
                entry.shown.url = Some(url.clone());
                println!(
                    "Port {port} is public at {url}\nAnyone with the link can open it until you turn it off or stop Porthog."
                );
                let (tunnels, url) = (self.clone(), url.clone());
                thread::spawn(move || tunnels.wait_for_name(id, &url));
            }
            said.push(line);
            if said.len() > 5 {
                said.remove(0);
            }
        }
        let _ = guard.wait();
        let was_on = self
            .state()
            .entry(id)
            .filter(|entry| entry.pipe.is_some())
            .map(|entry| entry.shown.url.is_some());
        match was_on {
            Some(true) => self.fail(id, "Cloudflare Tunnel stopped."),
            Some(false) => {
                eprintln!("cloudflared did not start:\n{}", said.join("\n"));
                self.fail(id, reason(&said));
            }
            None => {}
        }
    }

    /// Asks the system for the name until it exists.
    fn wait_for_name(&self, id: u64, url: &str) {
        let name = url.trim_start_matches("https://");
        loop {
            thread::sleep(LOOK_UP);
            if !matches!(self.state().entry(id), Some(entry) if entry.pipe.is_some()) {
                return;
            }
            if (name, 443).to_socket_addrs().is_ok() {
                if let Some(entry) = self.state().entry(id) {
                    entry.shown.ready = entry.shown.url.is_some();
                }
                return;
            }
        }
    }

    /// Closes the link when the server behind it stops. Something else could
    /// take the port next, and nobody chose to make that public.
    fn watch(&self, id: u64, target: Target) {
        let start = Instant::now();
        loop {
            thread::sleep(WATCH);
            let starting = match self.state().entry(id) {
                Some(entry) if entry.pipe.is_some() => entry.shown.url.is_none(),
                _ => return,
            };
            if address(target).is_none() {
                return self.fail(id, "The server stopped, so the public link is off.");
            }
            if starting && start.elapsed() > LONGEST_START {
                return self.fail(id, "Cloudflare did not answer.");
            }
        }
    }

    fn fail(&self, id: u64, why: Refusal) {
        if let Some(entry) = self.state().entry(id) {
            if entry.shown.url.take().is_some() {
                println!("Port {} is no longer public.", entry.shown.port);
            }
            entry.shown.ready = false;
            entry.shown.error = Some(why);
            entry.pipe = None;
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl State {
    fn entry(&mut self, id: u64) -> Option<&mut Entry> {
        self.entries.iter_mut().find(|entry| entry.id == id)
    }
}

/// Says why there is no link, from the last lines of the log.
fn reason(said: &[String]) -> Refusal {
    if said.iter().any(|line| line.contains("status 429")) {
        "Cloudflare gives your network no more links for now. Try again in an hour or so."
    } else {
        "Cloudflare Tunnel did not start. The terminal that runs Porthog says why."
    }
}

/// Finds the address in a line of the log.
fn public_url(line: &str) -> Option<String> {
    let (_, rest) = line.split_once("https://")?;
    let (name, _) = rest.split_once(".trycloudflare.com")?;
    let valid =
        |letter: char| letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == '-';
    // The log also names the service that hands out the addresses.
    (!name.is_empty() && name != "api" && name.chars().all(valid))
        .then(|| format!("https://{name}.trycloudflare.com"))
}

pub fn program() -> Option<PathBuf> {
    let mut others = Vec::new();
    if cfg!(windows) {
        for place in ["ProgramFiles(x86)", "ProgramFiles"] {
            others.extend(
                std::env::var_os(place).map(|path| PathBuf::from(path).join("cloudflared")),
            );
        }
    } else {
        others.extend(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
    }
    find("cloudflared", &others)
}

/// Runs `cloudflared` until it ends or the pipe to the first Porthog closes.
/// The arguments are the program, the local address, and the name to call the
/// server by when it wants one.
pub fn guard(arguments: &[String]) -> ExitCode {
    let [program, local, host @ ..] = arguments else {
        return ExitCode::from(2);
    };
    let mut command = Command::new(program);
    command.args(["tunnel", "--no-autoupdate", "--grace-period", "1s"]);
    // Someone's own tunnels must not mix with this one.
    command.args(["--config", if cfg!(windows) { "NUL" } else { "/dev/null" }]);
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().to_uppercase().starts_with("TUNNEL_") {
            command.env_remove(name);
        }
    }
    command.args(["--metrics", "127.0.0.1:0", "--url", local]);
    if let [host, ..] = host {
        command.args(["--http-host-header", host]);
    }
    if local.starts_with("https:") {
        // Dev servers sign their own certificates.
        command.arg("--no-tls-verify");
    }
    command.stdin(Stdio::null()).stdout(Stdio::null());
    alone(&mut command);
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };

    let (closed, wait) = mpsc::channel::<()>();
    thread::spawn(move || {
        let _ = std::io::copy(&mut std::io::stdin(), &mut std::io::sink());
        drop(closed);
    });
    while matches!(wait.recv_timeout(PAUSE), Err(RecvTimeoutError::Timeout)) {
        if !matches!(child.try_wait(), Ok(None)) {
            break;
        }
    }
    end(&mut child);
    ExitCode::SUCCESS
}

/// Also ends what the program started, because some installs of `cloudflared`
/// are a script around the real one.
fn end(child: &mut Child) {
    #[cfg(unix)]
    // SAFETY: the call only sends a signal. `alone` made this a group, and the
    // number is not free for others while a member lives or `wait` is not done.
    unsafe {
        libc::killpg(child.id() as i32, libc::SIGKILL);
    }
    let _ = child.kill();
    let _ = child.wait();
}

/// Control C in the terminal reaches Porthog only. The guard does the rest.
fn alone(command: &mut Command) {
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(command, 0);
    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        std::os::windows::process::CommandExt::creation_flags(command, CREATE_NO_WINDOW);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_public_address() {
        let line = "2026-12-31T00:00:00Z INF |  https://two-words-here.trycloudflare.com   |";
        assert_eq!(
            public_url(line).as_deref(),
            Some("https://two-words-here.trycloudflare.com")
        );
        for other in [
            "INF Requesting new quick Tunnel on trycloudflare.com...",
            "failed to request: Post \"https://api.trycloudflare.com/tunnel\"",
            "https://evil.example/x.trycloudflare.com",
            "",
        ] {
            assert_eq!(public_url(other), None, "{other}");
        }
    }
}
