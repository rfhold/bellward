#!/usr/bin/env bash
# Builds all animals, or those named: build.sh [stag sheep chicken ..]
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
[ $# -gt 0 ] || set -- stag sheep chicken donkey wolf raven spider crocodile skeleton dragon \
  horse camel unicorn ibex goat cow bull pigeon parrot owl bat bear scorpion crab spider-queen spiderling egg \
  goblin ogre troll zombie vampire dracula imp ghost werewolf
for kind; do blender -b -t 1 --factory-startup --python-exit-code 1 -P "$here/$kind/build.py" 2>&1 | grep -E '^(CLIP|SEAM|SLIDE|slide|REACH|SAVED|PARTS|Traceback|\w*Error)'; done
