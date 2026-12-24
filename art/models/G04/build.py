"""G04. Geometry is in _groups/next/travel.py."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/"_groups/next"))
from travel import travel
travel('G04')
