import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/goods'))
from stones import ore
ore('Y05', 'Gold ore', [(249, 214, 140), (226, 176, 92), (184, 130, 62)], (128, 112, 96), variant=1)   # metal light, mid, dark; rock
