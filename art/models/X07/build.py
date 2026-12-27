"""X07 breath page. Paper and relief come from _groups/next/pages.py, outline and symbol from rare_breath.py."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/"_groups/next"))
import pages, rare_breath
pages.NAMES['X07'] = 'Breath page'; pages.PAPER['X07'] = pages.TAN
pages.TRACE['X07'] = {'sheet': rare_breath.outline(), 'symbol': None}
pages.INK['Ink fire pale'] = (240, 180, 104)
pages.SYMBOL = lambda tag, t: {**{n: (P, 'Ink fire', 9, 5) for n, P in rare_breath.BREATH.items()}, 'Symbol heart': (rare_breath.HEART, 'Ink fire pale', 13, 3)}
pages.page('X07')
