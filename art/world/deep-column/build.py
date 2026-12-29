"""A broken column of the old hall and one of its drums."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

t = Thing('deep-column', colors)
def drum(x, y, z, r, h, m): return Solid.loft([ring(x, y, z, r, 10), ring(x, y, z+h, r, 10)], m, cap0=m, cap1='Chip')
t.add('full/column', [stone(0, 0, -.1, 1.15, 1.15, .32, 'Lime')]+[drum(R.uniform(-.03, .03), 0, .22+.62*i, .42, .6, ('Ash', 'Mist', 'Flint', 'Ash')[i]) for i in range(4)]+[lump(R, (.38, .36, .22), 9, 'Chip').moved(.05, 0, 2.72)])
t.add('full/drum', [drum(0, 0, 0, .4, .62, 'Mist').turned(Matrix.Rotation(rad(90), 4, 'Y')).turned(Matrix.Rotation(rad(35), 4, 'Z')).moved(.85, -.55, .36), rock(.2, .18, .14).moved(-.8, -.5, .05), rock(.16, .14, .12).moved(-.62, .6, .04)])
t.save()
