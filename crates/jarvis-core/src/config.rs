use std::env;
use std::error::Error;
use std::fmt;

use jarvis_protocol::DEFAULT_CORE_PORT;

const DEFAULT_HOST: &str = "127.0.0.1";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    InvalidHost(String),
    InvalidPort(String),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidHost(value) => write!(formatter, "invalid JARVIS_CORE_HOST: {value:?}"),
            Self::InvalidPort(value) => write!(formatter, "invalid JARVIS_CORE_PORT: {value:?}"),
        }
    }
}

impl Error for ConfigError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoreConfig {
    pub host: String,
    pub port: u16,
}

impl CoreConfig {
    pub fn new(host: impl Into<String>, port: u16) -> Self {
        Self {
            host: host.into(),
            port,
        }
    }

    pub fn bind_addr(&self) -> String {
        format_host_port(&self.host, self.port)
    }

    pub fn healthcheck_addr(&self) -> String {
        let probe_host = match self.host.as_str() {
            "0.0.0.0" => "127.0.0.1",
            "::" | "[::]" => "[::1]",
            other => other,
        };
        format_host_port(probe_host, self.port)
    }

    pub fn from_env() -> Result<Self, ConfigError> {
        let host = read_utf8_env("JARVIS_CORE_HOST").map_err(ConfigError::InvalidHost)?;
        let port = read_utf8_env("JARVIS_CORE_PORT").map_err(ConfigError::InvalidPort)?;
        Self::from_lookup(|key| match key {
            "JARVIS_CORE_HOST" => host.clone(),
            "JARVIS_CORE_PORT" => port.clone(),
            _ => None,
        })
    }

    pub fn from_lookup<F>(lookup: F) -> Result<Self, ConfigError>
    where
        F: Fn(&str) -> Option<String>,
    {
        let host = lookup("JARVIS_CORE_HOST")
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| DEFAULT_HOST.to_owned());

        let port = match lookup("JARVIS_CORE_PORT") {
            None => DEFAULT_CORE_PORT,
            Some(raw) => match raw.trim().parse::<u16>() {
                Ok(parsed) if parsed > 0 => parsed,
                _ => return Err(ConfigError::InvalidPort(raw)),
            },
        };

        Ok(Self { host, port })
    }
}

fn read_utf8_env(key: &str) -> Result<Option<String>, String> {
    match env::var_os(key) {
        None => Ok(None),
        Some(value) => value
            .into_string()
            .map(Some)
            .map_err(|raw| raw.to_string_lossy().into_owned()),
    }
}

fn format_host_port(host: &str, port: u16) -> String {
    if host.contains(':') && !host.starts_with('[') {
        format!("[{host}]:{port}")
    } else {
        format!("{host}:{port}")
    }
}
