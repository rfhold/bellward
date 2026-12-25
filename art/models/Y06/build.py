import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/goods'))
from stones import ore
ore('Y06', 'Mithril ore', [(190, 208, 172), (150, 170, 130), (112, 130, 96)], (100, 96, 92))   # metal light, mid, dark; rock
