//! A small web server for the page. It answers this computer only. The page
//! reads with GET. A POST presses a button, and only Porthog's own page may.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::actions::{self, Refusal, Target, Tunnel, Tunnels};
use crate::scan::{Scanner, Snapshot};
use crate::{icon, network, system};

const TIMEOUT: Duration = Duration::from_secs(5);
/// More than any browser sends in its headers.
const LARGEST_REQUEST: u64 = 32 * 1024;

/// More than any button of the page sends.
const LARGEST_BODY: u64 = 1024;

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

/// The snapshot, and what the page itself turned on.
#[derive(Serialize)]
struct Page {
    #[serde(flatten)]
    snapshot: Snapshot,
    tunnels: Vec<Tunnel>,
}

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
    let tunnels = Tunnels::default();
    for stream in listener.incoming().flatten() {
        let scanner = Arc::clone(&scanner);
        let tunnels = tunnels.clone();
        thread::spawn(move || {
            // A browser that goes away in the middle is not a problem.
            let _ = answer(stream, port, &scanner, &tunnels);
        });
    }
    Ok(())
}

/// How the answer of Porthog starts.
const HELLO: &[u8; 15] = b"HTTP/1.1 200 OK";

/// True when Porthog already answers on this port.
pub fn is_running(port: u16) -> bool {
    let ask = || -> io::Result<String> {
        let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port))?;
        stream.set_read_timeout(Some(Duration::from_millis(500)))?;
        write!(
            stream,
            "GET /api/hello HTTP/1.1\r\nHost: localhost:{port}\r\nConnection: close\r\n\r\n"
        )?;
        // Most other servers say no here. Some then keep the connection open,
        // and waiting for its end would hold up the page.
        let mut start = [0; HELLO.len()];
        stream.read_exact(&mut start)?;
        if start != *HELLO {
            return Ok(String::new());
        }
        let mut text = String::new();
        stream.take(1024).read_to_string(&mut text)?;
        Ok(text)
    };
    ask().is_ok_and(|text| text.ends_with("\r\n\r\nporthog"))
}

fn answer(
    stream: TcpStream,
    port: u16,
    scanner: &Mutex<Scanner>,
    tunnels: &Tunnels,
) -> io::Result<()> {
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(TIMEOUT))?;
    let mut reader = BufReader::new((&stream).take(LARGEST_REQUEST));
    let mut first = String::new();
    reader.read_line(&mut first)?;
    let (mut host, mut origin, mut kind, mut length) = Default::default();
    loop {
        let mut line = String::new();
        reader.read_line(&mut line)?;
        let Some((name, value)) = line.split_once(':') else {
            break;
        };
        let value = value.trim().to_string();
        match name.to_ascii_lowercase().as_str() {
            "host" => host = value,
            "origin" => origin = value,
            "content-type" => kind = value,
            "content-length" => length = value,
            _ => {}
        }
    }
    // Read even what is refused. Closing with something unread drops the
    // connection, and the page may never see the answer.
    let mut body = Vec::new();
    let length = length.parse().unwrap_or(0);
    reader.take(length).read_to_end(&mut body)?;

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
    if method == "POST" && path.starts_with("/api/") {
        if !is_own_page(&origin, &host) || kind != "application/json" {
            return send(
                &stream,
                "403 Forbidden",
                text,
                b"Only Porthog's own page can do this.",
            );
        }
        if length > LARGEST_BODY {
            return send(&stream, "413 Content Too Large", text, b"Too large");
        }
        let result = match path {
            "/api/open" => press(&body, actions::open),
            "/api/tunnel" => press(&body, |request| actions::tunnel(tunnels, request)),
            _ => return send(&stream, "404 Not Found", text, b"Not found"),
        };
        return match result {
            Ok(()) => send(&stream, "200 OK", text, b""),
            Err(why) => send(&stream, "409 Conflict", text, why.as_bytes()),
        };
    }
    if method != "GET" {
        return send(
            &stream,
            "405 Method Not Allowed",
            text,
            b"Porthog does not take this.",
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
            let page = Page {
                snapshot,
                tunnels: tunnels.list(),
            };
            send_json(&stream, &page)
        }
        "/api/actions" => send_json(&stream, &actions::offer()),
        _ if path.starts_with("/api/website/") => {
            send_json(&stream, &website_target(path).and_then(actions::website))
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

/// Reads the process and the port from `/api/website/12/3000`.
fn website_target(path: &str) -> Option<Target> {
    let (pid, port) = path.strip_prefix("/api/website/")?.split_once('/')?;
    Some(Target {
        pid: pid.parse().ok()?,
        port: port.parse().ok()?,
    })
}

fn press<T: DeserializeOwned>(
    body: &[u8],
    action: impl FnOnce(&T) -> Result<(), Refusal>,
) -> Result<(), Refusal> {
    let request = serde_json::from_slice(body).map_err(|_| "Porthog did not understand this.")?;
    action(&request)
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

/// A browser says which page sends a POST, and a page cannot change that. Any
/// other website, and any other server on this computer, has another origin.
/// The host is checked before this.
fn is_own_page(origin: &str, host: &str) -> bool {
    !host.is_empty() && origin.eq_ignore_ascii_case(&format!("http://{host}"))
}

fn send_json(stream: &TcpStream, value: &impl Serialize) -> io::Result<()> {
    let body = serde_json::to_vec(value)?;
    send(stream, "200 OK", "application/json", &body)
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
        assert!(ask(port, "PUT", "/api/ports", &local).starts_with("HTTP/1.1 405"));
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

    #[test]
    fn only_its_own_page_presses_buttons() {
        let port = start();
        let press = |headers: &str, body: &str| {
            let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
            write!(
                stream,
                "POST /api/open HTTP/1.1\r\nHost: localhost:{port}\r\n{headers}Content-Length: {}\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
            let mut text = String::new();
            stream.read_to_string(&mut text).unwrap();
            text
        };
        let json = "Content-Type: application/json\r\n";
        let own = format!("Origin: http://localhost:{port}\r\n");
        // No app has this id, so nothing opens here.
        let body = format!(
            r#"{{"pid":{},"port":{port},"with":"no such app"}}"#,
            std::process::id()
        );
        for origin in [
            "",
            "Origin: null\r\n",
            "Origin: https://evil.example\r\n",
            "Origin: http://localhost:3000\r\n",
            &format!("Origin: http://127.0.0.1:{port}\r\n"),
            &format!("Origin: http://localhost:{port}.evil.example\r\n"),
        ] {
            let text = press(&format!("{json}{origin}"), &body);
            assert!(text.starts_with("HTTP/1.1 403"), "{origin}: {text}");
        }
        let form = "Content-Type: text/plain\r\n";
        assert!(press(&format!("{form}{own}"), &body).starts_with("HTTP/1.1 403"));
        let own = format!("{json}{own}");
        assert!(press(&own, &body).starts_with("HTTP/1.1 409"));
        assert!(press(&own, "{").starts_with("HTTP/1.1 409"));
        assert!(press(&own, &" ".repeat(2000)).starts_with("HTTP/1.1 413"));
        // Another page cannot ask for permission either.
        let host = format!("localhost:{port}");
        assert!(ask(port, "OPTIONS", "/api/open", &host).starts_with("HTTP/1.1 405"));
        assert!(ask(port, "GET", "/api/open", &host).starts_with("HTTP/1.1 404"));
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
    fn does_not_wait_for_a_server_that_stays_connected() {
        let other = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = other.local_addr().unwrap().port();
        let (done, wait) = std::sync::mpsc::channel::<()>();
        let server = thread::spawn(move || {
            let (mut stream, _) = other.accept().unwrap();
            let _ = stream.read(&mut [0; 1024]);
            let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
            // Holds the connection until the question below has its answer.
            let _ = wait.recv();
        });
        let start = std::time::Instant::now();
        assert!(!is_running(port));
        let took = start.elapsed();
        drop(done);
        server.join().unwrap();
        assert!(took < Duration::from_millis(400), "took {took:?}");
    }

    #[test]
    fn moves_on_from_a_taken_port() {
        let taken = bind(0, false).unwrap();
        let port = taken.local_addr().unwrap().port();
        assert!(bind(port, false).is_err());
        assert_ne!(bind(port, true).unwrap().local_addr().unwrap().port(), port);
    }
}
