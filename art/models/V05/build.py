import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/materials'))
from ingot import bar
bar('V05', 'Mithril', (169, 182, 156), (127, 139, 110), (208, 220, 193), (171, 184, 154))   # top, side, top edge, side edge
