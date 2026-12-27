"""Peat slumped into a limestone fault. Roots hold up the broken sod."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *

t = Thing('swamp-sinkhole', {
    'Fault': (62, 61, 55), 'Shale': (91, 88, 76), 'Stone': (113,107,90),
    'Clay': (101, 76, 57), 'Mud': (75, 60, 46), 'Moss': (105,117,60),
    'Grass': (128,135,74), 'Sod': (77,93,51), 'Root': (111,81,55),
    'Pith': (160,128,88), 'Dark': (36,36,33), 'Deep': (16,18,21)})
r = random.Random(452)
bank, roots, ferns, throat = [], [], [], []

def ledge(x,y,b,w,d,h,top=False):
    stone = Solid.box((w,d,h), 'Sod' if top else r.choice(('Shale','Stone','Fault','Clay')), (0,0,0))
    for s in (-1,1):
        for u in (-1,1):
            n = vec(s,u,r.uniform(-.4,.4))
            stone = stone.clip(n,stone.reach(n)-min(w,d)*r.uniform(.15,.4),'Moss' if top else 'Fault')
        for n in [vec(s,.15,1),vec(.14,s,1)]:
            stone = stone.clip(n,stone.reach(n)-h*r.uniform(.18,.52),'Grass' if top else 'Shale')
    if top:
        stone = stone.painted(lambda p,m: 'Moss' if min(v.z for v in p)>.98*h else m)
    stone = stone.turned(Matrix.Rotation(r.uniform(-.13,.13),3,'Z'))
    bank.append(stone.moved(x,y,b))

throat.append(Solid.box((4,.66,3.65),'Deep',(0,2.83,-.15)))
for i,m in enumerate(('Mud','Fault','Dark','Deep')):
    y = .4+i*.61
    throat.append(Solid.box((3.8,.615,.24-i*.027),m,(0,y,-.14)))
    for s in (-1,1):
        throat.append(Solid.box((.88,.62,3.48),m,(s*2.28,y,-.14)))
for s in (-1,1):
    for x,y,w,d,n in [(3.25,1.33,2.76,4.05,4),(5.18,1.74,2.85,3.62,3),
                      (4.66,-.94,2.78,2.6,2),(3.94,-2.77,2.28,2.36,1),
                      (6.58,.69,2.15,3.55,1)]:
        b = -.17
        for i in range(n):
            h = r.uniform(.83,1.18) if n!=4 else .963
            ledge(s*x,y+i*.09,b,w-i*.07,d-i*.2,h)
            b += h-.052
        ledge(s*x,y+i*.09,b-.09,w-i*.07,d-i*.18,.38,True)
    for j in range(3):
        x = s*(2.18+j*.53)
        roots.append(tube([(x+s*.51,.55,4.09),(x,-.56,3.52),(x+s*r.uniform(.06,.53),-.87,2.2),
                           (x+s*.36,-1.06,.79),(x+s*1.17,-2.64,-.11)],
                          [.16,.24,.155,.135,.079],'Root',6))
    for j in range(3):
        x = s*r.uniform(3.1,4.8)
        y = r.uniform(-4.4,-3.75)
        bank.append(lump(r,(1.12,.94,.86),9,'Stone').moved(x,y,.09))
    for x,y,z in [(3.9,-3.34,.96),(4.6,-1.71,1.81),(5.58,1,2.68),(2.95,-.1,3.72)]:
        for i in range(9):
            a = i*2.4
            ferns.append(leaf((s*x,y,z),ring(a,1,r.uniform(.55,1.9)),UP,
                              r.uniform(.66,1.12),.21,('Sod','Grass'),droop=.47))
ledge(0,1.42,3.12,6.99,3.72,1.02)
ledge(-.41,1.64,4.02,5.68,3.28,.51,True)
for x,y,w,h in [(-2,1.3,2.8,1.4),(-.42,1.84,2.4,1.07),(1.37,2,1.8,.88),
                (2.78,1.26,1.65,1.17),(-1.06,.13,1.23,.75)]:
    bank.append(lump(r,(w,w*.75,h),16).painted(shade(r,('Mud','Sod','Moss'))).moved(x,y,4.31))
    for i in range(8):
        a = i*2.4
        ferns.append(leaf((x,y,4.26+h*.26),ring(a,1,r.uniform(.66,1.23)),UP,
                          r.uniform(.72,1.18),.185,('Sod','Grass'),droop=.28))
for i in range(12):
    x = r.uniform(-2.59,2.59)
    roots.append(tube([(x,.28,4.29),(x+.12,-.44,3.96),(x-.1,-.56,3.53),
                       (x,-.52,r.uniform(3.08,3.37))],[.113,.084,.064,.017],'Mud',5))
t.add('full/hollow',throat)
t.add('full/banks',bank)
t.add('full/roots',roots)
t.add('full/ferns',ferns)
t.save()
