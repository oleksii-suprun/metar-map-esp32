#!/bin/sh
set -eu

firmware="$1"
build_dir="$(dirname "$firmware")/build"

exec espflash flash \
    --bootloader "$build_dir/bootloader.bin" \
    --partition-table "$build_dir/partition-table.bin" \
    --erase-data-parts ota \
    --monitor \
    "$firmware"