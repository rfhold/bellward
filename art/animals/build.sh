#!/usr/bin/env bash
# Builds all animals, or those named: build.sh [stag sheep chicken]
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
[ $# -gt 0 ] || set -- stag sheep chicken
for kind; do blender -b -t 1 --factory-startup --python-exit-code 1 -P "$here/$kind/build.py" 2>&1 | grep -E '^(CLIP|REACH|SAVED|PARTS|Traceback|\w*Error)'; done
