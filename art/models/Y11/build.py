import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/goods'))
from stones import cluster
cluster('Y11', 'Rough sapphire', [(122,148,208), (84,120,196), (46,84,166), (36,70,146)], (134, 126, 116), [
    dict(at=(-.006, .008, .01, 9, 250), r=.034, body=.06, tip=.125, chop=((.35, -.45, .8), .8)),
    dict(at=(.042, -.006, .01, 34, 78), r=.028, body=.045, tip=.10),
    dict(at=(-.044, -.016, .01, 42, 300), r=.026, body=.04, tip=.08, chop=((-.3, -.3, .9), .8)),
    dict(at=(.008, -.036, .005, 44, 20), r=.021, body=.036, tip=.065)], seed=6)
