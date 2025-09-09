#![windows_subsystem = "windows"]

mod audio;
mod config;
mod mqtt;

use crate::audio::{default_device_name, set_audio_device};
use crate::mqtt::MqttClient;
use anyhow::Result;
use mki::{Action, InhibitEvent, Keyboard, State, bind_key};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use tauri_winrt_notification::Toast;

fn main() -> Result<()> {
    let cfg = config::load()?;

    let mut client = MqttClient::new(&cfg);
    client.publish_availability("online")?;
    client.publish_discovery_sensor(
        "audio_device",
        "Audio Device",
        &format!("{}/audio_device/state", cfg.base_state_topic),
    )?;

    let toggler = Arc::new(Mutex::new(Toggler::new(cfg, client)?));

    bind_key(
        Keyboard::Other(180), // mail key
        Action {
            callback: Box::new(move |_event, state| {
                if state == State::Pressed
                    && let Err(e) = toggler.lock().unwrap().toggle()
                {
                    println!("Toggle error: {e:?}");
                }
            }),
            inhibit: InhibitEvent::Yes,
            sequencer: false,
            defer: true,
        },
    );

    loop {
        thread::sleep(Duration::from_secs(u64::MAX));
    }
}

struct Toggler {
    cfg: config::Config,
    speakers: bool,
    client: MqttClient,
}

impl Toggler {
    fn new(cfg: config::Config, client: MqttClient) -> Result<Self> {
        let speakers = default_device_name()? == cfg.speakers;
        let mut toggler = Toggler {
            cfg,
            speakers,
            client,
        };
        toggler.mqtt()?;
        Ok(toggler)
    }

    fn mqtt(&mut self) -> Result<()> {
        let name = if self.speakers {
            self.cfg.speakers.clone()
        } else {
            self.cfg.headphones.clone()
        };
        self.client.publish_retained(
            &format!("{}/audio_device/state", self.cfg.base_state_topic),
            &name,
        )
    }

    fn toggle(&mut self) -> Result<()> {
        let selected = if self.speakers {
            self.cfg.headphones.clone()
        } else {
            self.cfg.speakers.clone()
        };
        self.speakers = !self.speakers;
        self.mqtt()?;
        if self.speakers {
            thread::sleep(Duration::from_secs(2));
        }
        set_audio_device(&selected)?;
        Toast::new(Toast::POWERSHELL_APP_ID)
            .title(&format!("Audio Output: {selected}"))
            .duration(tauri_winrt_notification::Duration::Short)
            .show()?;
        Ok(())
    }
}
