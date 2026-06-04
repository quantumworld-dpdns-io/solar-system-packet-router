use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub bind_addr: String,
    pub dragonfly_url: String,
    pub grpc_port: u16,
    pub log_level: String,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        Ok(Self {
            bind_addr: std::env::var("ROUTER_BIND_ADDR")
                .unwrap_or_else(|_| "0.0.0.0:8080".into()),
            dragonfly_url: std::env::var("DRAGONFLY_URL")
                .unwrap_or_else(|_| "redis://dragonfly:6379".into()),
            grpc_port: std::env::var("ROUTER_GRPC_PORT")
                .unwrap_or_else(|_| "9090".into())
                .parse()?,
            log_level: std::env::var("LOG_LEVEL")
                .unwrap_or_else(|_| "debug".into()),
        })
    }
}
