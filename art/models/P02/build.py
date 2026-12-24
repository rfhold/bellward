"""P02 iron band: plain, broad facets, a facet edge at the top centre."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/jewelry"))
from rings import *

I = Item('P02', 'P02 Iron band')
iron, side, bore = I.mat('Iron', (150, 142, 144)), I.mat('Iron edge', (120, 113, 116)), I.mat('Iron bore', (102, 95, 98))
band(I, iron, side, bore, [(0, 3.5), (180, 3.4)], [(0, 12.75), (180, 12.6)], cham=.65, lit=I.mat('Iron rim', (172, 164, 166)))
I.save()
