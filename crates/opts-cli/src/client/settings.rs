//! The settings a control client connects with: host, port, token and timeout.

use std::time::Duration;

#[derive(Debug, Clone)]
pub struct ClientConfig {
    /// Host name or address of the control server.
    pub host: String,
    /// TCP port.
    pub port: u16,
    /// Token for `auth`, when the server requires one.
    pub token: Option<String>,
    /// Connect and read timeout.
    pub timeout: Duration,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".into(),
            port: crate::protocol::DEFAULT_PORT,
            token: None,
            timeout: Duration::from_secs(10),
        }
    }
}
