#!/bin/sh
# Builds and runs for some seconds: ./run.sh <folder with eboot.bin> [seconds]
cargo build --release --offline 2>&1 | grep -A8 -E "^warning|^error"
./target/release/bb-port.exe run "$1" "${2:-6}"
