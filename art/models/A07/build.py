"""A07 ogre's maul: a burl on a thick branch, a thigh bone driven through it, both bound with hide. Units are mm."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/staves'))
from rare_maul import *
PALETTE.update({
    'Burl': ((132, 108, 82), .9), 'Burl light': ((152, 126, 96), .9), 'Burl shade': ((108, 86, 65), .92), 'Burl dark': ((74, 57, 45), .95), 'Burl worn': ((180, 150, 112), .88),
    'Old bone': ((190, 173, 138), .85), 'Old bone shade': ((160, 140, 106), .88), 'Old bone dark': ((122, 101, 74), .9),
    'Hide': ((92, 56, 42), .92), 'Hide dark': ((66, 42, 34), .94), 'Hide light': ((112, 72, 54), .92), 'Hide seam': ((46, 31, 26), .95)})
it = Item('A07', 0, 0, .001); H = -800
B, L, S, D = 'Burl', 'Burl light', 'Burl shade', 'Burl dark'
# branch: thick and crooked, thinner where the hands go
C = [(4, 0, 452, 25), (-3, 0, 400, 24), (2, 0, 300, 20.5), (0, 0, 180, 19), (0, 0, 0, 19), (0, 0, -130, 20), (6, 0, -300, 22), (12, 2, -440, 25), (4, 0, -560, 29), (-4, 0, -660, 36), (-6, 0, -760, 44), (-6, 0, H - 130, 44), (-10, 0, H - 172, 40)]
R = tube_rings(C, 8, .5, (1, 1.05, .96, 1.02, .97, 1.05, 1, .95))
it.loft('Haft', R, [(B, L, B, B, S, S, B, L)] * (len(R) - 1), D, 'Burl worn')
# burl
rows = [(-228, 4, H - 4, 82, 88), (-206, 2, H + 4, 112, 124), (-146, -6, H + 12, 132, 148), (-70, 4, H - 2, 112, 120), (10, 0, H - 4, 122, 130), (84, 0, H + 2, 104, 108), (118, 0, H, 72, 76)]
R = lump(rows, 9, 11, .085); g = random.Random(4)
mats = [['Burl worn' if i == 0 else g.choice((B, B, L, S)) if 1 < k < 7 else g.choice((B, L)) for k in range(9)] for i in range(6)]
mats[5] = [D] * 9
it.loft('Burl', R, mats, 'Burl worn', D)
V = [p for r in R for p in r]; F = [(9 * i + k, 9 * i + (k + 1) % 9, 9 * i + 9 + (k + 1) % 9, 9 * i + 9 + k) for i in range(6) for k in range(9)]; T = tree(V, F)
# two broken branches of the knot
for n, P in (('Stub low', [(-120, -30, H + 60, 42), (-140, -48, H + 128, 34), (-156, -58, H + 164, 27)]), ('Stub high', [(-96, 20, H - 60, 44), (-116, 34, H - 128, 34), (-120, 42, H - 170, 25)])):
    r = tube_rings(P, 6, .3, (1, .92, 1.06, .97, 1.04, .94)); it.loft(n, r, [(B, L, S, B, S, L)] * 2, D, 'Burl worn')
# thigh bone: neck and two knuckles
O, OS, OD = 'Old bone', 'Old bone shade', 'Old bone dark'
r = tube_rings([(60, 0, H, 60), (120, 0, H, 56), (152, 0, H - 2, 66), (184, 0, H, 84), (206, 0, H, 70)], 8, 0, (1, 1.04, .97, 1, 1.03, .96, 1, 1))
it.loft('Bone', r, [OD, (O, O, OS, OS, OS, O, O, O), (O, OS, OS, O, O, O, O, OS), OS], OD, OD)
for n, s, k in (('Knuckle top', -1, 1), ('Knuckle low', 1, .9)):
    q = [(x, y - 5, H + s * (54 + z) * 1, w) for x, y, z, w in ((166, 0, -10, 40), (184, 0, 2, 66), (216, 0, 6, 73), (246, 0, 4, 62), (262, 0, 0, 36))]
    rr = [[(x, y + 1.25 * k * w * math.sin(a), z + k * w * math.cos(a)) for a in (2 * math.pi * (j + .5) / 8 for j in range(8))] for x, y, z, w in q]
    it.loft(n, rr, [OS, (O, O, O, O, O, O, O, O), (O, O, OS, O, O, OS, O, O), O], OS, O)
# hide
M = ('Hide', 'Hide light')
band(it, 'Strap left', T, (0, 0, H), (1, 0, 0), (0, 0, -1), -120, -72, M, n=12, thick=12, slant=12, edge='Hide dark')
band(it, 'Strap right', T, (0, 0, H), (1, 0, 0), (0, 0, -1), 28, 74, M, n=12, thick=12, slant=-10, edge='Hide dark')
it.lathe('Neck binding', [(H + 118, 47, 'Hide'), (H + 142, 47, 'Hide seam', None, 5), (H + 145, 43, 'Hide light', None, 5), (H + 149, 46, 'Hide', None, 5), (H + 172, 43, 'Hide seam', None, -5), (H + 175, 39, 'Hide', None, -5), (H + 179, 41, 'Hide light', None, -5), (H + 204, 36, 'Hide dark'), (H + 208, 29, 'Hide dark')], 8, cap='Hide dark')
it.lathe('Grip', wrap(-118, 262, 25, [-78, -30, 22, 70, 122, 170, 218], ('Hide', 'Hide seam', 'Hide light'), 7, 3, 5), 8, cap='Hide dark')
it.save()
