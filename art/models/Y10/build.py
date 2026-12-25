import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/goods'))
from stones import cluster
cluster('Y10', 'Rough amethyst', [(178,110,188), (156,88,166), (124,66,136), (106,54,117)], (128, 120, 116), [
    dict(at=(-.004, .014, .015, 5, 200), r=.037, body=.095, tip=.052),
    dict(at=(.044, -.004, .015, 26, 80), r=.029, body=.075, tip=.042, chop=((.5, -.3, .8), .84)),
    dict(at=(-.046, .0, .012, 30, 285), r=.03, body=.062, tip=.044),
    dict(at=(.0, -.04, .01, 34, 5), r=.026, body=.05, tip=.036),
    dict(at=(-.02, .045, .01, 32, 190), r=.023, body=.05, tip=.034)])
