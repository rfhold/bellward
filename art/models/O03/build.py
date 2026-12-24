"""O03 plum cape: broad folds from a rolled collar, lighter front and hem bands, brass ring clasp."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/cloth'))
from cape import *
S = Scene('O03', (.001, .001, .001), 0, 0, [
    ('Plum cloth', (106, 61, 78), .88), ('Plum light', (134, 77, 93), .86), ('Plum shade', (82, 46, 59), .9), ('Plum lining', (66, 38, 46), .92),
    ('Brass', (190, 140, 74), .66), ('Brass light', (208, 160, 94), .62)])
rows = [1462, 1425, 1385, 1300, 1200, 1090, 970, 850, 786, 750]
fold = [.2, 1, -.9, .7, -1, .9, -.8, .6, -.3]
amp = table([(-1462, 0), (-1425, 0), (-1385, 1), (-1300, 4), (-1200, 8), (-1090, 13), (-970, 17), (-850, 21), (-750, 24)])
drape(S, 'Cape', rows, 8, fold, lambda h: amp(-h), ('Plum cloth', 'Plum light', 'Plum lining', 'Plum lining'), lambda h: 26 if h > 1000 else 32)
collar(S, ('Plum lining', 'Plum light', 'Plum light', 'Plum cloth', 'Plum shade', 'Plum shade', 'Plum lining', 'Plum lining'))
ring(S, 1408, -226, 66, 49, 27, ('Brass', 'Brass light', 'Brass light', 'Brass', 'Brass', 'Brass'))
S.finish()
