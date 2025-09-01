"""Utility functions and mappings for the MHS5200 signal generator."""

import re
import time
from typing import Any, Dict, List

# Mapping from the command name to the initialism used in the protocol.
cmd_map: Dict[str, str] = {
    "frequency": "f",
    "wave": "w",
    "duty_cycle": "d",
    "offset": "o",
    "phase": "p",
    "atten": "y",
    "amplitude": "a",
    "on": "b",
}

# Regular expression for parsing musical notes
song_re: re.Pattern[str] = re.compile("([A-G]?#?)")

# Musical note names
notes: List[str] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"]

# Predefined songs
songs: Dict[str, str] = {
    "twinkle": "CCGGAAGFFEEDDCGGFFEEDGGFFEEDCCGGAAGFFEEDDC",
    "baby_shark": "CDFFFFFFFFCDFFFFFFFFCDFFFFFFFFFFE",
}


def get_freq(n: int = -21) -> float:
    """Generate a frequency from a semitone offset.

    Parameters
    ----------
    n : int, default=-21
        Semitone offset from A4 (440 Hz). Negative values go lower,
        positive values go higher.

    Returns
    -------
    float
        Frequency in Hz.

    Notes
    -----
    Based on the equation from:
    https://www.intmath.com/trigonometric-graphs/music.php

    Examples
    --------
    >>> get_freq(0)  # A4
    440.0
    >>> get_freq(-12)  # A3 (one octave lower)
    220.0
    """
    return float(440.0 * 2.0 ** (n / 12.0))


def get_note_frequency(note: str, octave: int = 0) -> float:
    """Get the frequency of a musical note.

    Parameters
    ----------
    note : str
        Musical note name (e.g., "C", "C#", "D", etc.).
    octave : int, default=0
        Octave offset. octave=0 means A = 440 Hz.

    Returns
    -------
    float
        Frequency in Hz.

    Raises
    ------
    ValueError
        If the note is not found in the notes list.

    Examples
    --------
    >>> get_note_frequency("A", 0)  # A4
    440.0
    >>> get_note_frequency("C", 0)  # C4
    261.6255653005986
    """
    if note not in notes:
        raise ValueError(f"Unknown note: {note}")
    n = notes.index(note) - 9.0 - octave * 12.0
    return get_freq(int(n))


def play_song(inst: Any, song: str, octave: int = 0) -> None:
    """Play a musical song on the signal generator.

    Parameters
    ----------
    inst : MHS5200
        The MHS5200 signal generator instance.
    song : str
        String of musical notes to play (e.g., "CCGGAAG").
    octave : int, default=0
        Octave offset for the notes.

    Notes
    -----
    This function uses channel 1 of the signal generator and plays
    each note for 0.2 seconds with 0.1 second gaps between notes.
    """
    inst.on()
    for note in song:
        chan = inst.channels[1]
        chan.amplitude = 0
        # Between beats
        time.sleep(0.1)
        chan.frequency = get_note_frequency(note, octave)
        chan.amplitude = 1.0
        chan.offset = 0
        chan.wave = 0
        time.sleep(0.2)
    inst.off()


def play_scale(inst: Any, octave: int = 0) -> None:
    """Play a musical scale on the signal generator.

    Parameters
    ----------
    inst : MHS5200
        The MHS5200 signal generator instance.
    octave : int, default=0
        Octave offset for the scale.

    Notes
    -----
    Plays the full chromatic scale from C to B.
    """
    play_song(inst, "".join(notes), octave)
