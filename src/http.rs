use std::io::{Read, Write};
use std::net::TcpStream;



// ---------------------------------------------------------------------------
// HTTP-server (std-only, thread-per-connection)
// ---------------------------------------------------------------------------

pub(crate) fn respond(stream: &mut TcpStream, status: &str, content_type: &str, body: &[u8]) {
    let head = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        status,
        content_type,
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

/// Statisch bestand met caching (voor de grote mermaid-bibliotheek).
pub(crate) fn respond_asset(stream: &mut TcpStream, status: &str, content_type: &str, body: &[u8]) {
    let head = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: public, max-age=86400\r\nConnection: close\r\n\r\n",
        status,
        content_type,
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

pub(crate) fn respond_redirect(stream: &mut TcpStream, location: &str) {
    let head = format!(
        "HTTP/1.1 303 See Other\r\nLocation: {}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        location
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.flush();
}

/// Leest het volledige verzoek (headers + body volgens Content-Length).
/// V14: de body wordt ook als ruwe bytes teruggegeven (binaire uploads, bijv. pdf/docx).
pub(crate) fn read_request(stream: &mut TcpStream) -> Option<(String, String, String, Vec<u8>)> {
    const MAX: usize = 16 * 1024 * 1024;
    let mut data: Vec<u8> = Vec::with_capacity(8192);
    let mut tmp = [0u8; 8192];
    let header_end;
    loop {
        let n = stream.read(&mut tmp).ok()?;
        if n == 0 {
            return None;
        }
        data.extend_from_slice(&tmp[..n]);
        if let Some(pos) = find_subsequence(&data, b"\r\n\r\n") {
            header_end = pos;
            break;
        }
        if data.len() > MAX {
            return None;
        }
    }
    let headers = String::from_utf8_lossy(&data[..header_end]).into_owned();
    let content_length: usize = headers
        .lines()
        .find_map(|l| {
            let l = l.to_ascii_lowercase();
            l.strip_prefix("content-length:")
                .and_then(|v| v.trim().parse::<usize>().ok())
        })
        .unwrap_or(0)
        .min(MAX);
    let mut body = data[header_end + 4..].to_vec();
    while body.len() < content_length {
        let n = stream.read(&mut tmp).ok()?;
        if n == 0 {
            break;
        }
        body.extend_from_slice(&tmp[..n]);
    }
    body.truncate(content_length);

    let mut lines = headers.lines();
    let request_line = lines.next()?;
    let mut parts = request_line.split_whitespace();
    let method = parts.next()?.to_string();
    let target = parts.next().unwrap_or("/").to_string();
    Some((
        method,
        target,
        String::from_utf8_lossy(&body).into_owned(),
        body,
    ))
}

pub(crate) fn find_subsequence(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}
