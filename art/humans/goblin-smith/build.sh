#!/usr/bin/env bash
# Rebuild goblin-smith.glb from the ratcatcher in the game.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
uv run --with pillow==13.0.0 --with numpy==2.5.5 python "$here/build.py"
