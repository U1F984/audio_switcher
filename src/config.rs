use serde::Deserialize;
use anyhow::{Result, Context};
use std::fs;

#[derive(Deserialize, Clone)]
pub struct Config {
    pub client_id: String,
    pub device_name: String,
    pub mqtt_host: String,
    pub mqtt_port: u16,
    pub mqtt_username: String,
    pub mqtt_password: String,
    pub base_state_topic: String,
    pub ha_prefix: String,
    pub headphones: String,
    pub speakers: String,
}

pub fn load() -> Result<Config> {
    let data = fs::read_to_string("config.toml").context("config.toml lesen")?;
    let mut cfg: Config = toml::from_str(&data).context("config.toml parse")?;
    if cfg.base_state_topic.is_empty() {
        cfg.base_state_topic = format!("home/{}/{}", cfg.client_id, "state");
    }
    Ok(cfg)
}
