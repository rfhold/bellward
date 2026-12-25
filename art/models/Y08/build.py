import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/goods'))
from stones import ore
ore('Y08', 'Adamant ore', [(206, 170, 214), (166, 126, 174), (122, 84, 132)], (104, 100, 102), variant=1)   # metal light, mid, dark; rock
