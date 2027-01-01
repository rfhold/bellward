#!/bin/bash
# Bakes the sheets of burning gas into game/assets/effects. Takes a good hour on 3 threads.
set -e
cd "$(dirname "$0")"
work=${TMPDIR:-/tmp}/bellward-gas
out=../../game/assets/effects
mkdir -p "$work" "$out"
rustc -O -C target-cpu=native --edition 2024 gas.rs -o "$work/gas"
for sheet in ${*:-boom-1 gust-1 lick-1 boom-2 gust-2 flow-1 star-1 burst-1 burst-2 shred-1 surge-1 balm-1}; do
    case $sheet in flow* | star* | burst* | shred* | surge* | balm*) cells=128 ;; *) cells=160 ;; esac
    "$work/gas" "${sheet%-*}" "${sheet#*-}" "$work/$sheet.pam" 192 $cells 2>"$work/$sheet.log"
    magick "$work/$sheet.pam" -define png:color-type=6 -define png:compression-level=9 "$out/$sheet.png"
done
