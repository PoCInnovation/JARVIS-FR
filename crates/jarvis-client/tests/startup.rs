use jarvis_client::startup_banner;
use jarvis_protocol::{DEFAULT_CORE_PORT, PROTOCOL_VERSION};

#[test]
fn startup_banner_contains_service_and_protocol_metadata() {
    let banner = startup_banner();
    assert!(banner.contains("jarvis-client"));
    assert!(banner.contains(PROTOCOL_VERSION));
    assert!(banner.contains(&DEFAULT_CORE_PORT.to_string()));
}
