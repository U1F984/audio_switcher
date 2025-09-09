use crate::config::Config;
use anyhow::{Result};
use rumqttc::{Client, MqttOptions, QoS};
use std::time::Duration;

pub struct MqttClient {
    cli: Client,
    cfg: Config,
}

impl MqttClient {
    pub fn new(cfg: &Config) -> Self {
        let mut opts = MqttOptions::new(&cfg.client_id, &cfg.mqtt_host, cfg.mqtt_port);
        opts.set_credentials(&cfg.mqtt_username, &cfg.mqtt_password);
        opts.set_keep_alive(Duration::from_secs(5));
        opts.set_last_will(rumqttc::LastWill {
            topic: format!("{}/availability", cfg.base_state_topic),
            message: "offline".into(),
            qos: QoS::AtLeastOnce,
            retain: true,
        });

        let (cli, mut evts) = Client::new(opts, 10);

        std::thread::spawn(move || {
            let mut iter = evts.iter();
            while iter.next().is_some() {}
        });

        Self { cli, cfg: cfg.clone() }
    }

    pub fn publish_availability(&mut self, s: &str) -> Result<()> {
        self.publish_retained(&format!("{}/availability", self.cfg.base_state_topic), s)
    }

    pub fn publish_retained(&mut self, topic: &str, payload: &str) -> Result<()> {
        println!("Publishing retained message to {topic}: {payload}");
        self.cli.publish(topic, QoS::AtLeastOnce, true, payload)?;
        Ok(())
    }

    pub fn publish_discovery_sensor(&mut self, key: &str, name: &str, state_topic: &str) -> Result<()> {
        let topic = format!("{}/sensor/{}/{}/config", self.cfg.ha_prefix, self.cfg.client_id, key);
        let payload = serde_json::json!({
            "name": format!("{} {}", self.cfg.device_name, name),
            "uniq_id": format!("{}_{}", self.cfg.client_id, key),
            "stat_t": state_topic,
            "avty_t": format!("{}/availability", self.cfg.base_state_topic),
            "dev": {
                "ids": [ self.cfg.client_id ],
                "name": self.cfg.device_name,
                "mf": "you",
                "mdl": "rust-lite-agent"
            }
        }).to_string();
        self.publish_retained(&topic, &payload)
    }
}
