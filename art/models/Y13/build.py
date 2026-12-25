import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/goods'))
from stones import cluster
cluster('Y13', 'Rough ruby', [(216,92,92), (208,74,76), (176,44,47), (156,36,40)], (142, 136, 130), [
    dict(at=(-.012, .006, .018, 14, 330), r=.05, body=.09, tip=0, barrel=.2),
    dict(at=(.05, -.012, .012, 40, 60), r=.036, body=.066, tip=0, barrel=.2),
    dict(at=(-.056, -.022, .01, 48, 300), r=.03, body=.056, tip=0, barrel=.2),
    dict(at=(.004, -.048, .01, 52, 10), r=.025, body=.046, tip=0, barrel=.2)], seed=9)
