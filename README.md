The previous Python package, tests, examples, and Makefile are in [archive/python](archive/python).

# mhs5200-rs

Rust control for an MHS-5200 dual-channel signal generator. The Python package remains in this tree until the archive step; day-to-day use goes through the Makefile.

## Requirements

A stable Rust toolchain (edition 2024). `rust-toolchain.toml` selects stable.

Serial link: 57600 8N1, no flow control. Default port `/dev/ttyUSB0`.

## Make targets

| Target | What it does |
| --- | --- |
| `make fmt` | `cargo fmt --all` |
| `make clippy` | clippy with warnings denied |
| `make test` | mock-serial tests; no generator required |
| `make build` | release build of the library and both binaries |
| `make apply` | push `examples/bench.toml` (override with `CONFIG=path`) |
| `make tui` | open the live panel (`ARGS='--port /dev/ttyUSB0'` optional) |
| `make clean` | `cargo clean` |

Hardware tests are behind the `hardware` feature and are not part of `make test`:

```
MHS5200_PORT=/dev/ttyUSB0 cargo test --features hardware
```

## Settings file

`output_on` is a root key. Put it before `[device]`, because keys written after a table header belong to that table.

```toml
output_on = true

[device]
port = "/dev/ttyUSB0"

[channel.1]
wave = "sine"
frequency_hz = 1000.0
amplitude_v = 1.0
offset_v = 0.0
phase_deg = 0
duty_percent = 50.0

[channel.2]
wave = "square"
frequency_hz = 440.0
amplitude_v = 0.5
offset_v = 0.0
phase_deg = 0
duty_percent = 50.0

[[sequence]]
delay_ms = 200
channel = 1
frequency_hz = 880.0
```

`mhs5200-apply` pushes both channels, then each `[[sequence]]` step after `delay_ms`. A step names `channel` and only the fields it changes. Waves: `sine`, `square`, `tri`, `up`, `down`, `arb0` through `arb15`.

`make tui -- --config examples/bench.toml` loads the snapshot and ignores the sequence.

## Live panel

Both channels show waveform, frequency, amplitude, offset, phase, and duty. Left and right write the focused field immediately. Shift and Ctrl use coarser steps.

| Key | Action |
| --- | --- |
| Up / Down | Move the highlight |
| Left / Right | Change the highlighted field |
| o | Output on or off |
| s | Save the generator's current settings into the highlighted memory slot (0-9) |
| l | Load that slot and refresh the panel |
| F1 | Twinkle Twinkle on channel 1 |
| F2 | Baby Shark on channel 1 |
| F3 | Chromatic scale on channel 1 |
| Esc | Stop the song |
| q | Quit and restore the terminal |

Channel 1 is the musical voice. Note gaps are 100 ms and tones are 200 ms, matching the original helper's timing.
