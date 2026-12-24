pub mod config;
pub mod health;
pub mod http;
pub mod server;

pub const SERVICE_NAME: &str = "jarvis-core";

pub use config::{ConfigError, CoreConfig};
pub use health::{check_health, verify_health_response};
pub use server::{ConnectionPermit, CoreServer};
