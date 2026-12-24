#!/usr/bin/env bash
# py.sh SCRIPT [args]: quiet Python with numpy and Pillow on a script of this folder
here=$(cd "$(dirname "$0")" && pwd); s="$here/$1"; shift
export PYTHONDONTWRITEBYTECODE=1
cd "$here/../../../tools"; exec bash quiet uv run --with numpy==2.5.5 --with pillow==13.0.0 python "$s" "$@"
