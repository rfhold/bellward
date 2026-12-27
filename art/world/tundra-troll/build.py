"""Frozen basalt spires over the great cave."""
import pathlib, sys
root = pathlib.Path(__file__).resolve().parents[1]
sys.path[:0] = [str(root / d) for d in ('_kit', 'tundra-parts')]
from frost import mouth

mouth(True)
