use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::time::Duration;

use jarvis_protocol::HealthStatus;

use crate::SERVICE_NAME;

const MAX_REQUEST_BYTES: usize = 4096;
const MAX_DRAIN_BYTES: u64 = 4096;
const DRAIN_TIMEOUT: Duration = Duration::from_millis(200);

struct HttpResponse {
    status_line: &'static str,
    extra_header: Option<(&'static str, &'static str)>,
    body: String,
}

impl HttpResponse {
    fn json(status_line: &'static str, body: String) -> Self {
        Self {
            status_line,
            extra_header: None,
            body,
        }
    }

    fn bad_request() -> Self {
        Self::json("400 Bad Request", "{\"error\":\"bad_request\"}".to_owned())
    }

    fn method_not_allowed() -> Self {
        Self {
            status_line: "405 Method Not Allowed",
            extra_header: Some(("Allow", "GET")),
            body: "{\"error\":\"method_not_allowed\"}".to_owned(),
        }
    }

    fn into_bytes(self) -> Vec<u8> {
        let mut response = format!(
            "HTTP/1.1 {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n",
            self.status_line,
            self.body.len()
        );
        if let Some((name, value)) = self.extra_header {
            response.push_str(name);
            response.push_str(": ");
            response.push_str(value);
            response.push_str("\r\n");
        }
        response.push_str("\r\n");
        response.push_str(&self.body);
        response.into_bytes()
    }
}

fn read_request_line(stream: &mut TcpStream) -> io::Result<Option<String>> {
    let mut buffer = [0u8; MAX_REQUEST_BYTES];
    let mut total = 0;

    while total < MAX_REQUEST_BYTES {
        let bytes_read = stream.read(&mut buffer[total..])?;
        if bytes_read == 0 {
            break;
        }
        total += bytes_read;
        if let Some(newline_pos) = buffer[..total].iter().position(|byte| *byte == b'\n') {
            let line_bytes = buffer[..newline_pos]
                .strip_suffix(b"\r")
                .unwrap_or(&buffer[..newline_pos]);
            return Ok(std::str::from_utf8(line_bytes).ok().map(str::to_owned));
        }
    }

    Ok(None)
}

fn route_request(request_line: &str) -> HttpResponse {
    let mut parts = request_line.split(' ');
    let (Some(method), Some(path), Some(version), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return HttpResponse::bad_request();
    };
    if !matches!(version, "HTTP/1.0" | "HTTP/1.1") {
        return HttpResponse::bad_request();
    }

    if path == "/health" {
        if method == "GET" {
            return HttpResponse::json("200 OK", HealthStatus::ok(SERVICE_NAME).to_json());
        }
        return HttpResponse::method_not_allowed();
    }

    HttpResponse::json("404 Not Found", "{\"error\":\"not_found\"}".to_owned())
}

pub(crate) fn handle_connection(mut stream: TcpStream) -> io::Result<()> {
    let response = match read_request_line(&mut stream)? {
        Some(request_line) => route_request(&request_line),
        None => HttpResponse::bad_request(),
    };

    stream.write_all(&response.into_bytes())?;
    stream.flush()?;
    let _ = stream.shutdown(Shutdown::Write);
    let _ = stream.set_read_timeout(Some(DRAIN_TIMEOUT));
    let mut sink = [0u8; 512];
    let mut drained = 0u64;
    while drained < MAX_DRAIN_BYTES {
        match stream.read(&mut sink) {
            Ok(0) | Err(_) => break,
            Ok(count) => drained += count as u64,
        }
    }
    Ok(())
}
