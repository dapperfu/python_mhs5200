"""Waveform type enumerations for the MHS5200 signal generator."""

from enum import IntEnum
from typing import Final


class WaveformType(IntEnum):
    """Enumeration of available waveform types on the MHS5200."""

    SINE = 0
    SQUARE = 1
    TRI = 2
    UP = 3
    DOWN = 4
    ARB0 = 100
    ARB1 = 101
    ARB2 = 102
    ARB3 = 103
    ARB4 = 104
    ARB5 = 105
    ARB6 = 106
    ARB7 = 107
    ARB8 = 108
    ARB9 = 109
    ARB10 = 110
    ARB11 = 111
    ARB12 = 112
    ARB13 = 113
    ARB14 = 114
    ARB15 = 115


# Backward compatibility constants
SINE: Final[int] = WaveformType.SINE
SQUARE: Final[int] = WaveformType.SQUARE
TRI: Final[int] = WaveformType.TRI
UP: Final[int] = WaveformType.UP
DOWN: Final[int] = WaveformType.DOWN
ARB0: Final[int] = WaveformType.ARB0
ARB1: Final[int] = WaveformType.ARB1
ARB2: Final[int] = WaveformType.ARB2
ARB3: Final[int] = WaveformType.ARB3
ARB4: Final[int] = WaveformType.ARB4
ARB5: Final[int] = WaveformType.ARB5
ARB6: Final[int] = WaveformType.ARB6
ARB7: Final[int] = WaveformType.ARB7
ARB8: Final[int] = WaveformType.ARB8
ARB9: Final[int] = WaveformType.ARB9
ARB10: Final[int] = WaveformType.ARB10
ARB11: Final[int] = WaveformType.ARB11
ARB12: Final[int] = WaveformType.ARB12
ARB13: Final[int] = WaveformType.ARB13
ARB14: Final[int] = WaveformType.ARB14
ARB15: Final[int] = WaveformType.ARB15
