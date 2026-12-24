import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/materials'))
from ingot import bar
bar('V04', 'Iron', (123, 116, 119), (86, 82, 82), (150, 143, 146), (120, 114, 116))   # top, side, top edge, side edge
