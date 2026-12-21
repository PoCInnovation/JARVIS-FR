use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

use jarvis_protocol::HealthStatus;

use crate::SERVICE_NAME;
use crate::server::configure_stream;

const MAX_HEALTH_RESPONSE_BYTES: usize = 4096;
const HEALTHCHECK_TIMEOUT: Duration = Duration::from_secs(2);

pub fn verify_health_response(response: &[u8]) -> Result<(), String> {
    let text = std::str::from_utf8(response)
        .map_err(|err| format!("invalid UTF-8 in healthcheck response: {err}"))?;
    let Some((head, body)) = text.split_once("\r\n\r\n") else {
        return Err("malformed healthcheck response".to_owned());
    };
    let Some(status_line) = head.lines().next() else {
        return Err("empty healthcheck response".to_owned());
    };
    if status_line != "HTTP/1.1 200 OK" {
        return Err(format!("unexpected healthcheck status: {status_line}"));
    }
    let expected_body = HealthStatus::ok(SERVICE_NAME).to_json();
    if body != expected_body {
        return Err(format!("unexpected healthcheck body: {body}"));
    }
    Ok(())
}

pub fn check_health(addr: &str) -> Result<(), String> {
    let socket_addr = addr
        .to_socket_addrs()
        .map_err(|err| format!("failed to resolve {addr}: {err}"))?
        .next()
        .ok_or_else(|| format!("no address resolved for {addr}"))?;

    let mut stream = TcpStream::connect_timeout(&socket_addr, HEALTHCHECK_TIMEOUT)
        .map_err(|err| format!("failed to connect to {addr}: {err}"))?;
    configure_stream(&stream, HEALTHCHECK_TIMEOUT)
        .map_err(|err| format!("failed to configure healthcheck stream: {err}"))?;

    let request = "GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n";
    stream
        .write_all(request.as_bytes())
        .map_err(|err| format!("failed to write healthcheck request: {err}"))?;
    stream
        .flush()
        .map_err(|err| format!("failed to flush healthcheck request: {err}"))?;

    let mut response = Vec::new();
    stream
        .take(MAX_HEALTH_RESPONSE_BYTES as u64)
        .read_to_end(&mut response)
        .map_err(|err| format!("failed to read healthcheck response: {err}"))?;

    verify_health_response(&response)
}
