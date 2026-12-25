#!/usr/bin/env bash
# Build the things that stand in the world: all of them, or the names given.
set -euo pipefail
cd "$(dirname "$0")"
[[ $# -gt 0 ]] || set -- $(for f in */build.py; do dirname "$f"; done)
for name; do
  out=$(bash ../tools/quiet blender -b -t 1 --factory-startup --python-exit-code 1 -P "$PWD/$name/build.py" 2>&1) || { tail -20 <<< "$out" >&2; exit 1; }
  grep BUILT <<< "$out"
done
