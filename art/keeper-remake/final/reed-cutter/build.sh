#!/usr/bin/env bash
# Rebuild reed-cutter.glb and reed-cutter.blend.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
tmp=${TMP_REED_CUTTER:-${TMPDIR:-/tmp}/bellward-art/reed-cutter}
mkdir -p "$tmp"
export PYTHONDONTWRITEBYTECODE=1
cd "$here/../../../tools"
blend() { bash quiet blender -b -t 2 --factory-startup --python-exit-code 1 -P "$@"; }
py() { bash quiet uv run --with pillow==13.0.0 --with numpy==2.5.5 --with scipy==1.18.1 python "$@"; }
blend "$here/model.py" -- "$tmp/model.npz"
rm -f "$tmp/gain.npy"
py "$here/export.py" "$tmp/model.npz"
for _ in 1 2; do  # match each plane's tone to the painting
  blend "$here/calibrate.py" -- "$tmp"
  py "$here/calibrate.py" "$tmp"
  py "$here/export.py" "$tmp/model.npz"
done
py "$here/export.py" "$tmp/model.npz" --final
blend "$here/scene.py" -- "$tmp"
