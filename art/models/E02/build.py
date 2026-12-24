"""E02 pearl staff: forked branch cradling a faceted pearl."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/staves'))
from family import *
it = Item('E02', 394, 590, SHEET)
lower = [(471, 14, 14), (466, 14.6, 14.6), (432, 14.9, 14.9, .5), (408, 15.6, 15.6, 1.4), (391, 17.7, 17.6, 3), (380, 20.4, 20, 4.8), (371.5, 24.2, 22.5, 7)]
prong = [(391.3, 361, 361.5, 359.5, 24.5, 387.5, 341.8), (386, 351, 349, 349.5, 24, 381, 339.4), (377, 341.5, 339.5, 338, 22, 372.5, 334.6),
         (366, 331, 334, 323, 19, 363.5, 325), (358.5, 317.5, 332.5, 309, 16, 359.4, 316.5), (355.3, 302, 335, 295, 13, 356.6, 302), (354.3, 288, 341.5, 284, 8, 354, 288)]
V, F = fork_rows(prong, 394, (356.2, 274.5), lower, 342)
tone = {'end': 'Wood dark', 'side': ['Pale wood'] * 10, 'prong': ['Pale wood shade', 'Pale wood', 'Pale wood', 'Pale wood', 'Pale wood shade', 'Wood', 'Wood']}
it.part('fork', V, [(f, tone[m] if m == 'end' else tone[m[0]][m[1]]) for f, m in F])


rot = Quaternion((.35, .8, .5), .7); g = random.Random(5)
bm = bmesh.new(); bmesh.ops.create_icosphere(bm, subdivisions=3, radius=1)
P = [rot @ v.co for v in bm.verts]
P = [(p + Vector([g.uniform(-.03, .03) for _ in range(3)])).normalized() for p in P]
def tone_of(f):
    c = sum((P[v.index] for v in f.verts), Vector()).normalized()
    if min((c - Vector((-.36, s * .72, -.58))).length for s in (1, -1)) < .30: return 'Pearl light'
    return 'Pearl shade' if c.z > .52 else 'Pearl'
R = 37
it.part('pearl', [(394 + p.x * R, p.y * R, 305.6 + p.z * R) for p in P], [(tuple(v.index for v in f.verts), tone_of(f)) for f in bm.faces])
bm.free()
L, LS = 'Leather', 'Leather seam'
rows = [(466.6, 15, L), (467.4, 16.6, L), (478, 16.6, LS), (478.6, 15.2, L)]
rows += wrap(479, 652, 15.3, [499, 529, 570, 596, 622], seed=11)[1:-1]
rows += [(650, 15.1, LS), (653, 14.6, LS), (656, 16.4, L), (680, 17, L), (692, 16.3, L), (697.5, 15.6, LS), (699, 16.5, L), (711, 16.5, LS), (711.4, 14.4, 'Pale wood'),
         (880, 15, 'Pale wood'), (1057.6, 14.5, 'Brass groove'), (1058, 16.2, 'Brass light'), (1060, 17.2, 'Brass'), (1078, 17.2, 'Brass'), (1087, 12.5, 'Brass groove')]
it.lathe('shaft', rows, cap='Brass groove')
it.save()
