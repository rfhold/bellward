"""M03: rebuild GLB and blend. Shape in _groups/boots/items.py, builder in _groups/boots/boots.py."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/boots'))
from boots import boot
from items import BOOTS
boot('M03', BOOTS['M03'])
