"""MHS5200 signal generator control library.

This package provides a Python interface to control the MHS5200 dual-channel
signal generator via serial communication.
"""

from . import enums
from .mhs5200 import MHS5200

__all__ = ["MHS5200", "enums"]

try:
    from ._version import version as __version__
except ImportError:
    __version__ = "unknown"
