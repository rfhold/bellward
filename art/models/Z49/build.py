import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/goods'))
from shapes import Goods

coin = Goods('Z49', 'Old World Coin')
light, gold, dark = coin.shades('Gold', (226, 158, 52), (1.35, 1, .62), .45)


def ring(radius, height, sides=20):
    return [(radius * math.cos(math.tau * i / sides),
             radius * math.sin(math.tau * i / sides), height) for i in range(sides)]


profile = [(.09, 0), (.1, .005), (.1, .017), (.094, .023), (.084, .023), (.079, .017)]
coin.loft([ring(r, h) for r, h in profile],
          lambda i, j: [dark, gold if j % 2 else dark, light, gold, dark][i], (dark, gold))
star = [ring(.07 if i % 2 == 0 else .024, .016, 8)[i] for i in range(8)]
coin.loft([star, [(0, 0, .038)]], lambda i, j: light if j % 2 else dark)
coin.save(.2, 0)
