//! The command line.

use crate::scan::Sort;

pub const DEFAULT_PORT: u16 = 7678;

pub const HELP: &str = "\
See every localhost port in use, and the memory and CPU behind it.

Usage
  porthog              List the ports in use, largest memory first
  porthog <port>       Show what runs on one port
  porthog ui           Open the list in your browser and keep it current

Options for the list
  --sort <column>       memory, cpu or port
  --dev                 Leave out the system and installed apps
  --json                Print JSON

Options for ui
  --port <port>         Port for the page (7678, or a free one if that is taken)
  --no-open             Do not open the browser

  -h, --help            Show this text
  -V, --version         Show the version

Run it with sudo to include processes of other users.
";

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Help,
    Version,
    List { sort: Sort, dev: bool, json: bool },
    Show { port: u16, json: bool },
    Ui { port: Option<u16>, open: bool },
}

pub fn parse(arguments: impl IntoIterator<Item = String>) -> Result<Command, String> {
    let mut arguments = arguments.into_iter();
    let (mut target, mut sort, mut page_port) = (None, None, None);
    let (mut dev, mut json, mut open) = (false, false, true);

    while let Some(argument) = arguments.next() {
        // Both `--sort cpu` and `--sort=cpu` work.
        let (name, mut inline) = match argument.split_once('=') {
            Some((name, value)) if name.starts_with("--") => (name, Some(value.to_string())),
            _ => (argument.as_str(), None),
        };
        let mut value = |what: &str| {
            inline
                .take()
                .or_else(|| arguments.next())
                .ok_or(format!("{name} needs {what}."))
        };
        match name {
            "-h" | "--help" | "help" => return Ok(Command::Help),
            "-V" | "--version" => return Ok(Command::Version),
            "--sort" => {
                sort = Some(match value("memory, cpu or port")?.as_str() {
                    "memory" => Sort::Memory,
                    "cpu" => Sort::Cpu,
                    "port" => Sort::Port,
                    other => {
                        return Err(format!("Cannot sort by {other}. Use memory, cpu or port."));
                    }
                });
            }
            "--port" => page_port = Some(port(&value("a port number")?)?),
            "--dev" => dev = true,
            "--json" => json = true,
            "--no-open" => open = false,
            _ if name.starts_with('-') => return Err(format!("Unknown option {name}.")),
            _ if target.is_none() => target = Some(argument.clone()),
            _ => return Err(format!("Did not expect {argument}.")),
        }
        if inline.is_some() {
            return Err(format!("{name} does not take a value."));
        }
    }

    let ui = target.as_deref() == Some("ui");
    let wrong = if ui {
        [(sort.is_some(), "--sort"), (dev, "--dev"), (json, "--json")]
            .into_iter()
            .find(|(used, _)| *used)
            .map(|(_, name)| format!("{name} does not work with porthog ui."))
    } else if page_port.is_some() || !open {
        Some("--port and --no-open only work with porthog ui.".to_string())
    } else if target.is_some() && (sort.is_some() || dev) {
        Some("--sort and --dev only work with the full list.".to_string())
    } else {
        None
    };
    if let Some(message) = wrong {
        return Err(message);
    }

    match target {
        _ if ui => Ok(Command::Ui {
            port: page_port,
            open,
        }),
        Some(target) => Ok(Command::Show {
            port: port(target.trim_start_matches(':'))?,
            json,
        }),
        None => Ok(Command::List {
            sort: sort.unwrap_or(Sort::Memory),
            dev,
            json,
        }),
    }
}

fn port(text: &str) -> Result<u16, String> {
    match text.parse() {
        Ok(port) if port > 0 => Ok(port),
        _ => Err(format!(
            "{text} is not a port. Use a number from 1 to 65535."
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(text: &str) -> Result<Command, String> {
        parse(text.split_whitespace().map(String::from))
    }

    #[test]
    fn reads_each_command() {
        assert_eq!(
            run(""),
            Ok(Command::List {
                sort: Sort::Memory,
                dev: false,
                json: false
            })
        );
        assert_eq!(
            run("--sort=cpu --dev --json"),
            Ok(Command::List {
                sort: Sort::Cpu,
                dev: true,
                json: true
            })
        );
        let show = |json| Ok(Command::Show { port: 3000, json });
        assert_eq!(run("3000"), show(false));
        assert_eq!(run(":3000 --json"), show(true));
        assert_eq!(
            run("ui --port 9000 --no-open"),
            Ok(Command::Ui {
                port: Some(9000),
                open: false
            })
        );
        assert_eq!(run("ui --help"), Ok(Command::Help));
    }

    #[test]
    fn explains_mistakes() {
        for (text, part) in [
            ("--sort", "needs memory"),
            ("--sort size", "Cannot sort by size"),
            ("70000", "not a port"),
            ("0", "not a port"),
            ("start", "not a port"),
            ("--wat", "Unknown option"),
            ("3000 4000", "Did not expect 4000"),
            ("--port 9000", "only work with porthog ui"),
            ("ui --json", "does not work with porthog ui"),
            ("--dev=yes", "does not take a value"),
        ] {
            let message = run(text).unwrap_err();
            assert!(message.contains(part), "{text}: {message}");
        }
    }
}
