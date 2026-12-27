"""T04. Profile is in _groups/magic/isle_potion.py, geometry in potion.py."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/magic'))
import isle_potion
isle_potion.potion.potion('T04')
