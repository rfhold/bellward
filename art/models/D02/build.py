"""D02 Iron arrow: icon measurements in pixels."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/bows"))
from arrows import build

build('D02', 'Iron',
      head=[(5.0, 15.5, 2.5, 13.8, 1.6, 12, 2.5), (9.4, 31.8, 4.3, 27.4, 2.0, 24, 4.0), (3.5, 28.2, 2.3, 29.4, 2.2, 29.4, 3.3)],
      socket=[(2.85, 31.5), (2.75, 36.5), (2.75, 38.4), (2.75, 38.9), (2.65, 39.5)],
      vane=(89.6, 98.6, 124, 131.6, 11.8),
      colors=dict(head=(158, 155, 158), lip=(158, 155, 158), shaft=(152, 115, 100), vane=(126, 76, 80), barb=(152, 99, 99)))
