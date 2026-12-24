"""D05 Adamant arrow: icon measurements in pixels."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/bows"))
from arrows import build

build('D05', 'Adamant',
      head=[(5.7, 16.5, 2.8, 14.8, 1.8, 13, 2.8), (11.2, 33.9, 5.3, 29.4, 2.6, 26.3, 4.6), (6.2, 31.8, 3.6, 32.4, 2.8, 32, 4.0), (4.4, 34.6, 2.9, 35.2, 2.6, 35.2, 3.7)],
      socket=[(3.15, 39.5), (2.8, 41.4), (3.1, 42.1), (3.1, 43.9), (2.75, 45.2)],
      vane=(90.8, 100.2, 125.3, 132.4, 11.9), end=134.8,
      colors=dict(head=(177, 145, 177), lip=(190, 161, 191), shaft=(160, 140, 160), vane=(133, 102, 128), barb=(157, 125, 151)))
