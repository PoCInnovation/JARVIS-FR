use std::collections::HashMap;

use jarvis_core::{ConfigError, CoreConfig};
use jarvis_protocol::DEFAULT_CORE_PORT;

#[test]
fn config_from_lookup_uses_defaults() {
    let env_map: HashMap<&str, &str> = HashMap::new();
    let config = CoreConfig::from_lookup(|key| env_map.get(key).copied().map(str::to_owned))
        .expect("default config");

    assert_eq!(config.host, "127.0.0.1");
    assert_eq!(config.port, DEFAULT_CORE_PORT);
    assert_eq!(config.bind_addr(), "127.0.0.1:7700");
    assert_eq!(config.healthcheck_addr(), "127.0.0.1:7700");
}

#[test]
fn config_from_lookup_accepts_valid_values_and_maps_wildcard_hosts() {
    let env_map = HashMap::from([
        ("JARVIS_CORE_HOST", "0.0.0.0"),
        ("JARVIS_CORE_PORT", "8080"),
    ]);
    let config = CoreConfig::from_lookup(|key| env_map.get(key).copied().map(str::to_owned))
        .expect("custom config");

    assert_eq!(config.host, "0.0.0.0");
    assert_eq!(config.port, 8080);
    assert_eq!(config.healthcheck_addr(), "127.0.0.1:8080");

    let ipv6_any = CoreConfig::new("::", 7700);
    assert_eq!(ipv6_any.bind_addr(), "[::]:7700");
    assert_eq!(ipv6_any.healthcheck_addr(), "[::1]:7700");

    let ipv6_loopback = CoreConfig::new("::1", 7701);
    assert_eq!(ipv6_loopback.bind_addr(), "[::1]:7701");
    assert_eq!(ipv6_loopback.healthcheck_addr(), "[::1]:7701");

    let ipv4_custom = CoreConfig::new("127.0.0.2", 7702);
    assert_eq!(ipv4_custom.healthcheck_addr(), "127.0.0.2:7702");
}

#[test]
fn config_from_lookup_rejects_invalid_and_zero_ports() {
    for invalid in ["", "abc", "0", "70000"] {
        let env_map = HashMap::from([("JARVIS_CORE_PORT", invalid)]);
        let err = CoreConfig::from_lookup(|key| env_map.get(key).copied().map(str::to_owned))
            .expect_err("port should be rejected");
        assert_eq!(err, ConfigError::InvalidPort(invalid.to_owned()));
    }
}
