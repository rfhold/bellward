#!/usr/bin/env bash
# bl.sh SCRIPT [args]: quiet headless Blender on a script of this folder
here=$(cd "$(dirname "$0")" && pwd); s="$here/$1"; shift
export PYTHONDONTWRITEBYTECODE=1
cd "$here/../../../tools"; exec bash quiet blender -b -t 1 --factory-startup --python-exit-code 1 -P "$s" -- "$@"
