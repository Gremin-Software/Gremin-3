.PHONY: dev build test lint format check clean run help ci

help:
	@echo "Available commands:"
	@echo "  make run       - Run the game"
	@echo "  make dev       - Run with fast compile (dynamic linking)"
	@echo "  make build     - Build in release mode"
	@echo "  make test      - Run all tests"
	@echo "  make lint      - Run clippy (warnings as errors)"
	@echo "  make format    - Format code with rustfmt"
	@echo "  make check     - Quick compile check"
	@echo "  make ci        - Run all CI checks (format + lint + test)"
	@echo "  make clean     - Clean build artifacts"

run:
	cargo run

dev:
	cargo run

build:
	cargo build --release

test:
	cargo test

lint:
	cargo clippy -- -D warnings

format:
	cargo fmt

check:
	cargo check

ci: format lint test

clean:
	cargo clean
