"""F04 unicorn wand: a plain spiral horn in a silver ferrule. Units are mm."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/staves'))
from family import *
PALETTE.update({
    'Horn': ((206, 192, 164), .72), 'Horn light': ((224, 212, 186), .7), 'Horn groove': ((160, 138, 106), .85), 'Horn tip': ((186, 164, 130), .75),
    'Silver': ((158, 156, 152), .62), 'Silver light': ((186, 184, 178), .58), 'Silver dark': ((106, 103, 102), .7),
    'Wand hide': ((106, 84, 68), .9), 'Wand hide seam': ((62, 47, 40), .94), 'Wand hide light': ((126, 102, 82), .9)})
it = Item('F04', 0, 0, .001)
# two strands wind round each other: a lobed section that turns as it rises
N, V, F, STEPS = 12, [], [], 17
HUE = ('Horn groove', 'Horn', 'Horn light', 'Horn light', 'Horn', 'Horn groove')
for i in range(STEPS + 1):
    u = i / STEPS; r = 21.5 * (1 - u) ** .92 + 2.4; turn = 2 * math.pi * 1.7 * u ** .9
    for k in range(N):
        q = 2 * math.pi * k / N + turn; f = (.78, .96, 1.03, 1.05, 1.03, .96)[k % 6]; V.append((r * f * math.sin(q), -r * f * math.cos(q), -60 - 262 * u))
for i in range(STEPS):
    for k in range(N):   # split along the winding, so the strands stay smooth
        a, b, c, d = i * N + k, i * N + (k + 1) % N, i * N + N + (k + 1) % N, i * N + N + k; F += [((a, b, d), HUE[k % 6]), ((b, c, d), HUE[k % 6])]
V.append((0, 0, -336)); e = STEPS * N
F += [((e + k, e + (k + 1) % N, len(V) - 1), 'Horn') for k in range(N)] + [(tuple(range(N)), 'Horn groove')]
it.part('Horn', V, F)
it.lathe('Ferrule', [(-40, 21, 'Silver dark'), (-41, 27.5, 'Silver light'), (-47, 28.5, 'Silver'), (-52, 26, 'Silver dark'), (-55, 25.5, 'Silver'), (-76, 25, 'Silver dark'), (-79, 27.5, 'Silver light'), (-85, 26.5, 'Silver'), (-88, 20, 'Silver dark')], 10, cap='Silver dark')
it.lathe('Grip', wrap(-46, 80, 22, [-26, -4, 20, 42, 63], ('Wand hide', 'Wand hide seam', 'Wand hide light'), 4.4, 1.6, 4), 10, cap='Wand hide seam')
it.lathe('Cap', [(76, 22.5, 'Silver dark'), (78, 26, 'Silver light'), (84, 26.5, 'Silver'), (102, 23, 'Silver light'), (110, 14, 'Silver')], 10, cap='Silver')
it.save()
