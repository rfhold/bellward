#!/usr/bin/env bash
# rerun.sh [--draw]: rebuild fit.json from tune.json, prove the formula, count faults into check.json; --draw also redraws every sheet (about 10 minutes)
cd "$(dirname "$0")"; S=~/.cache/bellward-art/fit-armor; set -o pipefail
bash bl.sh rows.py 2>&1 | grep -E "WROTE|Error" ; bash bl.sh refs.py 2>&1 | grep -E "REFS|Error"
uv run --with numpy==2.5.5 python3 verify.py $S/reference.npz || exit 1
bash bl.sh check.py 2>&1 | sed 's/np.float64(\([0-9.]*\))/\1/g' | grep -E "CHECK [a-z]|gaps|Error"
[ "$1" = --draw ] && for w in reed-cutter potter drover ferryman ratcatcher hearth-tender motion motion-2; do bash bl.sh final.py $w 2>&1 | grep -E "DREW|Error"; done; true
