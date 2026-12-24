import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/materials'))
from ingot import bar
bar('V07', 'Steel', (192, 189, 193), (158, 152, 153), (222, 219, 223), (196, 191, 193))   # top, side, top edge, side edge
