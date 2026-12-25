import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/goods'))
from stones import cluster
cluster('Y14', 'Rough diamond', [(222,223,226), (194,195,199), (184,188,195), (150,156,166)], (64, 64, 66), [
    dict(at=(-.012, .006, .022, 27, 35), r=.046, body=.112, tip=0, sides=4, barrel=.75, roll=20),
    dict(at=(.044, -.024, .014, 32, 70), r=.034, body=.084, tip=0, sides=4, barrel=.75, roll=50),
    dict(at=(-.05, -.034, .01, 36, 310), r=.029, body=.072, tip=0, sides=4, barrel=.75, roll=10)], seed=12)
