#!/usr/bin/env bash
# Rebuild every model from code: items, characters, then the fit of the items to each character.
# --game also copies the result into ../game/assets.
set -euo pipefail
cd "$(dirname "$0")"
art=$PWD fit=$PWD/integration/fit log=$PWD/log
[[ $# == 0 || $* == --game ]] || { echo "usage: build.sh [--game]" >&2; exit 2; }
for need in blender uv python3; do command -v "$need" > /dev/null || { echo "$need is not installed" >&2; exit 1; }; done
mkdir -p "$log" "$fit/armor/items" "$fit/carried/items"

run() { # run NAME COMMAND...: keep the output, show its end on failure
  local name=$1; shift
  bash tools/quiet "$@" > "$log/$name.log" 2>&1 || { tail -20 "$log/$name.log" >&2; echo "$name failed, see $log/$name.log" >&2; exit 1; }
}

echo "Items"
for item in models/[A-Z][0-9][0-9]; do
  run "${item#models/}" blender -b -t 1 --factory-startup --python-exit-code 1 -P "$art/$item/build.py"
done
# Leg armor: split the shins where boots cover them, so the game can hide that part.
for item in L01 L02 L03 L04 L05; do
  run "$item-cut" uv run --with numpy==2.5.5 python models/_groups/greaves/bootcut.py "$item"
done

echo "Characters"
for folder in keeper-remake/final/*/; do run "$(basename "$folder")" bash "$folder/build.sh"; done

echo "Fit"
run fit-armor-items bash "$fit/armor/bl.sh" "$fit/armor/mkitems.py"
run fit-armor bash "$fit/armor/bl.sh" "$fit/armor/rows.py"
run fit-capes bash "$fit/carried/py.sh" cape.py
run fit-carried bash "$fit/carried/py.sh" place.py

if [[ ${1:-} == --game ]]; then python3 ../game/tools/bring_in_models.py "$art"; fi
echo "Done"
