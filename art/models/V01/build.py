import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/materials'))
from ingot import bar
bar('V01', 'Gold', (229, 188, 119), (197, 144, 76), (249, 219, 162), (232, 186, 120))   # top, side, top edge, side edge
