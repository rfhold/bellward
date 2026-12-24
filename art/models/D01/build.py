"""D01 Bronze arrow: icon measurements in pixels."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/bows"))
from arrows import build

build('D01', 'Bronze',
      head=[(5.6, 16.5, 2.8, 14.5, 1.75, 12.5, 2.7), (10.7, 34, 5.0, 28.6, 2.2, 24.6, 4.3), (4.3, 29.0, 2.7, 30.0, 2.5, 30.0, 3.7)],
      socket=[(3.2, 32.5), (3.05, 38.6), (3.35, 39.4), (3.35, 40.9), (2.9, 42)],
      vane=(89.8, 98.2, 124, 131.6, 11.9),
      colors=dict(head=(207, 160, 108), lip=(224, 184, 134), shaft=(176, 131, 97), vane=(178, 136, 92), barb=(204, 160, 110)))
