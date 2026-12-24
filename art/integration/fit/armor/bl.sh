#!/usr/bin/env bash
# bl.sh SCRIPT [args]: quiet headless Blender on one thread, used only as Python with BVH and a renderer
s=$(readlink -f "$1"); shift; g=$(cd "$(dirname "$0")/../../.." && pwd); cd "$(dirname "$s")"
exec bash "$g/tools/quiet" blender -b -t 1 --factory-startup --python-exit-code 1 -P "$s" -- "$@"
