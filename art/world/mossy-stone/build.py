"""Gray stone under a thick green cushion of moss."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *
t = Thing('mossy-stone', {'Mossy stone': (122, 120, 120), 'Mossy stone light': (146, 142, 138), 'Mossy stone dark': (90, 89, 94), 'Moss': (88, 110, 62), 'Moss light': (110, 130, 74), 'Moss dark': (64, 84, 54)})
gray = lambda s, n: s.painted(shade(random.Random(n), ('Mossy stone dark', 'Mossy stone', 'Mossy stone light'), .5))
green = lambda s, n: s.painted(shade(random.Random(n), ('Moss dark', 'Moss', 'Moss light'), .5))
body = lump(random.Random(81), (.78, .60, .62), 16).moved(0, 0, .16); small = lump(random.Random(84), (.34, .30, .28), 11).moved(.34, -.20, .05)
stones = [gray(s.clip(-UP, .07, 'rock'), i) for i, s in enumerate((body, small))]
t.add('full/stone', stones); t.add('picked/stone', stones)
c = vec(0, 0, .16); coat = body.turned(Matrix.Translation(c) @ Matrix.Scale(1.10, 4) @ Matrix.Translation(-c))
for n, d in ((vec(.25, .3, -1), -.24), (vec(-.5, -.35, -1), -.13), (vec(.55, -.5, -1), -.20)): coat = coat.clip(n.normalized(), d, 'rock')
humps = [coat] + [lump(random.Random(90 + i), s, k).moved(p) for i, (p, s, k) in enumerate((((-.10, .07, .45), (.44, .38, .20), 12), ((.17, -.05, .41), (.34, .32, .18), 11), ((-.14, -.17, .34), (.32, .22, .22), 11), ((.34, -.18, .17), (.22, .19, .12), 9)))]
t.add('full/moss', [green(h, 5 + i) for i, h in enumerate(humps)])
t.add('picked/moss', [green(lump(random.Random(100 + i), s, 7).moved(p), i) for i, (p, s) in enumerate((((-.30, .20, .20), (.14, .12, .12)), ((.30, .16, .14), (.12, .12, .10)), ((.42, -.27, .11), (.09, .08, .06))))])
t.save()
