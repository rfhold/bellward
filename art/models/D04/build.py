"""D04 Mithril arrow: icon measurements in pixels."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/bows"))
from arrows import build

build('D04', 'Mithril',
      head=[(5.6, 16, 2.8, 14.3, 1.75, 12.5, 2.7), (11.7, 33.4, 5.6, 28.6, 2.2, 25, 4.2), (4.9, 28.4, 3.0, 29.6, 2.6, 30, 3.8), (3.5, 31.6, 2.5, 32.6, 2.5, 33, 3.4)],
      socket=[(3.0, 36.5), (2.85, 38.6), (3.1, 39.3), (3.1, 41.2), (2.75, 42.4)],
      vane=(89.8, 99, 124, 131.8, 12.0),
      colors=dict(head=(178, 191, 162), lip=(196, 206, 178), shaft=(164, 175, 144), vane=(137, 150, 116), barb=(160, 173, 137)))
