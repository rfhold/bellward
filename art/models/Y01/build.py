import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/goods'))
from stones import ore
ore('Y01', 'Copper ore', [(226, 150, 100), (196, 116, 70), (150, 82, 50)], (116, 104, 94), patina=(98,146,118))   # metal light, mid, dark; rock
