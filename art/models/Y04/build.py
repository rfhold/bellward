import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/goods'))
from stones import ore
ore('Y04', 'Silver ore', [(214, 218, 226), (180, 186, 196), (136, 142, 154)], (92, 96, 106))   # metal light, mid, dark; rock
