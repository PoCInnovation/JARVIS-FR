.PHONY: fmt fmt-check lint test build verify docker-up docker-down

fmt:
	cargo fmt --all

fmt-check:
	cargo fmt --all -- --check

lint:
	cargo clippy --workspace --all-targets -- -D warnings

test:
	cargo test --workspace

build:
	cargo build --workspace

verify: fmt-check lint test build

docker-up:
	docker compose up --build

docker-down:
	docker compose down
