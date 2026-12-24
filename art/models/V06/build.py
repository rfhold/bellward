import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/materials'))
from ingot import bar
bar('V06', 'Bronze', (192, 147, 106), (153, 108, 72), (222, 182, 138), (193, 148, 106))   # top, side, top edge, side edge
