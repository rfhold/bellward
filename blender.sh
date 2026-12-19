#!/bin/bash
set -eu
cd "$(dirname "$0")"
export DISABLE_TELEMETRY=true
export BLENDER_USER_SCRIPTS="${XDG_DATA_HOME:-$HOME/.local/share}/bellward/blender/2.6.7/scripts"
addon="$BLENDER_USER_SCRIPTS/addons/blendermcp.py"
if [[ ! -f "$addon" ]]; then
    source_file=$(uvx --from mcp-for-blender@2.6.7 python -c \
        'from importlib.resources import files; print(files("blender_mcp") / "bundled/addon.py")')
    install -Dm644 "$source_file" "$addon"
fi
exec blender --addons blendermcp "$@"
