"""I28 Steel chisel."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/tools'))
from tools import *
chisel('I28', 'Steel')
