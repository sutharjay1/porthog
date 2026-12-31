#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
compile_error!("Porthog does not run on this system yet.");

mod actions;
mod arguments;
mod describe;
mod git;
mod icon;
mod network;
mod origin;
mod print;
mod scan;
mod server;
mod system;
mod upgrade;

use std::io::{self, IsTerminal, Write};
use std::process::ExitCode;

use arguments::{Command, DEFAULT_PORT, HELP};
use describe::Group;
use print::Style;
use scan::Scanner;

fn main() -> ExitCode {
    // Porthog starts this one itself. See `actions/tunnel.rs`.
    let mut words = std::env::args().skip(1);
    if words.next().as_deref() == Some(actions::GUARD) {
        return actions::guard(&words.collect::<Vec<_>>());
    }
    let command = match arguments::parse(std::env::args().skip(1)) {
        Ok(command) => command,
        Err(message) => {
            eprintln!("{message}\nRun porthog --help to see what it can do.");
            return ExitCode::from(2);
        }
    };
    #[cfg(windows)]
    upgrade::remove_old_copy();
    match command {
        Command::Help => write_out(HELP),
        Command::Version => write_out(concat!("porthog ", env!("CARGO_PKG_VERSION"), "\n")),
        Command::List { sort, dev, json } => {
            let mut snapshot = Scanner::default().snapshot();
            if dev {
                snapshot
                    .processes
                    .retain(|process| process.group == Group::Dev);
            }
            scan::sort(&mut snapshot.processes, sort);
            if json {
                write_out(&to_json(&mut snapshot));
            } else if snapshot.processes.is_empty() {
                write_out("No localhost ports are in use.\n");
            } else {
                write_out(&print::table(&snapshot.processes, style()));
            }
            if !json && !snapshot.hidden.is_empty() {
                eprintln!("\n{}", hidden_ports(&snapshot.hidden));
            }
        }
        Command::Show { port, json } => {
            let mut snapshot = Scanner::default().snapshot();
            // Two processes can share a port when one uses IPv4 and one IPv6.
            snapshot
                .processes
                .retain(|process| process.ports.iter().any(|entry| entry.port == port));
            if json {
                write_out(&to_json(&mut snapshot));
            } else {
                let style = style();
                let texts: Vec<_> = snapshot
                    .processes
                    .iter()
                    .flat_map(|process| process.ports.iter().map(move |entry| (process, entry)))
                    .filter(|(_, entry)| entry.port == port)
                    .map(|(process, entry)| print::details(process, entry, style))
                    .collect();
                write_out(&texts.join("\n"));
            }
            if snapshot.processes.is_empty() {
                if snapshot.hidden.contains(&port) {
                    eprintln!("{}", hidden_ports(&[port]));
                } else {
                    eprintln!("Nothing is listening on port {port}.");
                }
                return ExitCode::FAILURE;
            }
        }
        Command::Ui { port, open } => return ui(port, open),
        Command::Upgrade => {
            if let Err(why) = upgrade::run() {
                eprintln!(
                    "{why}\nYou still have Porthog {}.",
                    env!("CARGO_PKG_VERSION")
                );
                return ExitCode::FAILURE;
            }
            if server::is_running(DEFAULT_PORT) {
                println!("Stop porthog ui and start it again to use the new version there.");
            }
        }
    }
    ExitCode::SUCCESS
}

fn ui(port: Option<u16>, open: bool) -> ExitCode {
    let wanted = port.unwrap_or(DEFAULT_PORT);
    if server::is_running(wanted) {
        let url = format!("http://localhost:{wanted}");
        println!("Porthog is already running at {url}");
        if open {
            open_browser(&url);
        }
        return ExitCode::SUCCESS;
    }
    // Someone who asks for a port wants that one or an error.
    let result = server::bind(wanted, port.is_none()).and_then(|listener| {
        let url = format!("http://localhost:{}", listener.local_addr()?.port());
        println!("Porthog is running at {url}\nPress Control C to stop it.");
        if open {
            open_browser(&url);
        }
        server::serve(listener)
    });
    if let Err(error) = result {
        eprintln!("Could not use port {wanted}: {error}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

/// Says who can see these ports. The full path is there because `sudo` on
/// Linux does not look in the folder Porthog is installed in.
fn hidden_ports(ports: &[u16]) -> String {
    let program = std::env::current_exe()
        .map_or("porthog".into(), |path| path.to_string_lossy().into_owned());
    let list: Vec<_> = ports.iter().map(u16::to_string).collect();
    let (noun, verb) = match ports {
        [_] => ("Port", "belongs"),
        _ => ("Ports", "belong"),
    };
    format!(
        "{noun} {} {verb} to another user. See more with: sudo {program}",
        list.join(", ")
    )
}

/// Starts the browser and carries on. On Linux the browser itself can be what
/// was started, and that only ends when someone closes it.
fn open_browser(url: &str) {
    let (opener, before): (_, &[_]) = if cfg!(target_os = "macos") {
        ("/usr/bin/open", &[])
    } else if cfg!(windows) {
        ("rundll32", &["url.dll,FileProtocolHandler"])
    } else {
        ("xdg-open", &[])
    };
    let mut command = std::process::Command::new(opener);
    // Control C must stop Porthog and leave the browser alone.
    actions::detach(command.args(before).arg(url));
    let started = command.spawn();
    let failed = format!("Could not open the browser. Open {url} yourself.");
    match started {
        Ok(mut browser) => {
            std::thread::spawn(move || {
                if !browser.wait().is_ok_and(|status| status.success()) {
                    eprintln!("{failed}");
                }
            });
        }
        Err(_) => eprintln!("{failed}"),
    }
}

fn to_json(snapshot: &mut scan::Snapshot) -> String {
    network::find_addresses(&mut snapshot.processes);
    serde_json::to_string_pretty(snapshot).expect("a snapshot is plain data") + "\n"
}

/// `println!` panics when the reader closes early, as `head` does.
fn write_out(text: &str) {
    let _ = io::stdout().write_all(text.as_bytes());
}

fn style() -> Style {
    if !io::stdout().is_terminal() {
        return Style {
            color: false,
            width: None,
        };
    }
    let wanted = std::env::var_os("NO_COLOR").is_none_or(|value| value.is_empty());
    Style {
        color: wanted && system::terminal_has_color(),
        width: system::terminal_width(),
    }
}
