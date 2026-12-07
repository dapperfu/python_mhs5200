use std::io;

/// Failures while talking to a generator or reading a settings file.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("serial port: {0}")]
    Serial(String),
    #[error("io: {0}")]
    Io(#[from] io::Error),
    #[error("device rejected `{command}` with `{response}`")]
    NotOk { command: String, response: String },
    #[error("protocol: {0}")]
    Protocol(String),
    #[error("config: {0}")]
    Config(String),
    #[error("unknown note `{0}`")]
    Note(String),
    #[error("channel {0} is not 1 or 2")]
    Channel(u8),
    #[error("memory slot {0} is outside 0-9")]
    Slot(u8),
}
