#!/usr/bin/env bash
# Rebuild hearth-keeper.glb and hearth-keeper.blend.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
tmp=${TMP_HEARTH:-${TMPDIR:-/tmp}/bellward-art/hearth-keeper}
mkdir -p "$tmp"
export PYTHONDONTWRITEBYTECODE=1
cd "$here/../../../tools"
blend() { bash quiet blender -b -t 2 --factory-startup --python-exit-code 1 -P "$@"; }
py() { bash quiet uv run --with pillow==13.0.0 --with numpy==2.5.5 --with scipy==1.18.1 python "$@"; }
blend "$here/model.py" -- "$tmp/model.npz"
blend "$here/calibrate.py" -- "$tmp/model.npz"
py "$here/export.py" "$tmp/model.npz"
blend "$here/scene.py" -- "$tmp"
