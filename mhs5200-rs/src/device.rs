use crate::error::Error;
use crate::protocol::Waveform;
use crate::protocol::{
    MODEL_COMMAND, Property, amplitude_to_raw, duty_to_raw, frequency_to_raw, load_command,
    offset_to_raw, parse_value, raw_to_amplitude, raw_to_duty, raw_to_frequency, raw_to_offset,
    read_command, save_command, set_command,
};
use crate::transport::Transport;

/// One MHS-5200 behind any [`Transport`].
pub struct Generator<T: Transport> {
    transport: T,
}

impl<T: Transport> Generator<T> {
    pub fn new(transport: T) -> Self {
        Self { transport }
    }

    pub fn transport(&mut self) -> &mut T {
        &mut self.transport
    }

    fn set_raw(&mut self, channel: u8, property: Property, value: i64) -> Result<(), Error> {
        let command = set_command(channel, property, value);
        let response = self.transport.exchange(&command)?;
        if response != "ok" {
            return Err(Error::NotOk { command, response });
        }
        Ok(())
    }

    fn read_raw(&mut self, channel: u8, property: Property) -> Result<i64, Error> {
        let command = read_command(channel, property);
        let response = self.transport.exchange(&command)?;
        parse_value(&response, property.letter())
    }

    pub fn on(&mut self) -> Result<(), Error> {
        self.set_raw(1, Property::On, 1)
    }

    pub fn off(&mut self) -> Result<(), Error> {
        self.set_raw(1, Property::On, 0)
    }

    pub fn output_enabled(&mut self) -> Result<bool, Error> {
        Ok(self.read_raw(1, Property::On)? != 0)
    }

    pub fn set_frequency(&mut self, channel: u8, hz: f64) -> Result<(), Error> {
        ensure_channel(channel)?;
        if hz < 0.0 {
            return Err(Error::Protocol("frequency must be >= 0".into()));
        }
        self.set_raw(channel, Property::Frequency, frequency_to_raw(hz))
    }

    pub fn frequency(&mut self, channel: u8) -> Result<f64, Error> {
        ensure_channel(channel)?;
        Ok(raw_to_frequency(
            self.read_raw(channel, Property::Frequency)?,
        ))
    }

    pub fn set_amplitude(&mut self, channel: u8, volts: f64) -> Result<(), Error> {
        ensure_channel(channel)?;
        if volts < 0.0 {
            return Err(Error::Protocol("amplitude must be >= 0".into()));
        }
        self.set_raw(channel, Property::Amplitude, amplitude_to_raw(volts))
    }

    pub fn amplitude(&mut self, channel: u8) -> Result<f64, Error> {
        ensure_channel(channel)?;
        Ok(raw_to_amplitude(
            self.read_raw(channel, Property::Amplitude)?,
        ))
    }

    pub fn set_offset(&mut self, channel: u8, volts: f64) -> Result<(), Error> {
        ensure_channel(channel)?;
        self.set_raw(channel, Property::Offset, offset_to_raw(volts))
    }

    pub fn offset(&mut self, channel: u8) -> Result<f64, Error> {
        ensure_channel(channel)?;
        Ok(raw_to_offset(self.read_raw(channel, Property::Offset)?))
    }

    pub fn set_phase(&mut self, channel: u8, degrees: i64) -> Result<(), Error> {
        ensure_channel(channel)?;
        self.set_raw(channel, Property::Phase, degrees)
    }

    pub fn phase(&mut self, channel: u8) -> Result<i64, Error> {
        ensure_channel(channel)?;
        self.read_raw(channel, Property::Phase)
    }

    pub fn set_duty(&mut self, channel: u8, percent: f64) -> Result<(), Error> {
        ensure_channel(channel)?;
        if !(0.0..=100.0).contains(&percent) {
            return Err(Error::Protocol("duty cycle must be 0-100".into()));
        }
        self.set_raw(channel, Property::DutyCycle, duty_to_raw(percent))
    }

    pub fn duty(&mut self, channel: u8) -> Result<f64, Error> {
        ensure_channel(channel)?;
        Ok(raw_to_duty(self.read_raw(channel, Property::DutyCycle)?))
    }

    pub fn set_wave(&mut self, channel: u8, wave: Waveform) -> Result<(), Error> {
        ensure_channel(channel)?;
        self.set_raw(channel, Property::Wave, wave.raw())
    }

    pub fn wave(&mut self, channel: u8) -> Result<Waveform, Error> {
        ensure_channel(channel)?;
        Waveform::from_raw(self.read_raw(channel, Property::Wave)?)
    }

    pub fn attenuation(&mut self, channel: u8) -> Result<i64, Error> {
        ensure_channel(channel)?;
        self.read_raw(channel, Property::Atten)
    }

    pub fn save(&mut self, slot: u8) -> Result<(), Error> {
        ensure_slot(slot)?;
        let command = save_command(slot);
        let response = self.transport.exchange(&command)?;
        if response != "ok" {
            return Err(Error::NotOk { command, response });
        }
        Ok(())
    }

    pub fn load(&mut self, slot: u8) -> Result<(), Error> {
        ensure_slot(slot)?;
        let command = load_command(slot);
        let response = self.transport.exchange(&command)?;
        if response != "ok" {
            return Err(Error::NotOk { command, response });
        }
        Ok(())
    }

    pub fn model(&mut self) -> Result<String, Error> {
        let response = self.transport.exchange(MODEL_COMMAND)?;
        if response.len() >= 4 {
            Ok(response[4..].to_string())
        } else {
            Ok(String::new())
        }
    }
}

pub fn ensure_channel(channel: u8) -> Result<(), Error> {
    if channel == 1 || channel == 2 {
        Ok(())
    } else {
        Err(Error::Channel(channel))
    }
}

pub fn ensure_slot(slot: u8) -> Result<(), Error> {
    if slot <= 9 {
        Ok(())
    } else {
        Err(Error::Slot(slot))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transport::MockTransport;

    #[test]
    fn setters_require_ok_and_reads_scale() {
        let mut generator = Generator::new(MockTransport::new());
        generator.set_frequency(1, 1000.0).unwrap();
        generator.set_amplitude(1, 1.5).unwrap();
        generator.set_offset(2, 2.0).unwrap();
        generator.set_duty(2, 25.0).unwrap();
        generator.set_phase(2, 90).unwrap();
        generator.set_wave(1, Waveform::Square).unwrap();
        generator.on().unwrap();
        assert_eq!(generator.frequency(1).unwrap(), 1000.0);
        assert_eq!(generator.amplitude(1).unwrap(), 1.5);
        assert_eq!(generator.offset(2).unwrap(), 2.0);
        assert_eq!(generator.duty(2).unwrap(), 25.0);
        assert_eq!(generator.phase(2).unwrap(), 90);
        assert_eq!(generator.wave(1).unwrap(), Waveform::Square);
        assert!(generator.output_enabled().unwrap());
        assert_eq!(generator.model().unwrap(), "MHS-5200");
        generator.save(0).unwrap();
        generator.load(1).unwrap();
        let sent = &generator.transport().sent;
        assert!(sent.contains(&"s1f100000".to_string()));
        assert!(sent.contains(&"s1a150".to_string()));
        assert!(sent.contains(&"s2o122".to_string()));
        assert!(sent.contains(&"s1b1".to_string()));
        assert!(sent.contains(&"s0u".to_string()));
        assert!(sent.contains(&"s1v".to_string()));
    }

    #[test]
    fn rejected_reply_is_an_error() {
        struct Nope;
        impl Transport for Nope {
            fn exchange(&mut self, _command: &str) -> Result<String, Error> {
                Ok("err".into())
            }
        }
        let mut generator = Generator::new(Nope);
        assert!(generator.on().is_err());
    }

    #[cfg(feature = "hardware")]
    #[test]
    fn hardware_reads_model() {
        let port = std::env::var("MHS5200_PORT").unwrap_or_else(|_| "/dev/ttyUSB0".to_string());
        let mut generator = Generator::new(crate::transport::SerialTransport::open(&port).unwrap());
        let _model = generator.model().unwrap();
    }
}
