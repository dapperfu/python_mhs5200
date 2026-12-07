use std::fs;
use std::path::Path;
use std::thread;
use std::time::Duration;

use serde::Deserialize;

use crate::device::{Generator, ensure_channel};
use crate::error::Error;
use crate::protocol::Waveform;
use crate::transport::Transport;

/// Pause between sequence steps. Tests supply a recorder instead of sleeping.
pub trait Delay {
    fn delay(&mut self, duration: Duration);
}

/// Wall-clock sleep for the apply binary.
pub struct ThreadDelay;

impl Delay for ThreadDelay {
    fn delay(&mut self, duration: Duration) {
        thread::sleep(duration);
    }
}

impl<F> Delay for F
where
    F: FnMut(Duration),
{
    fn delay(&mut self, duration: Duration) {
        self(duration);
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Settings {
    pub device: DeviceConfig,
    pub output_on: bool,
    pub channel: ChannelPair,
    #[serde(default)]
    pub sequence: Vec<SequenceStep>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeviceConfig {
    pub port: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ChannelPair {
    #[serde(rename = "1")]
    pub one: ChannelSettings,
    #[serde(rename = "2")]
    pub two: ChannelSettings,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ChannelSettings {
    pub wave: Waveform,
    pub frequency_hz: f64,
    pub amplitude_v: f64,
    pub offset_v: f64,
    pub phase_deg: i64,
    pub duty_percent: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SequenceStep {
    pub delay_ms: u64,
    pub channel: u8,
    #[serde(default)]
    pub wave: Option<Waveform>,
    #[serde(default)]
    pub frequency_hz: Option<f64>,
    #[serde(default)]
    pub amplitude_v: Option<f64>,
    #[serde(default)]
    pub offset_v: Option<f64>,
    #[serde(default)]
    pub phase_deg: Option<i64>,
    #[serde(default)]
    pub duty_percent: Option<f64>,
    #[serde(default)]
    pub output_on: Option<bool>,
}

impl Settings {
    pub fn parse(text: &str) -> Result<Self, Error> {
        toml::from_str(text).map_err(|err| Error::Config(err.to_string()))
    }

    pub fn from_path(path: &Path) -> Result<Self, Error> {
        let text = fs::read_to_string(path)?;
        Self::parse(&text)
    }
}

/// Push the snapshot, then each sequence step after its delay.
pub fn apply<T, D>(
    generator: &mut Generator<T>,
    settings: &Settings,
    delay: &mut D,
) -> Result<(), Error>
where
    T: Transport,
    D: Delay,
{
    apply_snapshot(generator, settings)?;
    for step in &settings.sequence {
        delay.delay(Duration::from_millis(step.delay_ms));
        apply_step(generator, step)?;
    }
    Ok(())
}

/// Push output and both channel blocks. Sequence steps are left for [`apply`].
pub fn apply_snapshot<T: Transport>(
    generator: &mut Generator<T>,
    settings: &Settings,
) -> Result<(), Error> {
    if settings.output_on {
        generator.on()?;
    } else {
        generator.off()?;
    }
    write_channel(generator, 1, &settings.channel.one)?;
    write_channel(generator, 2, &settings.channel.two)?;
    Ok(())
}

fn write_channel<T: Transport>(
    generator: &mut Generator<T>,
    channel: u8,
    settings: &ChannelSettings,
) -> Result<(), Error> {
    generator.set_wave(channel, settings.wave)?;
    generator.set_frequency(channel, settings.frequency_hz)?;
    generator.set_amplitude(channel, settings.amplitude_v)?;
    generator.set_offset(channel, settings.offset_v)?;
    generator.set_phase(channel, settings.phase_deg)?;
    generator.set_duty(channel, settings.duty_percent)?;
    Ok(())
}

fn apply_step<T: Transport>(
    generator: &mut Generator<T>,
    step: &SequenceStep,
) -> Result<(), Error> {
    ensure_channel(step.channel)?;
    if let Some(on) = step.output_on {
        if on {
            generator.on()?;
        } else {
            generator.off()?;
        }
    }
    if let Some(wave) = step.wave {
        generator.set_wave(step.channel, wave)?;
    }
    if let Some(hz) = step.frequency_hz {
        generator.set_frequency(step.channel, hz)?;
    }
    if let Some(volts) = step.amplitude_v {
        generator.set_amplitude(step.channel, volts)?;
    }
    if let Some(volts) = step.offset_v {
        generator.set_offset(step.channel, volts)?;
    }
    if let Some(degrees) = step.phase_deg {
        generator.set_phase(step.channel, degrees)?;
    }
    if let Some(percent) = step.duty_percent {
        generator.set_duty(step.channel, percent)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transport::MockTransport;

    const SAMPLE: &str = r#"
output_on = true

[device]
port = "/dev/ttyUSB0"

[channel.1]
wave = "sine"
frequency_hz = 1000.0
amplitude_v = 1.0
offset_v = 0.0
phase_deg = 0
duty_percent = 50.0

[channel.2]
wave = "square"
frequency_hz = 440.0
amplitude_v = 0.5
offset_v = 0.0
phase_deg = 0
duty_percent = 50.0

[[sequence]]
delay_ms = 200
channel = 1
frequency_hz = 880.0
"#;

    #[test]
    fn apply_order_records_delay_without_sleeping() {
        let settings = Settings::parse(SAMPLE).unwrap();
        let mut generator = Generator::new(MockTransport::new());
        let mut delays = Vec::new();
        apply(&mut generator, &settings, &mut |duration| {
            delays.push(duration)
        })
        .unwrap();
        assert_eq!(delays, vec![Duration::from_millis(200)]);
        let sent = &generator.transport().sent;
        assert_eq!(sent.first().map(String::as_str), Some("s1b1"));
        assert!(sent.contains(&"s1f100000".to_string()));
        assert!(sent.contains(&"s1w0".to_string()));
        assert!(sent.contains(&"s2w1".to_string()));
        assert!(sent.contains(&"s2f44000".to_string()));
        assert_eq!(sent.last().map(String::as_str), Some("s1f88000"));
        let snapshot_end = sent.iter().position(|cmd| cmd == "s1f88000").unwrap();
        assert!(sent[..snapshot_end].contains(&"s2d500".to_string()));
    }
}
