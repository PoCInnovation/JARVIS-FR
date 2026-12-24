mod common;

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use jarvis_core::SERVICE_NAME;
use jarvis_protocol::HealthStatus;

fn send_raw_request(addr: &str, payload: &[u8]) -> String {
    let mut stream = TcpStream::connect(addr).expect("connect to test server");
    let timeout = Some(Duration::from_secs(2));
    stream.set_read_timeout(timeout).expect("set read timeout");
    stream
        .set_write_timeout(timeout)
        .expect("set write timeout");
    stream.write_all(payload).expect("write request");
    stream.flush().expect("flush request");

    let mut response = String::new();
    stream.read_to_string(&mut response).expect("read response");
    response
}

#[test]
fn health_endpoint_returns_200_and_expected_json() {
    let (addr, handle) = common::start_ephemeral_server();
    let response = send_raw_request(
        &addr,
        b"GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    );
    handle.join().expect("server thread").expect("serve_one");

    let expected_body = HealthStatus::ok(SERVICE_NAME).to_json();
    assert!(response.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(response.contains("Content-Type: application/json\r\n"));
    assert!(response.ends_with(&format!("\r\n\r\n{expected_body}")));
}

#[test]
fn health_endpoint_ignores_non_utf8_header_bytes_after_request_line() {
    let (addr, handle) = common::start_ephemeral_server();
    let response = send_raw_request(
        &addr,
        b"GET /health HTTP/1.1\r\nHost: localhost\r\nUser-Agent: caf\xe9\r\n\r\n",
    );
    handle.join().expect("server thread").expect("serve_one");

    assert!(response.starts_with("HTTP/1.1 200 OK\r\n"));
}

#[test]
fn health_endpoint_rejects_non_get_with_405() {
    let (addr, handle) = common::start_ephemeral_server();
    let response = send_raw_request(
        &addr,
        b"POST /health HTTP/1.1\r\nHost: localhost\r\nContent-Length: 5\r\n\r\nhello",
    );
    handle.join().expect("server thread").expect("serve_one");

    assert!(response.starts_with("HTTP/1.1 405 Method Not Allowed\r\n"));
    assert!(response.contains("Allow: GET\r\n"));
    assert!(response.ends_with("\r\n\r\n{\"error\":\"method_not_allowed\"}"));
}

#[test]
fn unknown_path_returns_404() {
    let (addr, handle) = common::start_ephemeral_server();
    let response = send_raw_request(
        &addr,
        b"GET /unknown HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    );
    handle.join().expect("server thread").expect("serve_one");

    assert!(response.starts_with("HTTP/1.1 404 Not Found\r\n"));
    assert!(response.ends_with("\r\n\r\n{\"error\":\"not_found\"}"));
}

#[test]
fn malformed_requests_return_400() {
    for payload in [
        b"INVALID\r\n\r\n".as_slice(),
        b"GET /health HTTP/1.abc\r\n\r\n".as_slice(),
        b"GET /health HTTP/1.\r\n\r\n".as_slice(),
        "GET\u{00a0}/health\u{00a0}HTTP/1.1\r\n\r\n".as_bytes(),
    ] {
        let (addr, handle) = common::start_ephemeral_server();
        let response = send_raw_request(&addr, payload);
        handle.join().expect("server thread").expect("serve_one");

        assert!(response.starts_with("HTTP/1.1 400 Bad Request\r\n"));
        assert!(response.ends_with("\r\n\r\n{\"error\":\"bad_request\"}"));
    }
}
