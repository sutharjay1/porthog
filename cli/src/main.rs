#[cfg(not(target_os = "macos"))]
compile_error!("Porthog reads macOS process data and does not run on other systems yet.");

mod arguments;
mod describe;
mod icon;
mod print;
mod scan;
mod server;
mod system;

use std::io::{self, IsTerminal, Write};
use std::process::ExitCode;

use arguments::{Command, DEFAULT_PORT, HELP};
use describe::Group;
use print::Style;
use scan::Scanner;

fn main() -> ExitCode {
    let command = match arguments::parse(std::env::args().skip(1)) {
        Ok(command) => command,
        Err(message) => {
            eprintln!("{message}\nRun porthog --help to see what it can do.");
            return ExitCode::from(2);
        }
    };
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
                write_out(&to_json(&snapshot));
            } else if snapshot.processes.is_empty() {
                write_out("No localhost ports are in use.\n");
            } else {
                write_out(&print::table(&snapshot.processes, style()));
            }
        }
        Command::Show { port, json } => {
            let mut snapshot = Scanner::default().snapshot();
            // Two processes can share a port when one uses IPv4 and one IPv6.
            snapshot
                .processes
                .retain(|process| process.ports.iter().any(|entry| entry.port == port));
            if json {
                write_out(&to_json(&snapshot));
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
                eprintln!("Nothing is listening on port {port}.");
                return ExitCode::FAILURE;
            }
        }
        Command::Ui { port, open } => return ui(port, open),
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

fn open_browser(url: &str) {
    let opened = std::process::Command::new("/usr/bin/open")
        .arg(url)
        .status()
        .is_ok_and(|status| status.success());
    if !opened {
        eprintln!("Could not open the browser. Open {url} yourself.");
    }
}

fn to_json(snapshot: &scan::Snapshot) -> String {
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
    // SAFETY: the call fills in the struct or reports an error.
    let width = unsafe {
        let mut size: libc::winsize = std::mem::zeroed();
        let read = libc::ioctl(libc::STDOUT_FILENO, libc::TIOCGWINSZ, &mut size);
        (read == 0 && size.ws_col > 0).then_some(size.ws_col as usize)
    };
    Style {
        color: std::env::var_os("NO_COLOR").is_none_or(|value| value.is_empty()),
        width,
    }
}
