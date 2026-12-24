#!/bin/sh
# Builds, then goes on with the saved game: tools/goon.sh <folder with eboot.bin> "<pictures to save>" ["<more buttons>"]
# LOOK=1 keeps the graphics programs in logs/look2, which costs time.
# Cross is pressed again and again, which chooses Continue. Pictures, sheet and log land where tools/try.sh puts them.
cargo build --release --offline > logs/build.txt 2>&1 || { grep -A8 "^error" logs/build.txt; exit 1; }
# each test begins with its own copy of the same save, so a run that is cut off spoils nothing
mkdir -p logs/saves-goon; BB_SAVES=$(mktemp -d logs/saves-goon/XXXXXX); export BB_SAVES; cp -r logs/save-after-contract/SPRJ0005 "$BB_SAVES"/ || exit 1
mkdir -p logs/look2 logs/shot4; rm -f logs/shot4/*.png logs/sheet4.png
${LOOK:+env BB_LOOK=logs/look2} env BB_FAST=${BB_FAST:-8:sprj_xm24.fsb+2} BB_KEYS="sprj_smain.itl+60/${EACH:-12}<m2:cross $3" BB_SHOTS="$2" BB_SHOT=logs/shot4 timeout -k 5 $((${SECONDS_:-20} + 15)) ./target/release/bb-port.exe run "$1" "${SECONDS_:-20}" > logs/draw5.txt 2>&1; echo "exit $?"
grep "^NOTE  [gp]\|^GPU\|^CRASH\|^STOP\|VUID" logs/draw5.txt | cut -c1-300 | sort | uniq -c | sort -rn | head -40
grep "^SHOT" logs/draw5.txt | tail -1
ls logs/shot4/*.png > /dev/null 2>&1 && python tools/sheet.py logs/sheet4.png logs/shot4/*.png
