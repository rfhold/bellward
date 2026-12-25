import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/goods'))
from stones import cluster
cluster('Y12', 'Rough emerald', [(118,190,142), (74,166,112), (42,136,82), (30,116,68)], (150, 144, 134), [
    dict(at=(-.002, .014, .0, 5, 90), r=.036, body=.155, tip=0),
    dict(at=(.046, .0, .0, 20, 85), r=.027, body=.118, tip=0, chop=((.55, -.25, .8), .88)),
    dict(at=(-.046, .0, .0, 17, 280), r=.028, body=.10, tip=0),
    dict(at=(.004, -.04, .0, 32, 15), r=.023, body=.078, tip=0)], seed=4)
