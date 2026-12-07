use std::collections::HashMap;
use std::io::Write;
use std::time::Duration;

use crate::error::Error;

/// One request/response exchange. `command` is the body without `:` or CRLF.
pub trait Transport {
    fn exchange(&mut self, command: &str) -> Result<String, Error>;
}

/// OS serial port at 57600 8N1, the MHS-5200's link settings.
pub struct SerialTransport {
    port: Box<dyn serialport::SerialPort>,
}

impl SerialTransport {
    pub fn open(path: &str) -> Result<Self, Error> {
        let port = serialport::new(path, 57_600)
            .timeout(Duration::from_millis(500))
            .data_bits(serialport::DataBits::Eight)
            .flow_control(serialport::FlowControl::None)
            .parity(serialport::Parity::None)
            .stop_bits(serialport::StopBits::One)
            .open()
            .map_err(|err| Error::Serial(err.to_string()))?;
        Ok(Self { port })
    }
}

impl Transport for SerialTransport {
    fn exchange(&mut self, command: &str) -> Result<String, Error> {
        self.port
            .clear(serialport::ClearBuffer::All)
            .map_err(|err| Error::Serial(err.to_string()))?;
        let framed = format!(":{command}\r\n");
        self.port.write_all(framed.as_bytes())?;
        self.port.flush()?;
        read_line(&mut *self.port)
    }
}

fn read_line(port: &mut dyn serialport::SerialPort) -> Result<String, Error> {
    let mut buf = Vec::new();
    let mut byte = [0u8; 1];
    loop {
        let n = port.read(&mut byte)?;
        if n == 0 {
            continue;
        }
        match byte[0] {
            b'\n' => break,
            b'\r' => {}
            other => buf.push(other),
        }
    }
    Ok(String::from_utf8_lossy(&buf).trim().to_string())
}

/// In-memory generator used by tests. Records every command and answers reads.
#[derive(Debug, Clone)]
pub struct MockTransport {
    pub sent: Vec<String>,
    values: HashMap<(u8, char), i64>,
    pub model: String,
}

impl Default for MockTransport {
    fn default() -> Self {
        let mut values = HashMap::new();
        for channel in 1..=2 {
            values.insert((channel, 'f'), 0);
            values.insert((channel, 'w'), 0);
            values.insert((channel, 'd'), 500);
            values.insert((channel, 'o'), 120);
            values.insert((channel, 'p'), 0);
            values.insert((channel, 'y'), 0);
            values.insert((channel, 'a'), 0);
            values.insert((channel, 'b'), 0);
        }
        Self {
            sent: Vec::new(),
            values,
            model: "MHS-5200".to_string(),
        }
    }
}

impl MockTransport {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Transport for MockTransport {
    fn exchange(&mut self, command: &str) -> Result<String, Error> {
        self.sent.push(command.to_string());
        if command == "r0c" {
            return Ok(format!(":r0c{}", self.model));
        }
        if is_memory_command(command) {
            return Ok("ok".to_string());
        }
        let bytes = command.as_bytes();
        if bytes.len() < 3 {
            return Err(Error::Protocol(format!("short command `{command}`")));
        }
        let kind = bytes[0] as char;
        let channel = (bytes[1] as char)
            .to_digit(10)
            .ok_or_else(|| Error::Protocol(format!("bad channel in `{command}`")))?
            as u8;
        let letter = bytes[2] as char;
        match kind {
            'r' => {
                let value = self.values.get(&(channel, letter)).copied().unwrap_or(0);
                Ok(format!(":r{channel}{letter}{value}"))
            }
            's' => {
                let value: i64 = command[3..].parse().map_err(|_| {
                    Error::Protocol(format!("value in `{command}` is not an integer"))
                })?;
                if letter == 'b' {
                    self.values.insert((1, 'b'), value);
                    self.values.insert((2, 'b'), value);
                } else {
                    self.values.insert((channel, letter), value);
                }
                Ok("ok".to_string())
            }
            _ => Err(Error::Protocol(format!("unknown command `{command}`"))),
        }
    }
}

fn is_memory_command(command: &str) -> bool {
    let Some(rest) = command.strip_prefix('s') else {
        return false;
    };
    let Some(slot) = rest.strip_suffix(['u', 'v']) else {
        return false;
    };
    !slot.is_empty() && slot.chars().all(|ch| ch.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mock_round_trip_and_ok() {
        let mut mock = MockTransport::new();
        assert_eq!(mock.exchange("s1f1000").unwrap(), "ok");
        assert_eq!(mock.exchange("r1f").unwrap(), ":r1f1000");
        assert_eq!(mock.exchange("s0u").unwrap(), "ok");
        assert_eq!(mock.exchange("r0c").unwrap(), ":r0cMHS-5200");
        assert_eq!(mock.sent, ["s1f1000", "r1f", "s0u", "r0c"]);
    }

    #[test]
    fn output_flag_is_shared() {
        let mut mock = MockTransport::new();
        mock.exchange("s1b1").unwrap();
        assert_eq!(mock.exchange("r2b").unwrap(), ":r2b1");
    }
}
