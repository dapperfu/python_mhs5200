use serde::{Deserialize, Serialize};

use crate::error::Error;

/// Parameter letters from the MHS-5200 serial protocol.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Property {
    Frequency,
    Wave,
    DutyCycle,
    Offset,
    Phase,
    Atten,
    Amplitude,
    On,
}

impl Property {
    pub fn letter(self) -> char {
        match self {
            Self::Frequency => 'f',
            Self::Wave => 'w',
            Self::DutyCycle => 'd',
            Self::Offset => 'o',
            Self::Phase => 'p',
            Self::Atten => 'y',
            Self::Amplitude => 'a',
            Self::On => 'b',
        }
    }
}

/// Built-in and arbitrary waveform codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Waveform {
    Sine,
    Square,
    #[serde(rename = "tri")]
    Triangle,
    Up,
    Down,
    Arb0,
    Arb1,
    Arb2,
    Arb3,
    Arb4,
    Arb5,
    Arb6,
    Arb7,
    Arb8,
    Arb9,
    Arb10,
    Arb11,
    Arb12,
    Arb13,
    Arb14,
    Arb15,
}

const WAVES: [Waveform; 21] = [
    Waveform::Sine,
    Waveform::Square,
    Waveform::Triangle,
    Waveform::Up,
    Waveform::Down,
    Waveform::Arb0,
    Waveform::Arb1,
    Waveform::Arb2,
    Waveform::Arb3,
    Waveform::Arb4,
    Waveform::Arb5,
    Waveform::Arb6,
    Waveform::Arb7,
    Waveform::Arb8,
    Waveform::Arb9,
    Waveform::Arb10,
    Waveform::Arb11,
    Waveform::Arb12,
    Waveform::Arb13,
    Waveform::Arb14,
    Waveform::Arb15,
];

impl Waveform {
    pub fn raw(self) -> i64 {
        match self {
            Self::Sine => 0,
            Self::Square => 1,
            Self::Triangle => 2,
            Self::Up => 3,
            Self::Down => 4,
            Self::Arb0 => 100,
            Self::Arb1 => 101,
            Self::Arb2 => 102,
            Self::Arb3 => 103,
            Self::Arb4 => 104,
            Self::Arb5 => 105,
            Self::Arb6 => 106,
            Self::Arb7 => 107,
            Self::Arb8 => 108,
            Self::Arb9 => 109,
            Self::Arb10 => 110,
            Self::Arb11 => 111,
            Self::Arb12 => 112,
            Self::Arb13 => 113,
            Self::Arb14 => 114,
            Self::Arb15 => 115,
        }
    }

    pub fn from_raw(raw: i64) -> Result<Self, Error> {
        WAVES
            .into_iter()
            .find(|wave| wave.raw() == raw)
            .ok_or_else(|| Error::Protocol(format!("unknown waveform {raw}")))
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Sine => "sine",
            Self::Square => "square",
            Self::Triangle => "tri",
            Self::Up => "up",
            Self::Down => "down",
            Self::Arb0 => "arb0",
            Self::Arb1 => "arb1",
            Self::Arb2 => "arb2",
            Self::Arb3 => "arb3",
            Self::Arb4 => "arb4",
            Self::Arb5 => "arb5",
            Self::Arb6 => "arb6",
            Self::Arb7 => "arb7",
            Self::Arb8 => "arb8",
            Self::Arb9 => "arb9",
            Self::Arb10 => "arb10",
            Self::Arb11 => "arb11",
            Self::Arb12 => "arb12",
            Self::Arb13 => "arb13",
            Self::Arb14 => "arb14",
            Self::Arb15 => "arb15",
        }
    }

    pub fn cycle(self, forward: bool) -> Self {
        let index = WAVES.iter().position(|wave| *wave == self).unwrap_or(0);
        let next = if forward {
            (index + 1) % WAVES.len()
        } else {
            (index + WAVES.len() - 1) % WAVES.len()
        };
        WAVES[next]
    }
}

pub fn set_command(channel: u8, property: Property, value: i64) -> String {
    format!("s{channel}{}{value}", property.letter())
}

pub fn read_command(channel: u8, property: Property) -> String {
    format!("r{channel}{}", property.letter())
}

pub fn save_command(slot: u8) -> String {
    format!("s{slot}u")
}

pub fn load_command(slot: u8) -> String {
    format!("s{slot}v")
}

pub const MODEL_COMMAND: &str = "r0c";

pub fn frequency_to_raw(hz: f64) -> i64 {
    (hz * 100.0).round() as i64
}

pub fn raw_to_frequency(raw: i64) -> f64 {
    raw as f64 / 100.0
}

pub fn amplitude_to_raw(volts: f64) -> i64 {
    (volts * 100.0).round() as i64
}

pub fn raw_to_amplitude(raw: i64) -> f64 {
    raw as f64 / 100.0
}

pub fn duty_to_raw(percent: f64) -> i64 {
    (percent * 10.0).round() as i64
}

pub fn raw_to_duty(raw: i64) -> f64 {
    raw as f64 / 10.0
}

pub fn offset_to_raw(volts: f64) -> i64 {
    (volts + 120.0).round() as i64
}

pub fn raw_to_offset(raw: i64) -> f64 {
    raw as f64 - 120.0
}

pub fn parse_value(response: &str, letter: char) -> Result<i64, Error> {
    let Some(index) = response.find(letter) else {
        return Err(Error::Protocol(format!(
            "response `{response}` has no `{letter}`"
        )));
    };
    response[index + letter.len_utf8()..]
        .trim()
        .parse()
        .map_err(|_| Error::Protocol(format!("response `{response}` is not a number")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frequency_scaling_matches_centihertz() {
        assert_eq!(frequency_to_raw(1.0), 100);
        assert_eq!(raw_to_frequency(100), 1.0);
        assert_eq!(set_command(1, Property::Frequency, 100), "s1f100");
        assert_eq!(read_command(2, Property::Amplitude), "r2a");
    }

    #[test]
    fn amplitude_duty_and_offset_scaling() {
        assert_eq!(amplitude_to_raw(1.0), 100);
        assert_eq!(duty_to_raw(50.0), 500);
        assert_eq!(offset_to_raw(0.0), 120);
        assert_eq!(raw_to_offset(120), 0.0);
        assert_eq!(offset_to_raw(-1.0), 119);
    }

    #[test]
    fn waveform_codes_match_the_python_enum() {
        assert_eq!(Waveform::Sine.raw(), 0);
        assert_eq!(Waveform::Square.raw(), 1);
        assert_eq!(Waveform::Triangle.raw(), 2);
        assert_eq!(Waveform::Arb0.raw(), 100);
        assert_eq!(Waveform::Arb15.raw(), 115);
        assert_eq!(Waveform::from_raw(4).unwrap(), Waveform::Down);
    }

    #[test]
    fn memory_and_model_commands() {
        assert_eq!(save_command(0), "s0u");
        assert_eq!(load_command(1), "s1v");
        assert_eq!(MODEL_COMMAND, "r0c");
    }
}
