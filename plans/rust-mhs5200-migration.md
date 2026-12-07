# Rust MHS-5200 migration

Python stays in place until the Rust library matches today's protocol behavior. After that, Python sources move under `archive/python/` and the README becomes the Rust manual. No `.sdoc` files exist, so commit messages omit the `Requirements:` section. During execution, each new or edited file is its own commit (workspace git rules), with the usual tightly-coupled exceptions, upstream sync when an `upstream` remote exists, and push when a remote exists.

## Layout

- `rust-toolchain.toml`: stable channel, edition 2024 in the package manifest.
- Workspace `Cargo.toml` with one package, `mhs5200-rs` (library name `mhs5200`), BSD-3-Clause, same copyright holder as `pyproject.toml`.
- Package under `mhs5200-rs/`:
  - `src/lib.rs` re-exports device, config, music.
  - `src/protocol.rs`: command letters from `mhs5200/utils.py` (`f w d o p y a b`), framing `:{cmd}\r\n`, raw scaling (Hz×100, amplitude×100, duty×10, offset+120), waveforms from `mhs5200/enums.py`, save `s{slot}u` / load `s{slot}v`, model `r0c`.
  - `src/transport.rs`: `Transport` trait plus `SerialPort` (57600 8N1, 500 ms timeouts, no flow control) and an in-memory mock.
  - `src/device.rs`: two channels, on/off, read/write, save/load. Setters check the device replies `ok`.
  - `src/config.rs`: serde TOML snapshot plus optional `[[sequence]]` steps (`delay_ms` then a snapshot). `apply` pushes the snapshot, then each step.
  - `src/music.rs`: `get_freq`, note names, `twinkle` and `baby_shark`. Playback uses channel 1 (the Python helper indexes `channels[1]`, which is channel 2; the port uses channel 1).
  - `src/bin/mhs5200-apply.rs`: `--config path.toml`, apply and exit.
  - `src/bin/mhs5200-tui.rs`: ratatui + crossterm. Optional `--config` loads a snapshot, then stays live.
  - `examples/bench.toml`: one snapshot and a short sequence so `make apply` has a file to run.
- `Makefile` is the only entry point: `fmt`, `clippy`, `test`, `build`, `tui`, `apply CONFIG=...`. Hardware is not required for `make test`.
- `.gitignore`: `target/`, plus the existing LaTeX artifact patterns if that file is created or updated.

## TOML

```toml
[device]
port = "/dev/ttyUSB0"

output_on = true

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
frequency_hz = 880.0
channel = 1
```

Sequence steps name the channel and only the fields they change, after `delay_ms`.

## TUI

One screen, both channels: output on/off, waveform, frequency, amplitude, offset, phase, duty, device memory load/save (slots 0–9). Keys adjust the focused field and write through immediately. A music panel plays `twinkle`, `baby_shark`, or the chromatic scale on channel 1 and can be stopped. Quit restores the terminal.

## Tests

Mock transport only in default `cargo test`: command framing, scaling, `ok` handling, TOML apply order including delays (time source injected so tests do not sleep), note frequencies (A4 = 440 Hz). A `hardware` cargo feature is wired but not run by `make test`.

## Archive (last)

When mock tests and a manual checklist match Python behavior (on/off, both channels, save/load, model read, one song), move `mhs5200/`, `tests/`, `Examples/`, `pyproject.toml`, and `.pre-commit-config.yaml` to `archive/python/`. Replace `README.md` with install, `make` targets, TOML, TUI keys, and a pointer to the archive. Drop Python from the Makefile.

## Git

First execution step writes this plan under `plans/` and commits it. Later commits follow `git/commit-format.mdc` and `git/commit-atomicity.mdc`: one file per commit unless a header/impl-style pair cannot build apart (for example `Cargo.toml` and the first `src/lib.rs` that the manifest names). Configure repo-local `user.name` / `user.email` per the git rules before committing. Push only if a remote exists.
