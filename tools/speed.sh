#!/bin/sh
# Where the time goes in the walk: tools/speed.sh <folder with eboot.bin> <name for logs/NAME.txt>
BB_CARD="sprj_sm24_eng.fsb+120" BB_WATCH="sprj_sm24_eng.fsb+130" sh tools/walk.sh "$1" "sprj_sm24_eng.fsb+128/64"
cp logs/draw5.txt "logs/$2.txt"
python tools/card.py "logs/$2.txt" "${3:-12}"
grep "^WATCH itself" "logs/$2.txt" | head -${3:-12}
grep "sm24_eng" "logs/$2.txt" | cut -c1-100
