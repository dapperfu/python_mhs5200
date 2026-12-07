"""Channel class for controlling individual channels of the MHS5200 signal generator."""

from typing import Any, Callable, Union

from .utils import cmd_map


class Channel:
    """Represents a single channel of the MHS5200 signal generator.

    Each MHS5200 device has two channels that can be controlled independently.
    This class provides properties and methods to configure and control
    individual channel parameters.

    Parameters
    ----------
    dds : MHS5200
        The parent MHS5200 signal generator instance.
    num : int
        Channel number (1 or 2).

    Attributes
    ----------
    dds : MHS5200
        Reference to the parent signal generator.
    num : int
        Channel number.
    """

    def __init__(self, dds: Any, num: int) -> None:
        """Initialize a channel instance.

        Parameters
        ----------
        dds : MHS5200
            The parent MHS5200 signal generator instance.
        num : int
            Channel number (1 or 2).
        """
        self.dds = dds
        self.num = num

    def on(self) -> None:
        """Turn channel output on.

        Notes
        -----
        Both channels are turned on and off together on the MHS5200 device.
        """
        self.dds.on()

    def off(self) -> None:
        """Turn channel output off.

        Notes
        -----
        Both channels are turned on and off together on the MHS5200 device.
        """
        self.dds.off()

    @property
    def frequency(self) -> float:
        """Get the channel frequency.

        Returns
        -------
        float
            Frequency in Hz.
        """
        raw_value = getattr(self, "_frequency", 0)
        return float(raw_value) / 100

    @frequency.setter
    def frequency(self, value: Union[float, int, str]) -> None:
        """Set the channel frequency.

        Parameters
        ----------
        value : float, int, or str
            Frequency value. Can be a number in Hz or a string with
            SI units (Hz, kHz, MHz).

        Raises
        ------
        ValueError
            If the frequency string does not end with a known unit.
        """
        # Accept strings with known SI units
        if isinstance(value, str):
            if value.endswith("MHz"):
                multiplier = 1000000
            elif value.endswith("kHz"):
                multiplier = 1000
            elif value.endswith("Hz"):
                multiplier = 1
            else:
                raise ValueError("Frequency does not end with known unit")
            # Strip off the suffix
            value = value.strip("MkHz ")
            # Convert the value to an int
            value = int(value) * multiplier

        raw_value = int(value * 100)
        self._frequency = raw_value

    @property
    def wave(self) -> int:
        """Get the waveform type.

        Returns
        -------
        int
            Waveform type code.
        """
        raw_value = getattr(self, "_wave", 0)
        return raw_value

    @wave.setter
    def wave(self, value: int) -> None:
        """Set the waveform type.

        Parameters
        ----------
        value : int
            Waveform type code (0=sine, 1=square, 2=triangle, etc.).
        """
        raw_value = value
        self._wave = raw_value

    @property
    def duty_cycle(self) -> float:
        """Get the duty cycle percentage.

        Returns
        -------
        float
            Duty cycle as a percentage (0-100).
        """
        raw_value = getattr(self, "_duty_cycle", 0)
        return float(raw_value) / 10

    @duty_cycle.setter
    def duty_cycle(self, value: Union[float, int]) -> None:
        """Set the duty cycle percentage.

        Parameters
        ----------
        value : float or int
            Duty cycle as a percentage (0-100).
        """
        raw_value = int(value * 10)
        self._duty_cycle = raw_value

    @property
    def offset(self) -> int:
        """Get the DC offset.

        Returns
        -------
        int
            DC offset value.
        """
        raw_value = getattr(self, "_offset", 120)
        return raw_value - 120

    @offset.setter
    def offset(self, value: Union[float, int]) -> None:
        """Set the DC offset.

        Parameters
        ----------
        value : float or int
            DC offset value.
        """
        raw_value = int(value + 120)
        self._offset = raw_value

    @property
    def phase(self) -> int:
        """Get the phase offset.

        Returns
        -------
        int
            Phase offset in degrees.
        """
        raw_value = getattr(self, "_phase", 0)
        return raw_value

    @phase.setter
    def phase(self, value: Union[float, int]) -> None:
        """Set the phase offset.

        Parameters
        ----------
        value : float or int
            Phase offset in degrees.
        """
        raw_value = int(value)
        self._phase = raw_value

    @property
    def atten(self) -> int:
        """Get the attenuation value.

        Returns
        -------
        int
            Attenuation value.
        """
        raw_value = getattr(self, "_atten", 0)
        return raw_value

    @property
    def amplitude(self) -> float:
        """Get the amplitude.

        Returns
        -------
        float
            Amplitude in volts.
        """
        raw_value = getattr(self, "_amplitude", 0)
        return float(raw_value) / 100

    @amplitude.setter
    def amplitude(self, value: Union[float, int]) -> None:
        """Set the amplitude.

        Parameters
        ----------
        value : float or int
            Amplitude in volts.
        """
        raw_value = int(value * 100)
        self.dds._set(self, "amplitude", raw_value)

    def __str__(self) -> str:
        """Return string representation of the channel.

        Returns
        -------
        str
            Channel number as string.
        """
        return f"{self.num}"

    def __repr__(self) -> str:
        """Return detailed string representation of the channel.

        Returns
        -------
        str
            Detailed channel information including number, amplitude, and frequency.
        """
        return f"Channel<{self.num}, {self.amplitude}V@{self.frequency}Hz>"


# Function generator for get functions.


def getter_gen(parameter: str) -> Callable[[Channel], int]:
    """Generate a getter function for a channel parameter.

    Parameters
    ----------
    parameter : str
        The parameter name to create a getter for.

    Returns
    -------
    function
        A getter function that reads the parameter value from the device.
    """

    def getter_fcn(self: Channel) -> int:
        cmd = cmd_map[parameter]
        raw_value = self.dds._read(self, parameter)
        value = raw_value.split(cmd)[1]
        return int(value)

    return getter_fcn


# Function generator for set functions.


def setter_gen(parameter: str) -> Callable[[Channel, Union[int, float]], None]:
    """Generate a setter function for a channel parameter.

    Parameters
    ----------
    parameter : str
        The parameter name to create a setter for.

    Returns
    -------
    function
        A setter function that sets the parameter value on the device.
    """

    def setter_fcn(self: Channel, value: Union[int, float]) -> None:
        self.dds._set(self, parameter, value)

    return setter_fcn


# Add each of the set & get methods to the Channel class.
for attribute, _ in cmd_map.items():
    setattr(
        Channel,
        f"_{attribute}",
        property(getter_gen(attribute), setter_gen(attribute)),
    )
