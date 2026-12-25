import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/goods'))
from stones import ore
ore('Y03', 'Iron ore', [(182, 98, 66), (148, 72, 48), (108, 52, 38)], (74, 68, 68))   # metal light, mid, dark; rock
