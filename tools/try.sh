#!/bin/sh
# Builds, then plays to the character creator and beyond: tools/try.sh <folder with eboot.bin> "<picture numbers>" ["<more buttons>"]
# Pictures and one overview sheet land in logs/shot4 and logs/sheet4.png, the log in logs/draw5.txt.
cargo build --release --offline > logs/build.txt 2>&1 || { grep -A8 "^error" logs/build.txt; exit 1; }
mkdir -p logs/look2 logs/shot4; rm -f logs/shot4/*.png logs/sheet4.png
# a new game only comes up when there is no save: each run gets an empty folder of its own
mkdir -p logs/saves-new; BB_SAVES=$(mktemp -d logs/saves-new/XXXXXX); export BB_SAVES
BB_LOOK=logs/look2 sh tools/newgame.sh "$1" logs/shot4 "$2" "$3" > logs/draw5.txt 2>&1; echo "exit $?"
grep "^NOTE  [gp]\|^GPU\|^CRASH\|^STOP\|VUID" logs/draw5.txt | cut -c1-300 | sort | uniq -c | sort -rn | head -40
grep "^SHOT" logs/draw5.txt | tail -1
ls logs/shot4/*.png > /dev/null 2>&1 && python tools/sheet.py logs/sheet4.png logs/shot4/*.png
