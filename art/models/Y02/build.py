import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/goods'))
from stones import ore
ore('Y02', 'Tin ore', [(206, 198, 184), (176, 167, 152), (138, 129, 115)], (98, 80, 66), variant=1)   # metal light, mid, dark; rock
