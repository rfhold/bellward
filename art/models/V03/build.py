import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/materials'))
from ingot import bar
bar('V03', 'Platinum', (219, 213, 207), (193, 183, 172), (244, 240, 234), (227, 219, 210))   # top, side, top edge, side edge
