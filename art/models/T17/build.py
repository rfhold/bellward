import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/food'))
from meat import dragon_meat
dragon_meat()
