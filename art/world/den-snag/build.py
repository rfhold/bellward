"""The hollow under the roots of a fallen tree, as it looks in the snow."""
import pathlib, sys
here = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(here / 'wild-parts'))
import wild
wild.colors.update({'Moss': (232, 239, 244), 'Clod': (190, 208, 224), 'Soil': (104, 92, 88)})
exec(compile((here / 'den-root' / 'build.py').read_text().replace("Thing('den-root'", "Thing('den-snag'"), 'den-root', 'exec'))
