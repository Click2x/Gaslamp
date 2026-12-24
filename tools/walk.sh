#!/bin/sh
# The same walk each time, to compare speeds: tools/walk.sh <folder with eboot.bin> ["<pictures to save>"]
# Skips the opening scene, gets up and holds the stick forward; prints the pictures per second in the room and where the time went.
BB_PACE=1 SECONDS_=${SECONDS_:-50} BB_FAST="8:sprj_sm24_eng.fsb+250" sh tools/goon.sh "$1" "${2:-p99999}" "sprj_sm24_eng.fsb+16:options sprj_sm24_eng.fsb+50:forward*900" > logs/goon.txt
grep "CRASH\|^TIME\|^STOP" logs/draw5.txt
awk '/sm24_eng/{f=1} f&&/^PACE.*in a second/{print $6}' logs/draw5.txt | tail -n +6 | awk '{s+=$1;n++;l=l" "$1} END{print "in the room, each second:" l; if(n) printf "mean %.1f pictures per second\n", s/n}'
