.PHONY: build test clean

build:
	cargo build-sbf --no-default-features

test:
	cargo test --test '*' -- --show-output

clean:
	cargo clean