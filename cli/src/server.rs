//! A small web server for the page. It answers this computer only, and it
//! can only read.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use crate::scan::Scanner;
use crate::{icon, network, system};

const TIMEOUT: Duration = Duration::from_secs(5);
/// More than any browser sends in its headers.
const LARGEST_REQUEST: u64 = 32 * 1024;

const FILES: &[(&str, &str, &[u8])] = &[
    (
        "/",
        "text/html; charset=utf-8",
        include_bytes!("../ui/index.html"),
    ),
    ("/app.js", "text/javascript", include_bytes!("../ui/app.js")),
    ("/app.css", "text/css", include_bytes!("../ui/app.css")),
    (
        "/inter.woff2",
        "font/woff2",
        include_bytes!("../ui/inter.woff2"),
    ),
    (
        "/mono.woff2",
        "font/woff2",
        include_bytes!("../ui/mono.woff2"),
    ),
    ("/icon.png", "image/png", include_bytes!("../ui/icon.png")),
];

const SECURITY: &str = "Content-Security-Policy: default-src 'self'; style-src 'self' 'unsafe-inline'; \
     img-src 'self' data:; frame-ancestors 'none'; base-uri 'none'; form-action 'none'\r\n\
     Cross-Origin-Resource-Policy: same-origin\r\n\
     X-Content-Type-Options: nosniff\r\n\
     Referrer-Policy: no-referrer\r\n";

/// Takes `port`, or any free one when that is in use.
pub fn bind(port: u16, any: bool) -> io::Result<TcpListener> {
    match TcpListener::bind((Ipv4Addr::LOCALHOST, port)) {
        Err(error) if any && error.kind() == io::ErrorKind::AddrInUse => {
            TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        }
        result => result,
    }
}

pub fn serve(listener: TcpListener) -> io::Result<()> {
    let port = listener.local_addr()?.port();
    let scanner = Arc::new(Mutex::new(Scanner::default()));
    for stream in listener.incoming().flatten() {
        let scanner = Arc::clone(&scanner);
        thread::spawn(move || {
            // A browser that goes away in the middle is not a problem.
            let _ = answer(stream, port, &scanner);
        });
    }
    Ok(())
}

/// True when Porthog already answers on this port.
pub fn is_running(port: u16) -> bool {
    let ask = || -> io::Result<String> {
        let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port))?;
        stream.set_read_timeout(Some(Duration::from_millis(500)))?;
        write!(
            stream,
            "GET /api/hello HTTP/1.1\r\nHost: localhost:{port}\r\n\r\n"
        )?;
        let mut text = String::new();
        stream.take(1024).read_to_string(&mut text)?;
        Ok(text)
    };
    ask().is_ok_and(|text| text.ends_with("\r\n\r\nporthog"))
}

fn answer(stream: TcpStream, port: u16, scanner: &Mutex<Scanner>) -> io::Result<()> {
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(TIMEOUT))?;
    let mut lines = BufReader::new((&stream).take(LARGEST_REQUEST)).lines();
    let first = lines.next().transpose()?.unwrap_or_default();
    let mut host = String::new();
    for line in lines {
        let line = line?;
        if line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("host")
        {
            host = value.trim().to_string();
        }
    }

    let mut words = first.split(' ');
    let (method, target) = (
        words.next().unwrap_or_default(),
        words.next().unwrap_or_default(),
    );
    let path = target.split('?').next().unwrap_or_default();

    let text = "text/plain; charset=utf-8";
    if !is_local(&host, port) {
        return send(
            &stream,
            "403 Forbidden",
            text,
            b"Open Porthog through localhost.",
        );
    }
    if method != "GET" {
        return send(
            &stream,
            "405 Method Not Allowed",
            text,
            b"Porthog only reads.",
        );
    }
    match path {
        "/api/hello" => send(&stream, "200 OK", text, b"porthog"),
        "/api/ports" => {
            // A panic in another request must not end this one.
            let mut snapshot = scanner
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .snapshot();
            network::find_addresses(&mut snapshot.processes);
            let body = serde_json::to_vec(&snapshot)?;
            send(&stream, "200 OK", "application/json", &body)
        }
        _ if path.starts_with("/api/icon/") => match app_icon(path) {
            Some(body) => send(&stream, "200 OK", "image/png", &body),
            None => send(&stream, "404 Not Found", text, b"Not found"),
        },
        _ => match FILES.iter().find(|(name, ..)| *name == path) {
            Some((_, kind, body)) => send(&stream, "200 OK", kind, body),
            None => send(&stream, "404 Not Found", text, b"Not found"),
        },
    }
}

/// Takes a process and not a path, so a request cannot pick a file to read.
fn app_icon(path: &str) -> Option<Vec<u8>> {
    let pid = path.strip_prefix("/api/icon/")?.parse().ok()?;
    icon::png(&icon::file(&system::program(pid)?)?)
}

/// A website can point its own domain at 127.0.0.1 and read local servers
/// that way. The Host header still carries the website's name, so anything
/// but this computer's own names is turned away.
fn is_local(host: &str, port: u16) -> bool {
    ["localhost", "127.0.0.1"]
        .iter()
        .any(|name| host.eq_ignore_ascii_case(&format!("{name}:{port}")))
}

fn send(mut stream: &TcpStream, status: &str, kind: &str, body: &[u8]) -> io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\n\
         Cache-Control: no-store\r\nConnection: close\r\n{SECURITY}\r\n",
        body.len()
    )?;
    stream.write_all(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn start() -> u16 {
        let listener = bind(0, false).unwrap();
        let port = listener.local_addr().unwrap().port();
        thread::spawn(|| serve(listener));
        port
    }

    fn ask(port: u16, method: &str, path: &str, host: &str) -> String {
        let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
        write!(stream, "{method} {path} HTTP/1.1\r\nHost: {host}\r\n\r\n").unwrap();
        let mut bytes = Vec::new();
        stream.read_to_end(&mut bytes).unwrap();
        String::from_utf8_lossy(&bytes).into_owned()
    }

    #[test]
    fn lists_itself() {
        let port = start();
        let text = ask(port, "GET", "/api/ports", &format!("localhost:{port}"));
        assert!(text.starts_with("HTTP/1.1 200"), "{text}");
        assert!(text.contains(&format!("\"port\":{port}")), "{text}");
    }

    #[test]
    fn turns_away_other_hosts_and_methods() {
        let port = start();
        let local = format!("127.0.0.1:{port}");
        for host in ["evil.example", "localhost.evil.example", "", "localhost:1"] {
            let text = ask(port, "GET", "/api/ports", host);
            assert!(text.starts_with("HTTP/1.1 403"), "{host}: {text}");
        }
        assert!(ask(port, "POST", "/api/ports", &local).starts_with("HTTP/1.1 405"));
        assert!(ask(port, "GET", "/../Cargo.toml", &local).starts_with("HTTP/1.1 404"));
        for pid in [
            "",
            "0",
            "x",
            "../../etc/hosts",
            &std::process::id().to_string(),
        ] {
            let text = ask(port, "GET", &format!("/api/icon/{pid}"), &local);
            assert!(text.starts_with("HTTP/1.1 404"), "{pid}: {text}");
        }
        assert!(ask(port, "GET", "/?a=b", &local).starts_with("HTTP/1.1 200"));
    }

    /// Porthog collects nothing. See CONTRIBUTING.md before changing this.
    #[test]
    fn browser_view_only_asks_the_command() {
        let page = include_str!("../ui/index.html");
        let style = include_str!("../ui/app.css");
        let script = include_str!("../ui/app.js");
        for (name, text) in [("page", page), ("style", style), ("script", script)] {
            for word in [
                "kobbe",
                "sendBeacon",
                "XMLHttpRequest",
                "WebSocket",
                "EventSource",
            ] {
                assert!(!text.contains(word), "{name} has {word}");
            }
        }
        assert!(!page.contains("//"), "the page loads from elsewhere");
        assert!(!style.contains("@import"), "the style imports a file");
        for file in style.split("url(").skip(1) {
            let own = file.starts_with('/') && !file.starts_with("//");
            assert!(own || file.starts_with("\"data:"), "the style loads a file");
        }
        let requests: Vec<_> = script.split("fetch(").skip(1).collect();
        assert!(!requests.is_empty());
        for request in requests {
            assert!(request[1..].starts_with("/api/"), "asks for something else");
        }
    }

    #[test]
    fn knows_when_it_already_runs() {
        assert!(is_running(start()));
        let other = TcpListener::bind("127.0.0.1:0").unwrap();
        assert!(!is_running(other.local_addr().unwrap().port()));
    }

    #[test]
    fn moves_on_from_a_taken_port() {
        let taken = bind(0, false).unwrap();
        let port = taken.local_addr().unwrap().port();
        assert!(bind(port, false).is_err());
        assert_ne!(bind(port, true).unwrap().local_addr().unwrap().port(), port);
    }
}
