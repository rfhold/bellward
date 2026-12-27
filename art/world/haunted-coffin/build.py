"""A brass-bound oak coffin on a low stone bier."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "haunted-parts"))
from masonry import *

t = Thing('haunted-coffin', colors)
profile = [(-.33,1.1),(-.57,.53),(-.29,-1.1),(.29,-1.1),(.57,.53),(.33,1.1)]


def shell(rows, mat, cap1=None):
    return Solid.loft([[vec(x*r,y*r,z) for x,y in profile] for r,z in rows], mat, cap1=cap1)


t.add('full/bier', [stone(0,0,-.13,1.48,2.74,.42,'Flint'),
                    stone(0,0,.29,1.61,2.89,.17,'Mist')])
base = [shell([(.87,.46),(1,.99),(.87,.99),(.77,.53)], 'Oak', cap1='Shade'),
        shell([(.93,.46),(.94,.54)], 'Bronze')]
for s in (-1,1):
    for y in (-.67,.27):
        x = s*(.44+.17*y)
        base.append(beam((x-s*.039,y-.21,.75),(x+s*.039,y+.21,.75),.13,.074,'Gold'))
t.add('full/base', base)
t.add('full/lid', [shell([(1.04,.99),(1.04,1.06)], 'Bronze'),
                   shell([(1.04,1.06),(.82,1.18)], 'Wine'),
                   stone(0,.1,1.18,.089,1.27,.05,'Gold'),
                   stone(0,.4,1.18,.61,.083,.054,'Gold')])
t.save()
