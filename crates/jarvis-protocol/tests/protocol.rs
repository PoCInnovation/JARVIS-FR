use jarvis_protocol::{EventDomain, HealthStatus, PROTOCOL_VERSION};

#[test]
fn event_domain_strings_and_display_match() {
    let cases = [
        (EventDomain::Session, "session"),
        (EventDomain::Agent, "agent"),
        (EventDomain::Capability, "capability"),
    ];

    for (domain, expected) in cases {
        assert_eq!(domain.as_str(), expected);
        assert_eq!(domain.to_string(), expected);
    }
}

#[test]
fn health_status_ok_serializes_expected_json() {
    let status = HealthStatus::ok("jarvis-core");
    assert_eq!(
        status,
        HealthStatus {
            status: "ok",
            service: "jarvis-core",
            protocol_version: PROTOCOL_VERSION,
        }
    );
    assert_eq!(
        status.to_json(),
        format!(
            "{{\"status\":\"ok\",\"service\":\"jarvis-core\",\"protocol_version\":\"{PROTOCOL_VERSION}\"}}"
        )
    );
}

#[test]
fn health_status_escapes_special_json_characters() {
    let status = HealthStatus {
        status: "ok",
        service: "svc\"\\\n\x01",
        protocol_version: "0.1.0",
    };
    assert_eq!(
        status.to_json(),
        "{\"status\":\"ok\",\"service\":\"svc\\\"\\\\\\n\\u0001\",\"protocol_version\":\"0.1.0\"}"
    );
}
