.DEFAULT_GOAL := help

CARGO ?= cargo
ESPFLASH ?= espflash

FIRMWARE ?= target/riscv32imac-esp-espidf/release/metar-map
IMAGE_DIR = $(dir $(FIRMWARE))
BUILD_DIR = $(IMAGE_DIR)build
FLASHER_ARGS = $(wildcard $(BUILD_DIR)/esp-idf-sys/*/out/build/flasher_args.json)
IMAGE_MCU = $(shell jq -er .extra_esptool_args.chip "$(FLASHER_ARGS)")
FLASH_SIZE = $(shell jq -er '.flash_settings.flash_size | ascii_downcase' "$(FLASHER_ARGS)")

.PHONY: help validate espflash/board-info espflash/save-image/factory espflash/save-image/ota

help: ## Show available commands
	@awk 'BEGIN {FS = ":.*## "} /^[a-zA-Z0-9_\/-]+:.*## / {printf "  %-24s %s\n", $$1, $$2}' $(MAKEFILE_LIST)

validate: ## Check formatting, run Clippy and build release firmware
	$(CARGO) fmt --all -- --check
	$(CARGO) clippy --all-targets --all-features --workspace -- -D warnings
	$(CARGO) build --release --locked

espflash/board-info: ## Show connected ESP32 board information
	@$(ESPFLASH) board-info

espflash/save-image/factory: ## Save a merged factory image (optional FIRMWARE=path/to/elf)
	@$(ESPFLASH) save-image \
		--chip "$(IMAGE_MCU)" \
		--flash-size "$(FLASH_SIZE)" \
		--bootloader "$(BUILD_DIR)/bootloader.bin" \
		--partition-table "$(BUILD_DIR)/partition-table.bin" \
		--merge \
		"$(FIRMWARE)" "$(IMAGE_DIR)metar-map-$(IMAGE_MCU)-factory.bin"

espflash/save-image/ota: ## Save an OTA application image (optional FIRMWARE=path/to/elf)
	@$(ESPFLASH) save-image \
		--chip "$(IMAGE_MCU)" \
		--flash-size "$(FLASH_SIZE)" \
		--partition-table "$(BUILD_DIR)/partition-table.bin" \
		"$(FIRMWARE)" "$(IMAGE_DIR)metar-map-$(IMAGE_MCU)-ota.bin"
