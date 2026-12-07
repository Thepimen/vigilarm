use std::env;
use std::net::SocketAddr;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub bind_addr: SocketAddr,
    pub database_url: String,
    pub log_filter: String,
}

impl AppConfig {
    pub fn from_env() -> Result<Self, String> {
        let bind_raw = env::var("SIEM_BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".to_string());
        let bind_addr: SocketAddr = bind_raw
            .parse()
            .map_err(|e| format!("Invalid SIEM_BIND_ADDR '{bind_raw}': {e}"))?;

        let database_url = env::var("SIEM_DATABASE_URL")
            .unwrap_or_else(|_| "sqlite:///var/lib/mini-siem/siem.db".to_string());

        let log_filter = env::var("RUST_LOG")
            .unwrap_or_else(|_| "mini_siem=info,tower_http=info".to_string());

        Ok(Self {
            bind_addr,
            database_url,
            log_filter,
        })
    }
}
