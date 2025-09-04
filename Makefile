.PHONY: fmt lint test demo

fmt:
	cargo fmt --all

lint:
	cargo clippy --all-targets -- -D warnings

test:
	cargo test

demo:
	cargo run
