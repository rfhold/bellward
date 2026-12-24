"""J01 bronze kettle helm: one hollow shell (dome, band, flared brim) plus an inner head ring."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/helmets'))
from forge import *
S = Scene('J01', .00046, 515, 560, 1.12, .94)  # icon and fit crops are wider and lower than the inferred views
BZ = S.mat('Bronze', (172, 119, 80)); BD = S.mat('Bronze band', (136, 90, 64), .76); LT = S.mat('Bronze light', (200, 146, 102), .64)
DK = S.mat('Bronze shade', (92, 58, 38), .85); IN = S.mat('Bronze lining', (58, 37, 25), .9)
ang = (0, 24, 48, 71, 93, 116, 138, 160, 180)
dome = [(0,553,553,196),(66,484,626,215),(125,410,680,244),(158,345,722,290),(190,296,765,346),(218,256,792,406),(240,229,812,470),(250,205,830,556)]
def dome_ring(d, wave, inset=0):
    x, yf, yr, z = d; r = ring(x, yf, yr, z, ang, 553 - (z - 196) * .1 if x else 553)
    return [(p[0], p[1], p[2] + wave * (1 if i % 2 else -1)) for i, p in enumerate(r)]
D = [dome_ring(d, w) for d, w in zip(dome, (0, 0, 4, 6, 15, 8, 13, 0))]
band = [ring(265,184,846,569,ang,515,6), ring(266,182,848,612,ang,515,8), ring(257,192,838,628,ang,515,8)]
brim = ring(362,54,968,744,ang,511,58); lip = ring(354,68,952,769,ang,511,56); under = ring(330,98,925,764,ang,511,54)
throat = ring(234,222,812,634,ang,517,6)
idome = [ring(x, yf, yr, z, ang, 545 if x else 550) for x, yf, yr, z in ((224,238,806,540),(204,284,776,420),(160,365,716,320),(92,455,645,250),(0,550,550,226))]
sh = S.part('Kettle helm')
sh.lathe(D + band + [brim, lip, under, throat] + idome, [BZ]*7 + [LT, BD, DK, BZ, BD, DK] + [IN]*6,
         rows=(4, 6, 7, 10, 13, 14), lit=(8, 9, 11, 12), ribs=True, lit_ribs=())
sh.done(LT, 2.4, dull=(IN, DK))
# head ring: high behind the brow, low at the nape, as the arc seen under the brim
top = ring(240,214,818,600,ang,517,8); t2 = ring(206,254,778,600,ang,517,8)
lo = ring(238,216,816,648,ang,517,150); l2 = ring(204,256,776,642,ang,517,150)
r = S.part('Head ring'); r.lathe([top, lo, l2, t2, top], [BD, BD, DK, IN], rows=(0, 3, 4), lit=(1, 2)); r.done(BZ, 2, dull=(IN,))
S.finish()
