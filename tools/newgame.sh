#!/bin/sh
# A test run that starts a new game by itself: tools/newgame.sh <folder with eboot.bin> <folder for the pictures> "<picture numbers>" ["<more buttons>"]
# The logos go eight times as fast. Cross until a new game begins (its sound file opens a second time), then up and cross on
# both pages of settings; the opening film (sprj_opening) follows, and after it the character creator (bd_m_8000).
N="sprj_pscom.fsb#2"
BB_FAST=${BB_FAST:-8:830} BB_KEYS="sprj_smain.itl+60/22<$N:cross $N+50:up $N+62:cross $N+90:up $N+102:cross $4" BB_SHOTS="$3" BB_SHOT="$2" exec ./target/release/bb-port.exe run "$1" "${SECONDS_:-20}"
