"""Main MHS5200 signal generator control class."""

import time
from typing import Any, Dict, List, Optional, Union

import serial
from cached_property import cached_property

from .channel import Channel
from .utils import cmd_map


class MHS5200:
    """Control class for the MHS5200 dual-channel signal generator.

    This class provides a high-level interface to control the MHS5200
    signal generator via serial communication. It manages two channels
    and provides methods for device control, parameter setting, and
    memory management.

    Parameters
    ----------
    port : str, default="/dev/ttyUSB0"
        Serial port path for communication with the device.

    Attributes
    ----------
    port : str
        Serial port path.
    channels : List[Channel]
        List of channel objects (length 2).
    chan1 : Channel
        Direct reference to channel 1.
    chan2 : Channel
        Direct reference to channel 2.

    Examples
    --------
    >>> import mhs5200
    >>> gen = mhs5200.MHS5200("/dev/ttyUSB0")
    >>> gen.chan1.frequency = 1000  # Set 1 kHz
    >>> gen.chan1.amplitude = 1.0   # Set 1V amplitude
    >>> gen.on()                    # Turn on output
    """

    def __init__(self, port: str = "/dev/ttyUSB0") -> None:
        """Initialize the MHS5200 signal generator.

        Parameters
        ----------
        port : str, default="/dev/ttyUSB0"
            Serial port path for communication with the device.
        """
        self.port = port
        # Create a list for the channels
        self.channels: List[Channel] = []
        # Number of channels on the device
        num_channels = 2
        # For each of the possible channels
        for channel_number in range(num_channels):
            # Instantiate channel
            channel_obj = Channel(self, channel_number + 1)
            # Append to the channel list
            self.channels.append(channel_obj)
            # Allow referencing channel by a parameter
            setattr(self, f"chan{channel_number + 1}", channel_obj)

        # Send an empty string to flush buffers and set device to a known state
        self.send("")

    @cached_property
    def serial(self) -> serial.Serial:
        """Get the serial connection to the device.

        Returns
        -------
        serial.Serial
            Configured serial connection object.

        Notes
        -----
        This property is cached and will reuse the same connection
        for subsequent calls.
        """
        # Serial configuration
        cfg: Dict[str, Any] = {
            # Serial Basics
            "port": self.port,
            "baudrate": 57600,
            # Flow Control
            "xonxoff": False,
            "rtscts": False,
            "dsrdtr": False,
            # Timeouts
            "timeout": 0.5,
            "write_timeout": 0.5,
        }

        self.cfg = cfg
        # Open the serial port
        serial_conn = serial.Serial(**cfg)
        return serial_conn

    def on(self) -> None:
        """Turn device output on.

        Notes
        -----
        This turns on both channels simultaneously.
        """
        self._set(1, "on", 1)

    def off(self) -> None:
        """Turn device output off.

        Notes
        -----
        This turns off both channels simultaneously.
        """
        self._set(1, "on", 0)

    @property
    def model(self) -> str:
        """Get the device model information.

        Returns
        -------
        str
            Device model string, or empty string if unable to read.
        """
        try:
            raw_model = self.send("r0c")
            if raw_model is not None:
                return raw_model[4:]
            return ""
        except Exception:
            return ""

    def send(self, msg: str = "", return_line: bool = True) -> Optional[str]:
        """Send message over the serial port to the MHS5200 device.

        Parameters
        ----------
        msg : str, default=""
            Message to send to the device.
        return_line : bool, default=True
            Whether to read and return a response line.

        Returns
        -------
        str or None
            Response from the device if return_line is True, None otherwise.

        Notes
        -----
        Automatically adds the ':' prefix and CRLF to the message.
        """
        # Flush input and output buffers
        self.serial.flushInput()
        self.serial.flushOutput()
        # Create the message string
        cmd_str = f":{msg}\r\n"
        # Send the message out the serial bus
        self.serial.write(cmd_str.encode())
        # If a return line is expected
        if return_line:
            # Read the line
            data = self.serial.readline()
            # Decode and strip the CRLF
            data_clean: str = data.decode().strip()
            # Return the data string
            return data_clean
        return None

    def _read(self, channel: Union[int, Channel], prop: str) -> str:
        """Read a channel's parameter value.

        Parameters
        ----------
        channel : int or Channel
            Channel number or channel object.
        prop : str
            Parameter name to read.

        Returns
        -------
        str
            Raw response from the device.
        """
        if isinstance(channel, Channel):
            channel_num = channel.num
        else:
            channel_num = channel
        cmd_str = f"r{channel_num}{cmd_map[prop]}"
        result = self.send(cmd_str, return_line=True)
        if result is not None:
            return result
        return ""

    def _set(
        self, channel: Union[int, Channel], prop: str, value: Union[int, float]
    ) -> None:
        """Set a channel's parameter value.

        Parameters
        ----------
        channel : int or Channel
            Channel number or channel object.
        prop : str
            Parameter name to set.
        value : int or float
            Value to set.

        Raises
        ------
        AssertionError
            If the device does not respond with "ok".
        """
        if isinstance(channel, Channel):
            channel_num = channel.num
        else:
            channel_num = channel
        cmd_str = f"s{channel_num}{cmd_map[prop]}{value}"
        response = self.send(cmd_str, return_line=True)
        assert response == "ok"

    def save(self, slot: int = 0) -> None:
        """Save settings to a memory slot.

        Parameters
        ----------
        slot : int, default=0
            Memory slot number (0-9).

        Raises
        ------
        AssertionError
            If the device does not respond with "ok".

        Notes
        -----
        Memory slot 0 is the default when device is powered on.
        """
        response = self.send(f"s{slot}u")
        assert response == "ok"

    def load(self, slot: int = 0) -> None:
        """Load settings from a memory slot.

        Parameters
        ----------
        slot : int, default=0
            Memory slot number (0-9).

        Raises
        ------
        AssertionError
            If the device does not respond with "ok".
        """
        response = self.send(f"s{slot}v")
        assert response == "ok"

    def __enter__(self) -> "MHS5200":
        """Enter from context management.

        Returns
        -------
        MHS5200
            Self for use in context manager.
        """
        return self

    def __exit__(self, exc_type: Any, exc_val: Any, exc_tb: Any) -> None:
        """Exit from context management.

        Parameters
        ----------
        exc_type : Any
            Exception type if an exception occurred.
        exc_val : Any
            Exception value if an exception occurred.
        exc_tb : Any
            Exception traceback if an exception occurred.

        Notes
        -----
        Attempts to close the serial connection gracefully with a timeout.
        """
        t1 = time.time()
        while self.serial.isOpen():
            if time.time() > t1 + 5:
                break
            self.serial.close()
            time.sleep(0.2)
