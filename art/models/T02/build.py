"""T02. Profile and geometry are in _groups/magic/potion.py."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/magic'))
from potion import potion
potion('T02')
