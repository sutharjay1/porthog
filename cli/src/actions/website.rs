//! Finds out whether a port belongs to a website, by asking it.

use std::io::{Read, Write};
use std::net::{IpAddr, TcpStream};
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_millis(700);

/// Every request must name its host, so most servers refuse this one before
/// the project's own code sees it. It starts no work and logs no error there.
const NO_HOST: &[u8] = b"HEAD / HTTP/1.1\r\nConnection: close\r\n\r\n";

/// The start of an encrypted connection with nothing in it. A server that
/// speaks TLS answers with a TLS alert.
const EMPTY_HELLO: &[u8] = &[0x16, 3, 1, 0, 4, 1, 0, 0, 0];
const TLS_ALERT: u8 = 0x15;
const TLS_HANDSHAKE: u8 = 0x16;

/// `http`, `https`, or None for a database or anything else that no browser
/// can open.
pub fn scheme(address: IpAddr, port: u16) -> Option<&'static str> {
    let answer = ask(address, port, NO_HOST, 512);
    let text = String::from_utf8_lossy(&answer);
    // Some servers explain in plain text that they expect https.
    if text.starts_with("HTTP/1.") && !text.contains("HTTPS server") && !text.contains("HTTPS port")
    {
        return Some("http");
    }
    let answer = ask(address, port, EMPTY_HELLO, 1);
    matches!(answer.first(), Some(&(TLS_ALERT | TLS_HANDSHAKE))).then_some("https")
}

/// True when the server turns away a visitor who comes by another name, as
/// Vite does.
pub fn refuses_names(address: IpAddr, port: u16) -> bool {
    let question = "GET / HTTP/1.1\r\nHost: porthog.trycloudflare.com\r\n\
         Accept: text/html\r\nConnection: close\r\n\r\n";
    let answer = ask(address, port, question.as_bytes(), 2048);
    let text = String::from_utf8_lossy(&answer);
    let status = text.split(' ').nth(1).unwrap_or_default();
    matches!(status, "400" | "403" | "421") || text.contains("Invalid Host header")
}

/// The first bytes of the answer. Empty when there is none.
fn ask(address: IpAddr, port: u16, question: &[u8], most: u64) -> Vec<u8> {
    let mut answer = Vec::new();
    if let Ok(mut stream) = TcpStream::connect_timeout(&(address, port).into(), TIMEOUT) {
        let _ = stream.set_read_timeout(Some(TIMEOUT));
        let _ = stream.set_write_timeout(Some(TIMEOUT));
        if stream.write_all(question).is_ok() {
            // What came before an error still counts.
            let _ = stream.take(most).read_to_end(&mut answer);
        }
    }
    answer
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{Ipv4Addr, TcpListener};

    const HERE: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);

    /// Answers each connection by what it was asked.
    fn serve(answer: fn(&[u8]) -> &'static [u8]) -> u16 {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                let mut question = [0; 1024];
                let length = stream.read(&mut question).unwrap_or(0);
                let _ = stream.write_all(answer(&question[..length]));
            }
        });
        port
    }

    #[test]
    fn tells_websites_from_the_rest() {
        let web = serve(|_| b"HTTP/1.1 204 No Content\r\n\r\n");
        assert_eq!(scheme(HERE, web), Some("http"));
        let secure = serve(|question| match question[0] {
            0x16 => &[0x15, 3, 1, 0, 2, 2, 50],
            _ => b"",
        });
        assert_eq!(scheme(HERE, secure), Some("https"));
        let explains = serve(|question| match question[0] {
            0x16 => &[0x15, 3, 1, 0, 2, 2, 50],
            _ => {
                b"HTTP/1.0 400 Bad Request\r\n\r\nClient sent an HTTP request to an HTTPS server.\n"
            }
        });
        assert_eq!(scheme(HERE, explains), Some("https"));
        let redis = serve(|_| b"-ERR unknown command 'HEAD'\r\n");
        assert_eq!(scheme(HERE, redis), None);
        let silent = serve(|_| b"");
        assert_eq!(scheme(HERE, silent), None);
    }

    #[test]
    fn notices_a_server_that_wants_its_own_name() {
        assert!(refuses_names(
            HERE,
            serve(|_| b"HTTP/1.1 403 Forbidden\r\n\r\nBlocked request.")
        ));
        assert!(!refuses_names(
            HERE,
            serve(|_| b"HTTP/1.1 200 OK\r\n\r\nHi")
        ));
    }
}
