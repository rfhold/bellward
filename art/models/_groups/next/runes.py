"""R06 and R07: the magic group's stone generator with new contours. Points are measured on the approved picture at 760 px."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'magic'))
import magic
from magic import NAMES, STONE, GLYPH, COL
U = 8.67
u = lambda P: [(x/U, z/U) for x, z in P]
both = lambda P: P + [(768-x, z) for x, z in P[::-1] if x != 384]
outer = [(380,42),(460,50),(535,82),(600,140),(650,215),(685,300),(703,400),(709,520),(707,610),(685,665),(650,695),(590,710),(470,716),(380,719),(280,716),(170,710),(110,690),(72,650),(54,590),(50,500),(58,390),(78,290),(115,205),(165,135),(230,82),(305,50)]
face = [(385,90),(460,102),(525,133),(580,180),(620,235),(645,310),(660,400),(666,500),(662,575),(640,620),(600,645),(540,660),(520,668),(440,677),(340,677),(250,668),(200,648),(165,642),(130,620),(105,590),(93,550),(93,440),(105,350),(130,260),(175,185),(230,130),(300,100)]
bolt = [(470,153),(398,344),(543,333),(480,425),(420,500),(350,575),(270,647),(357,430),(223,437),(285,342),(340,268),(400,208)]
shield = both([(384,182),(420,225),(465,262),(515,281),(558,285),(553,360),(535,430),(500,505),(450,575),(384,637)])
field = both([(384,253),(430,293),(470,315),(511,328),(500,395),(475,460),(435,525),(384,577)])
COL.update({'Glyph storm': (104,172,224), 'Glyph ward': (244,208,120), 'Glyph ward deep': (224,184,97)})
NAMES.update(R06='Storm rune', R07='Ward rune')
for t in ('R06', 'R07'): STONE[t] = (u(outer), u(face))
GLYPH['R06'] = {'Glyph bolt': (u(bolt), 'Glyph storm', 1.5, .5)}
GLYPH['R07'] = {'Glyph shield': (u(shield), 'Glyph ward', 1.6, .5, [u(field)]), 'Shield field': (u(field), 'Glyph ward deep', .7, .2)}
def rune(tag): magic.stone(tag)
