"""X02. Geometry is in _groups/next/pages.py."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/"_groups/next"))
from pages import page
page('X02')
