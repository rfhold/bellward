"""D03 Steel arrow: icon measurements in pixels."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/bows"))
from arrows import build

build('D03', 'Steel',
      head=[(5.6, 12.5, 2.8, 12.5, 1.8, 12.5, 2.7), (9.6, 22, 4.8, 22.6, 2.5, 22.6, 4.0), (10.4, 26, 5.0, 26.4, 2.6, 26.8, 4.5), (9.5, 29.4, 4.7, 29.8, 2.6, 30.2, 4.2)],
      socket=[(3.0, 43.5), (2.75, 45), (3.0, 45.7), (3.0, 47.4), (2.7, 48.8)],
      vane=(90.6, 99.8, 125, 132.4, 11.9), end=135, neck=True,
      colors=dict(head=(202, 198, 200), lip=(218, 214, 214), shaft=(194, 170, 153), vane=(167, 159, 155), barb=(192, 184, 178)))
