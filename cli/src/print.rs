//! Text for the terminal.

use crate::scan::{Port, Process};

/// How many ports fit in a row before the rest becomes a count.
const PORTS_SHOWN: usize = 3;
const GAP: &str = "  ";

#[derive(Clone, Copy)]
pub struct Style {
    pub color: bool,
    /// None when the output goes to a file or another program.
    pub width: Option<usize>,
}

impl Style {
    fn paint(self, code: &str, text: &str) -> String {
        if self.color && !text.is_empty() {
            format!("\x1b[{code}m{text}\x1b[0m")
        } else {
            text.to_string()
        }
    }

    fn quiet(self, text: &str) -> String {
        self.paint("2", text)
    }
}

pub fn table(processes: &[Process], style: Style) -> String {
    let headers = [
        "PORT", "MEMORY", "CPU", "UPTIME", "PID", "PROCESS", "PROJECT",
    ];
    // Numbers line up on the right so they can be compared.
    let right = [false, true, true, true, true, false, false];
    let rows: Vec<[String; 7]> = processes
        .iter()
        .map(|process| {
            [
                ports(&process.ports),
                memory(process.memory),
                cpu(process.cpu),
                uptime(process.uptime),
                process.pid.to_string(),
                process.name.clone(),
                process.project.clone().unwrap_or_default(),
            ]
        })
        .collect();

    let mut widths = headers.map(str::len);
    for row in &rows {
        for (width, cell) in widths.iter_mut().zip(row) {
            *width = (*width).max(cell.chars().count());
        }
    }
    if let Some(limit) = style.width {
        fit(&mut widths, limit);
    }

    let line = |cells: &[String; 7], paint: &dyn Fn(usize, &str) -> String| {
        let mut out = String::new();
        for (index, cell) in cells.iter().enumerate() {
            let cell = cut_middle(cell, widths[index]);
            let space = " ".repeat(widths[index] - cell.chars().count());
            let cell = paint(index, &cell);
            if right[index] {
                out.push_str(&space);
                out.push_str(&cell);
            } else {
                out.push_str(&cell);
                out.push_str(&space);
            }
            out.push_str(GAP);
        }
        out.trim_end().to_string() + "\n"
    };

    let mut out = line(&headers.map(String::from), &|_, cell| style.quiet(cell));
    for row in &rows {
        out += &line(row, &|index, cell| match index {
            0 => style.paint("1", cell),
            3 | 4 | 6 => style.quiet(cell),
            _ => cell.to_string(),
        });
    }

    let port_count: usize = processes.iter().map(|process| process.ports.len()).sum();
    let used = processes.iter().map(|process| process.memory).sum();
    let summary = format!(
        "{} in {}, {}",
        count(port_count, "port", "ports"),
        count(processes.len(), "process", "processes"),
        memory(used)
    );
    out + "\n" + &style.quiet(&summary) + "\n"
}

/// Takes room from the project first and then from the process name. The
/// numbers always stay whole.
fn fit(widths: &mut [usize; 7], limit: usize) {
    let gaps = GAP.len() * (widths.len() - 1);
    for (index, smallest) in [(6, 7), (5, 8)] {
        let total = widths.iter().sum::<usize>() + gaps;
        let over = total.saturating_sub(limit);
        let smallest = smallest.min(widths[index]);
        widths[index] = widths[index].saturating_sub(over).max(smallest);
    }
}

pub fn details(process: &Process, port: &Port, style: Style) -> String {
    let reach = if port.open {
        "Open to your network"
    } else {
        "Only this computer"
    };
    let others: Vec<_> = process
        .ports
        .iter()
        .filter(|other| other.port != port.port)
        .map(|other| other.port.to_string())
        .collect();
    let rows = [
        ("Process", process.name.clone()),
        ("Project", process.project.clone().unwrap_or_default()),
        ("Memory", memory(process.memory)),
        ("CPU", cpu(process.cpu)),
        ("Uptime", uptime(process.uptime)),
        ("PID", process.pid.to_string()),
        ("Access", format!("{reach} ({})", port.addresses.join(", "))),
        ("Also on", others.join(", ")),
        ("Folder", process.folder.clone().unwrap_or_default()),
        ("Command", process.command.clone()),
    ];
    let title = format!("http://localhost:{}", port.port);
    let mut out = style.paint("1", &title) + "\n";
    for (label, value) in rows {
        if !value.is_empty() {
            out += &format!("{}  {value}\n", style.quiet(&format!("{label:<7}")));
        }
    }
    out
}

fn ports(ports: &[Port]) -> String {
    let shown: Vec<_> = ports
        .iter()
        .take(PORTS_SHOWN)
        .map(|port| port.port.to_string())
        .collect();
    let more = ports.len().saturating_sub(PORTS_SHOWN);
    let shown = shown.join(", ");
    if more > 0 {
        format!("{shown} +{more}")
    } else {
        shown
    }
}

pub fn memory(bytes: u64) -> String {
    const MB: f64 = 1024.0 * 1024.0;
    let mb = bytes as f64 / MB;
    if mb >= 1000.0 {
        format!("{:.1} GB", mb / 1024.0)
    } else if mb >= 10.0 {
        format!("{mb:.0} MB")
    } else {
        format!("{mb:.1} MB")
    }
}

fn cpu(percent: f64) -> String {
    format!("{percent:.1}%")
}

pub fn uptime(seconds: u64) -> String {
    let (minutes, hours, days) = (seconds / 60, seconds / 3600, seconds / 86400);
    match () {
        () if days > 0 => format!("{days}d {}h", hours % 24),
        () if hours > 0 => format!("{hours}h {}m", minutes % 60),
        () if minutes > 0 => format!("{minutes}m"),
        () => format!("{seconds}s"),
    }
}

fn count(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

/// Keeps both ends, because the end of a name often tells two apart.
fn cut_middle(text: &str, width: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= width {
        return text.to_string();
    }
    let kept = width.saturating_sub(1);
    let head = kept.div_ceil(2);
    let tail = chars.len() - (kept - head);
    chars[..head]
        .iter()
        .chain(&['…'])
        .chain(&chars[tail..])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::describe::Group;

    fn process(ports: &[u16], project: &str) -> Process {
        Process {
            pid: 42,
            name: "Next.js".into(),
            group: Group::Dev,
            project: Some(project.into()),
            folder: None,
            command: "next dev".into(),
            icon: None,
            cpu: 9.5,
            cpu_time: 0.0,
            children: Default::default(),
            memory: 636 * 1024 * 1024,
            uptime: 400,
            network: Default::default(),
            ports: ports
                .iter()
                .map(|port| Port {
                    port: *port,
                    addresses: vec!["127.0.0.1".into()],
                    open: false,
                })
                .collect(),
            origin: Default::default(),
        }
    }

    const PLAIN: Style = Style {
        color: false,
        width: None,
    };

    #[test]
    fn prints_a_row_per_process() {
        let text = table(&[process(&[3000], "shop")], PLAIN);
        assert_eq!(
            text,
            "PORT  MEMORY   CPU  UPTIME  PID  PROCESS  PROJECT\n\
             3000  636 MB  9.5%      6m   42  Next.js  shop\n\
             \n1 port in 1 process, 636 MB\n"
        );
    }

    #[test]
    fn fits_a_narrow_terminal() {
        let row = process(
            &[1, 2, 3, 4],
            "a-very-long-project-name-that-does-not-fit-in-the-terminal-v2",
        );
        let style = Style {
            width: Some(72),
            ..PLAIN
        };
        let text = table(&[row], style);
        assert!(
            text.lines().all(|line| line.chars().count() <= 72),
            "{text}"
        );
        assert!(text.contains("1, 2, 3 +1"));
        assert!(text.contains("-v2"), "the end of the name is gone: {text}");
    }

    #[test]
    fn formats_values_the_way_people_say_them() {
        assert_eq!(memory(9_961_472), "9.5 MB");
        assert_eq!(memory(666_894_336), "636 MB");
        assert_eq!(memory(2_147_483_648), "2.0 GB");
        assert_eq!(uptime(59), "59s");
        assert_eq!(uptime(3_900), "1h 5m");
        assert_eq!(uptime(93_600), "1d 2h");
    }
}
