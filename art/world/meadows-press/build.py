"""A hand screw for crushing comb, with a collection crock and wax in a pan."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *

t = Thing('meadows-press', {
    'Oak': (129, 84, 52), 'Ash': (175, 118, 67), 'End': (201, 155, 96),
    'Iron': (65, 66, 63), 'Jar': (113, 136, 123), 'Clay': (168, 88, 56),
    'Shadow': (76, 51, 38), 'Honey': (216, 126, 30), 'Wax': (243, 186, 68)})
parts, jars = [], []
for s in (-1,1):
    parts.append(beam((s*.61,-.58,.064),(s*.61,.58,.064),.18,.18,'Oak',end='End'))
    parts.append(Solid.box((.16,.19,1.81),'Oak',(s*.61,0,.09)))
    for z in (.44,1.66):
        parts.append(Solid.box((.185,.215,.083),'Iron',(s*.61,0,z)))
for z in (.48,1.73):
    parts.append(beam((-.81,0,z),(.81,0,z),.54 if z<1 else .26,.18,'Ash',end='End'))
parts.append(tube([(0,0,1.05),(0,0,2.17)], [.083,.083], 'Iron', 8))
parts.append(beam((-.56,-.35,2.08),(.56,.35,2.08),.083,.084,'Oak'))
parts.append(tube([(0,0,1.07),(0,0,1.2)], [.335,.335], 'Ash', 12))
parts.append(tube([(0,0,.564),(0,0,1.074)], [.359,.36], 'Shadow', 12))
for i in range(12):
    a = i*math.tau/12
    parts.append(Solid.box((.064,.176,.51),'Oak' if i%3 else 'Ash')
                 .turned(Matrix.Rotation(a,3,'Z')).moved(ring(a,.366,.57)))
for z in (.61,.942):
    parts.append(tube([(0,0,z),(0,0,z+.076)], [.416,.416], 'Iron', 12))
parts.append(beam((0,-.29,.58),(0,-.66,.5),.13,.057,'Ash'))
for x, y, h, mat in ((0,-.69,.416,'Jar'),(.99,-.38,.55,'Clay'),(1.17,.21,.23,'Jar')):
    jars.append(tube([(x,y,z*h) for z in (-.14,.56,.86,.94,1)],
                     [.17,.259,.195,.222,.22],mat,10))
    jars.append(tube([(x,y,h-.015),(x,y,h+.008)], [.174,.177],'Shadow',10,cap='Honey'))
    if h < .3:
        for k in range(5):
            p = ring(k*2.4,.1,h+.015)+vec(x,y,0)
            jars.append(tube([p,p+UP*(.05+.02*k)],[.068,.068],'Wax'))
t.add('full/press', parts)
t.add('full/crocks', jars)
t.save()
