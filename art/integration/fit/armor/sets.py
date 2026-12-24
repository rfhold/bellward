"""sets.py OUT KEEPER,.. [poses]: matching sets 1-5, cloth and a mixed set, front and back"""
import sys; sys.path.insert(0, __file__.rsplit('/', 1)[0])
from draw import *
SETS = {'1': ['J01','K01','L01','M01','N01'], '2': ['J02','K02','L02','M02','N02'], '3': ['J03','K03','L03','M04','N02'], '4': ['J04','K04','L04','M05','N03'], '5': ['J05','K05','L05','M03','N01'], 'cloth': ['J07','K07','L07','M01','N01'], 'linen': ['J06','K06','L06','M02'], 'mixed': ['K03','L07','M04','N03']}
if __name__ == '__main__':
    a = sys.argv[sys.argv.index('--')+1:]; T = rows.load(); C = []
    for k in a[1].split(','):
        for n, w in SETS.items():
            for az in (20, 200): C.append(dict(k=k, worn=w, az=az, el=5, label=f'{k} {n}', span=2.0, at=(0, .97, 0)))
    sheet(a[0], C, 8, (250, 420), T)
