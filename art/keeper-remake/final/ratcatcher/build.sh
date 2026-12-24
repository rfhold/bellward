#!/usr/bin/env bash
# Rebuild ratcatcher.glb and ratcatcher.blend.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
tmp=${TMP_RATCATCHER:-${TMPDIR:-/tmp}/bellward-art/ratcatcher}
mkdir -p "$tmp"
export PYTHONDONTWRITEBYTECODE=1
cd "$here/../../../tools"
blend() { bash quiet blender -b -t 2 --factory-startup --python-exit-code 1 -P "$@"; }
py() { bash quiet uv run --with pillow==13.0.0 --with numpy==2.5.5 --with scipy==1.18.1 python "$@"; }
blend "$here/model.py" -- "$tmp/model.npz"
py "$here/export.py" "$tmp/model.npz"
for _ in 1 2; do  # match each painted plane's brightness in the reference light
  blend "$here/shots.py" -- "$tmp" fit
  py "$here/tone.py" "$tmp/model.npz" "$tmp/shots"
  py "$here/export.py" "$tmp/model.npz"
done
blend "$here/scene.py" -- "$tmp"
