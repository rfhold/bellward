import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/goods'))
from stones import ore
ore('Y07', 'Platinum ore', [(248, 244, 236), (222, 215, 206), (180, 171, 160)], (72, 70, 64), variant=1)   # metal light, mid, dark; rock
