"""A reed cutter's house on piles, with lap siding and bound thatch."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *
import hand as H

r = random.Random(812)
t = Thing('swamp-hut', {
    'Peat': (57, 49, 43), 'Oak': (100, 74, 53), 'Ash': (127, 96, 68),
    'Cedar': (145, 105, 71), 'Sap': (172, 134, 86), 'Cord': (183, 149, 95),
    'Lake': (52, 95, 94), 'Edge': (75, 124, 112), 'Pitch': (34, 35, 32),
    'Rush': (159, 128, 74), 'Gold': (176, 144, 84), 'Dry': (192, 156, 96),
    'Rain': (124, 104, 63), 'Soot': (79, 72, 62), 'glow coal': (234, 159, 72)})

frame, wall, porch, roof = [], [], [], []
for x in (-2, 0, 2):
    for y in (-2, 0, 1.6):
        frame.append(tube([(x, y, -2.4), (x, y, .93)], [.17, .127], 'Oak', 8))
    frame.append(beam((x, -2.27, .84), (x, 1.85, .84), .21, .23, 'Peat'))
    for s in (-1, 1):
        if abs(x+s) < 2:
            frame.append(beam((x, -2, .15), (x+s*.78, -2, .87), .14, .15, 'Oak'))
for i in range(16):
    y = -2.24 + i*.26
    frame.append(beam((-2.32, y, 1), (2.3, y, 1), .255, .13, r.choice(('Ash','Oak','Cedar'))))
wall.append(Solid.box((4, 2.96, 2.07), 'Peat', (0, .16, 1.05)))
for i in range(9):
    z = 1.07 + i*.228
    for side in (-1, 1):
        wall.append(Solid.box((4.04, .095, .221), r.choice(('Cedar','Ash','Oak')), (0, .16+side*1.5, z)))
        wall.append(Solid.box((.094, 3.04, .219), r.choice(('Cedar','Ash','Oak')), (side*2.016, .16, z)))
for side in (-1, 1):
    for y in (-1.37, 1.7, -2.12):
        x = side*2
        frame.append(tube([(x,y,1), (x,y,3.17)], [.103,.082], 'Peat', 7))
        for z in (1.15, 2.86):
            frame.append(tube([(x,y,z), (x,y,z+.107)], [.113,.11], 'Cord', 8))
    porch.append(beam((side*.5,-2.2,1), (side*.5,-2.84,-.08), .114,.1,'Oak'))
for i in range(5):
    porch.append(beam((-.65,-2.82+i*.125,.11+i*.2), (.65,-2.82+i*.125,.11+i*.2), .2,.096,'Sap'))
for i in range(6):
    porch.append(Solid.box((.162,.095,1.85), 'Lake' if i%3 else 'Edge', ((i-2.5)*.17,-1.43,1.07)))
for z in (1.28, 2.62, 2.98):
    porch.append(beam((-.59,-1.51,z),(.59,-1.51,z),.1,.11,'Oak'))
porch.append(beam((-.49,-1.51,1.31),(.49,-1.51,2.6),.09,.1,'Oak'))
for x in (-1.27,1.27):
    porch.append(Solid.box((.8,.09,.73),'Pitch',(x,-1.45,1.85)))
    for dx in (-.23,0,.23):
        porch.append(Solid.box((.17,.04,.49),'glow coal',(x+dx,-1.51,1.99)))
    for z in (1.85,2.6):
        porch.append(beam((x-.49,-1.53,z),(x+.49,-1.53,z),.19,.11,'Lake'))

# Overlapping courses narrow towards the short ridge of the hip roof.
def course(k, lift):
    w, d = 2.72-1.41*k, 2.28*(1-k)
    return [vec(s*w, .025+u*d, 2.88 + 1.89*k + lift)
            for s,u in ((-1,-1),(1,-1),(1,1),(-1,1))]

low, top = course(0, .03), course(.985, .03)
roof.append(Solid.loft([course(.01, -.06), course(.98, -.04)], 'Rain'))
for i in range(4):
    a, b = low[i], low[(i+1) % 4]
    roof += H.thatch(r, (a, b, top[i], top[(i+1) % 4]), 4, 'Rush', 'Gold', .23, .42)
    roof.append(H.ridge(r, a.lerp(top[i], .0)+UP*.1, top[i]+UP*.14, .13, 'Dry', .5))
for x in (-1.16,0,1.16):
    for s in (-1,1):
        roof.append(beam((x,.025+s*2.3,3.24),(x,.025,5.07),.08,.09,'Oak'))
roof.append(H.ridge(r, (-1.62,.025,4.95), (1.62,.025,4.95), .2, 'Gold', .5))
for x in (-1.18,0,1.18):
    roof.append(Solid.box((.118,.332,.25),'Cord',(x,.025,4.854)))
for node, parts in [('piles',frame),('siding',wall),('porch',porch),('thatch',roof)]:
    t.add('full/'+node, parts)
t.save()
