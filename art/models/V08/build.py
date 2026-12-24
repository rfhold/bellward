import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/materials'))
from ingot import bar
bar('V08', 'Adamant', (191, 166, 198), (155, 125, 156), (225, 207, 228), (196, 170, 198))   # top, side, top edge, side edge
