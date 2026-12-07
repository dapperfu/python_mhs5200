use std::time::Duration;

use crate::config::Delay;
use crate::device::Generator;
use crate::error::Error;
use crate::protocol::Waveform;
use crate::transport::Transport;

pub const NOTES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

pub const TWINKLE: &str = "CCGGAAGFFEEDDCGGFFEEDGGFFEEDCCGGAAGFFEEDDC";
pub const BABY_SHARK: &str = "CDFFFFFFFFCDFFFFFFFFCDFFFFFFFFFFE";

/// Frequency of a semitone offset from A4 (440 Hz).
pub fn get_freq(semitone: i32) -> f64 {
    440.0 * 2f64.powf(semitone as f64 / 12.0)
}

pub fn note_frequency(note: &str, octave: i32) -> Result<f64, Error> {
    let index = NOTES
        .iter()
        .position(|name| *name == note)
        .ok_or_else(|| Error::Note(note.to_string()))?;
    let semitone = index as i32 - 9 - octave * 12;
    Ok(get_freq(semitone))
}

/// Split a song string into note names. A `#` belongs to the previous letter.
pub fn parse_notes(song: &str) -> Result<Vec<String>, Error> {
    let chars: Vec<char> = song.chars().collect();
    let mut notes = Vec::new();
    let mut index = 0;
    while index < chars.len() {
        let mut name = chars[index].to_string();
        if chars.get(index + 1) == Some(&'#') {
            name.push('#');
            index += 1;
        }
        if !NOTES.contains(&name.as_str()) {
            return Err(Error::Note(name));
        }
        notes.push(name);
        index += 1;
    }
    Ok(notes)
}

/// Play `song` on channel 1. Each note is silent for 100 ms, then sounds for 200 ms.
pub fn play_song<T, D>(
    generator: &mut Generator<T>,
    song: &str,
    octave: i32,
    delay: &mut D,
) -> Result<(), Error>
where
    T: Transport,
    D: Delay,
{
    let notes = parse_notes(song)?;
    generator.on()?;
    for note in notes {
        generator.set_amplitude(1, 0.0)?;
        delay.delay(Duration::from_millis(100));
        generator.set_frequency(1, note_frequency(&note, octave)?)?;
        generator.set_amplitude(1, 1.0)?;
        generator.set_offset(1, 0.0)?;
        generator.set_wave(1, Waveform::Sine)?;
        delay.delay(Duration::from_millis(200));
    }
    generator.off()?;
    Ok(())
}

pub fn play_scale<T, D>(
    generator: &mut Generator<T>,
    octave: i32,
    delay: &mut D,
) -> Result<(), Error>
where
    T: Transport,
    D: Delay,
{
    play_song(generator, &NOTES.concat(), octave, delay)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transport::MockTransport;

    #[test]
    fn a4_is_440_and_one_octave_down_is_220() {
        assert_eq!(get_freq(0), 440.0);
        assert_eq!(note_frequency("A", 0).unwrap(), 440.0);
        assert_eq!(get_freq(-12), 220.0);
        let c4 = note_frequency("C", 0).unwrap();
        assert!((c4 - 261.625_565_300_598_6).abs() < 1e-9);
    }

    #[test]
    fn sharps_stay_attached_to_their_note() {
        assert_eq!(
            parse_notes("CC#D").unwrap(),
            vec!["C".to_string(), "C#".to_string(), "D".to_string()]
        );
    }

    #[test]
    fn song_uses_channel_1_and_recorded_delays() {
        let mut generator = Generator::new(MockTransport::new());
        let mut delays = Vec::new();
        play_song(&mut generator, "CE", 0, &mut |duration| {
            delays.push(duration)
        })
        .unwrap();
        assert_eq!(
            delays,
            vec![
                Duration::from_millis(100),
                Duration::from_millis(200),
                Duration::from_millis(100),
                Duration::from_millis(200),
            ]
        );
        let sent = &generator.transport().sent;
        assert_eq!(sent.first().map(String::as_str), Some("s1b1"));
        assert_eq!(sent.last().map(String::as_str), Some("s1b0"));
        assert!(sent.iter().any(|cmd| cmd.starts_with("s1f")));
        assert!(sent.iter().all(|cmd| !cmd.starts_with("s2")));
    }
}
