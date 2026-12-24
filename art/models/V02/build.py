import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/materials'))
from ingot import bar
bar('V02', 'Silver', (191, 187, 189), (155, 149, 148), (222, 220, 222), (194, 190, 190))   # top, side, top edge, side edge
