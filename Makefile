.DEFAULT_GOAL := help

CARGO ?= cargo
ESPFLASH ?= espflash

.PHONY: help validate espflash/board-info

help: ## Show available commands
	@awk 'BEGIN {FS = ":.*## "} /^[a-zA-Z0-9_\/-]+:.*## / {printf "  %-24s %s\n", $$1, $$2}' $(MAKEFILE_LIST)

validate: ## Check formatting, run Clippy and build release firmware
	$(CARGO) fmt --all -- --check
	$(CARGO) clippy --all-targets --all-features --workspace -- -D warnings
	$(CARGO) build --release

espflash/board-info: ## Show connected ESP32 board information
	@$(ESPFLASH) board-info
