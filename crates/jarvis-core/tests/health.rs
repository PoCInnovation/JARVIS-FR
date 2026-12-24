mod common;

use std::net::TcpListener;

use jarvis_core::{SERVICE_NAME, check_health, verify_health_response};
use jarvis_protocol::HealthStatus;

#[test]
fn verify_health_response_rejects_spoofed_or_non_200_responses() {
    let expected = HealthStatus::ok(SERVICE_NAME).to_json();
    let valid = format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{expected}");
    assert!(verify_health_response(valid.as_bytes()).is_ok());

    let spoofed_status =
        format!("HTTP/1.1 200 OKAY\r\nX-Spoof: \"status\":\"ok\"\r\n\r\n{expected}");
    assert!(verify_health_response(spoofed_status.as_bytes()).is_err());

    let spoofed_header =
        b"HTTP/1.1 200 OK\r\nX-Spoof: \"status\":\"ok\"\r\n\r\n{\"status\":\"error\"}";
    assert!(verify_health_response(spoofed_header).is_err());

    let wrong_service =
        b"HTTP/1.1 200 OK\r\n\r\n{\"status\":\"ok\",\"service\":\"other\",\"protocol_version\":\"0.1.0\"}";
    assert!(verify_health_response(wrong_service).is_err());
}

#[test]
fn check_health_succeeds_for_running_server_and_fails_when_closed() {
    let (addr, handle) = common::start_ephemeral_server();
    let result = check_health(&addr);
    handle.join().expect("server thread").expect("serve_one");
    assert!(result.is_ok());

    let closed_listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
    let closed_addr = closed_listener
        .local_addr()
        .expect("local addr")
        .to_string();
    drop(closed_listener);

    assert!(check_health(&closed_addr).is_err());
}
