"""Stilltown: the beam over the jetty with two lamps, and the winch for the ferry's rope."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'still-parts'))
from still import *

t = Thing('still-winch', colors)
frame, moss = [], []
for s in (-1, 1):
    frame.append(post((s*1.72, 0, -1.2), (s*1.72, 0, 3.75), .19))
    frame.append(beam((s*1.66, 0, 2.5), (s*.95, 0, 3.4), .15, .17, 'Ash'))
    frame += bind(s*1.72, 0, 3.1, .24)
frame.append(beam((-2.35, 0, 3.62), (2.4, 0, 3.5), .32, .34, 'Oak'))
lamps = lamp(-.6, 0, 3.42)+lamp(.65, 0, 3.4)
for x in (-2.1, -1.2, .1, 1.3, 2.1): moss += beard(x, -.16, 3.42, 3, .55)
for x in (-1.5, .4, 1.8): moss.append(lump(R, (.5, .3, .13), 8, 'Moss').moved(x, 0, 3.8))
winch = [beam((x, -.42, .1), (x, -.42, 1.0), .14, .5, 'Oak', up=(0, 1, 0)) for x in (.85, 1.5)]
winch.append(tube([(.78, -.42, .78), (1.58, -.42, .78)], [.07, .07], 'Iron', 6))
winch += [tube([(.95+i*.09, -.42, .78), (1.035+i*.09, -.42, .78)], [.25, .25], 'Rope', 9) for i in range(5)]
winch += [beam((1.62, -.42, .78), (1.62, -.42, 1.2), .06, .08, 'Iron', up=(0, 1, 0)), tube([(1.6, -.42, 1.2), (1.86, -.42, 1.2)], [.045, .045], 'Sap', 5)]
for n, parts in (('frame', frame), ('lamps', lamps), ('moss', moss), ('winch', winch)): t.add('full/'+n, parts)
t.save()
