"""S11. Rim and sigil are in _groups/magic/isle_tablets.py and isle_circles.txt, geometry in magic.py."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/magic'))
from isle_tablets import tablet
tablet('S11')
