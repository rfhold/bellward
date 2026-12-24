import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/materials'))
from gems import brilliant
brilliant('W02', 'Diamond', crown=[(194,195,199), (184,188,195), (192,195,202)], pavilion=[(222,223,226), (220,223,230), (204,206,210)],
          table=(184,188,195), line=(238,239,242), low_line=(255,255,255))
