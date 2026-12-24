#!/usr/bin/env bash
# run.sh: rebuild fit.json and the capes, prove the formula and count contacts. --sheets also renders the pictures. --tune is not included: see NOTES.md.
set -euo pipefail
D=$(cd "$(dirname "$0")" && pwd); S=~/.cache/bellward-art/fit-carried/sheet; K=(reed-cutter potter drover ferryman ratcatcher hearth-keeper)
bash "$D/py.sh" cape.py; bash "$D/py.sh" same.py; bash "$D/py.sh" place.py; bash "$D/py.sh" proofref.py; bash "$D/py.sh" prove.py
rm -f "$D/check.json"; bash "$D/bl.sh" check.py | grep -E "DONE|Error"; bash "$D/py.sh" summary.py
if [[ ${1:-} == --sheets ]]; then
  for k in "${K[@]}"; do bash "$D/bl.sh" sheets.py keeper "$k" >/dev/null; bash "$D/py.sh" stack.py "$D/sheet-$k.jpg" 3000 "$S/$k-a.jpg" "$S/$k-b.jpg" "$S/$k-c.jpg"; done
  for k in reed-cutter ferryman hearth-keeper; do bash "$D/bl.sh" sheets.py motion "$k" >/dev/null; done
  bash "$D/py.sh" stack.py "$D/motion.jpg" 3000 "$S/reed-cutter-motion.jpg" "$S/ferryman-motion.jpg" "$S/hearth-keeper-motion.jpg"
fi
