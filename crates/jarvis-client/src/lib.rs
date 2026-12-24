use jarvis_protocol::{DEFAULT_CORE_PORT, PROTOCOL_VERSION};

pub const SERVICE_NAME: &str = "jarvis-client";

pub fn startup_banner() -> String {
    format!(
        "{SERVICE_NAME} v{} (protocol v{PROTOCOL_VERSION}, default core port {DEFAULT_CORE_PORT})",
        env!("CARGO_PKG_VERSION")
    )
}
