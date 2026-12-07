.PHONY: fmt clippy test build tui apply clean

CONFIG ?= examples/bench.toml
ARGS ?=

fmt:
	cargo fmt --all

clippy:
	cargo clippy --workspace --all-targets -- -D warnings

test:
	cargo test --workspace

build:
	cargo build --workspace --release

tui:
	cargo run --release --bin mhs5200-tui -- $(ARGS)

apply:
	cargo run --release --bin mhs5200-apply -- --config $(CONFIG)

clean:
	cargo clean
