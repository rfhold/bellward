"""The antidote: potion.py with a profile of its own. A squat, wide-shouldered flask with a long neck, so that its outline differs
from the round ones and from the cone."""
import magic, potion
from shapes import NAMES
NAMES['T04'] = 'Antidote'
potion.SPEC['T04'] = dict(bottom=92, high=.165, squash=.72, cork=8.6, collar=10.2, belt=(9, 80),
   path=[(8.2,19),(8.4,34),(10.2,42),(22,45.5),(33.5,49),(36,54),(35.6,61),(34.4,69),(32.6,78),(30.6,86),(26,92)],
   col={'Glass': (140,146,128), 'Liquid': (104,122,66), 'Liquid surface': (134,150,92)})
