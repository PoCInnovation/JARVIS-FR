use std::fmt;

pub const PROTOCOL_VERSION: &str = "0.1.0";
pub const DEFAULT_CORE_PORT: u16 = 7700;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventDomain {
    Session,
    Agent,
    Capability,
}

impl EventDomain {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Session => "session",
            Self::Agent => "agent",
            Self::Capability => "capability",
        }
    }
}

impl fmt::Display for EventDomain {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealthStatus {
    pub status: &'static str,
    pub service: &'static str,
    pub protocol_version: &'static str,
}

impl HealthStatus {
    pub const fn ok(service: &'static str) -> Self {
        Self {
            status: "ok",
            service,
            protocol_version: PROTOCOL_VERSION,
        }
    }

    pub fn to_json(&self) -> String {
        let mut json = String::with_capacity(64);
        json.push_str("{\"status\":\"");
        push_json_escaped(&mut json, self.status);
        json.push_str("\",\"service\":\"");
        push_json_escaped(&mut json, self.service);
        json.push_str("\",\"protocol_version\":\"");
        push_json_escaped(&mut json, self.protocol_version);
        json.push_str("\"}");
        json
    }
}

fn push_json_escaped(out: &mut String, value: &str) {
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {
                let code = u32::from(c);
                out.push_str(&format!("\\u{code:04x}"));
            }
            c => out.push(c),
        }
    }
}
