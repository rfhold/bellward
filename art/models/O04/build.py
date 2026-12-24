"""O04 lined cape: wine cloth, cream lining turned back along both front edges, cream hem band and collar rim, brass ring clasp."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/cloth'))
from cape import *
S = Scene('O04', (.001, .001, .001), 0, 0, [
    ('Wine cloth', (118, 62, 74), .88), ('Wine light', (142, 76, 90), .86), ('Wine shade', (90, 47, 57), .9), ('Dark hem lining', (66, 40, 42), .92),
    ('Cream lining', (184, 158, 124), .88), ('Cream shade', (158, 133, 102), .9), ('Brass', (190, 140, 74), .66), ('Brass light', (208, 160, 94), .62)])
rows = [1462, 1425, 1385, 1300, 1200, 1090, 970, 850, 802, 742]
fold = [.9, -.6, 1, -.9, .8, -.8, .6, 0, 0]
amp = table([(-1462, 0), (-1425, 0), (-1385, 1), (-1300, 4), (-1200, 8), (-1090, 12), (-970, 15), (-850, 18), (-742, 21)])
width = lambda h: table([(-1462, 48), (-1385, 74), (-1300, 98), (-1090, 138), (-742, 168)])(-h)
drape(S, 'Cape', rows, 8, fold, lambda h: amp(-h), ('Wine cloth', 'Cream lining', 'Cream shade', 'Dark hem lining'), width)
facing(S, 'Turned lining', [1452, 1425, 1385, 1300, 1200, 1090, 970, 850, 802, 734], width, ('Cream lining', 'Cream shade'))
collar(S, ('Cream shade', 'Cream lining', 'Wine light', 'Wine cloth', 'Wine shade', 'Wine shade', 'Wine shade', 'Cream shade'))
ring(S, 1406, -230, 76, 55, 30, ('Brass', 'Brass light', 'Brass light', 'Brass', 'Brass', 'Brass'))
S.finish()
