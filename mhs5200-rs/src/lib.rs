//! MHS-5200 signal generator control.

pub mod config;
pub mod device;
pub mod error;
pub mod music;
pub mod protocol;
pub mod transport;

pub use config::{Delay, Settings, ThreadDelay, apply, apply_snapshot};
pub use device::Generator;
pub use error::Error;
pub use music::{
    BABY_SHARK, NOTES, TWINKLE, get_freq, note_frequency, parse_notes, play_scale, play_song,
};
pub use protocol::Waveform;
pub use transport::{MockTransport, SerialTransport, Transport};
