"""B07 stinger dagger: the sting of a scorpion with its bulb as guard, the last tail plates as grip. Units are mm."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/staves'))
from family import *
PALETTE.update({
    'Plate': ((146, 108, 66), .82), 'Plate light': ((172, 138, 92), .8), 'Plate shade': ((114, 76, 46), .85), 'Plate dark': ((78, 52, 36), .9),
    'Sting': ((86, 54, 38), .72), 'Sting light': ((122, 82, 54), .7), 'Sting shade': ((62, 42, 33), .75), 'Sting tip': ((44, 32, 28), .72),
    'Sinew': ((168, 146, 110), .92), 'Sinew dark': ((112, 90, 64), .94)})
it = Item('B07', 0, 0, .001)
SEC = [(-1, 0), (-.68, -.74), (0, -1), (.72, -.78), (1, 0), (.72, .78), (0, 1), (-.68, .74)]
def body(path, sec=SEC):
    R = []
    for i, (x, z, w, d) in enumerate(path):
        a, b = path[max(i - 1, 0)], path[min(i + 1, len(path) - 1)]; tx, tz = b[0] - a[0], b[1] - a[1]; l = math.hypot(tx, tz); nx, nz = -tz / l, tx / l
        R.append([(x + nx * w * p, d * q, z + nz * w * p) for p, q in sec])
    return R
P, L, H, D = 'Plate', 'Plate light', 'Plate shade', 'Plate dark'
# bulb and sting are one shell: swollen at the root, then a long hook, sharp on the inside
S = spline([(0, -56, 17, 15), (4, -68, 29, 23), (10, -88, 37, 27), (13, -112, 33, 23), (12, -138, 23, 16), (9, -175, 18.5, 12.5), (1, -215, 15, 10), (-14, -254, 11.5, 7.5), (-37, -289, 7.5, 5), (-60, -311, 3.6, 2.6)], 17)
R = body(S) + [[(-73, 0, -320)]]
def hue(z):
    if z > -72: return [D] * 8
    if z > -118: return [P, L, L, P, H, P, L, P]
    if z > -138: return [H, P, P, H, D, H, P, H]
    if z > -262: return ['Sting', 'Sting light', 'Sting', 'Sting shade', 'Sting shade', 'Sting', 'Sting light', 'Sting']
    return ['Sting tip', 'Sting shade', 'Sting tip', 'Sting tip', 'Sting tip', 'Sting tip', 'Sting shade', 'Sting tip']
it.loft('Sting', R, [hue(s[1]) for s in S], D)
# tail plates: each flares over the next one, with keels at front and back
for i, (z0, z1, w) in enumerate(((-58, -22, 22), (-24, 12, 23), (10, 47, 24), (45, 84, 25.5))):
    path = [(0, z0, w - 7, w - 9), (0, z0 + 4, w - 1.5, w - 3.5), (0, z0 + 15, w + .5, w - 1.5), (0, z1 - 9, w + 2.5, w), (0, z1 - 1, w + 4, w + 1.5), (0, z1 + 3, w - 3, w - 5)]
    it.loft(f'Plate {i + 1}', body(path), [[D] * 8, [H, P, P, H, H, H, P, P], [P, L, P, P, H, P, L, P], [L, L, L, P, P, P, L, L], [D] * 8], D)
it.lathe('Binding', [(-64, 20, 'Sinew dark', 18), (-61, 25.5, 'Sinew', 22.5, 2), (-55, 25.5, 'Sinew dark', 22.5, 2), (-52.5, 23, 'Sinew', 20, 2), (-50, 25, 'Sinew', 22.5, 2), (-45, 24.5, 'Sinew dark', 22, 2), (-42, 18, 'Sinew dark', 16)], 8, cap='Sinew dark')
it.lathe('Butt', [(80, 21, D, 18), (88, 23, 'Sinew', 20), (98, 22, 'Sinew dark', 19), (103, 13, 'Sinew dark', 11)], 8, cap='Sinew dark')
it.save()
