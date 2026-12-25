"""Sample cast: a file of people with a past, to be imported into any town. `python3 tools/town/casts.py` writes data/casts/harbour_folk.json."""
import json, os
from plan import ROOT
from people import look, P, T, X, M, W_, ANY
cast = dict(id='harbour_folk', name='Harbour folk', about='Three households from a fishing town that no longer has a harbour. They brought the grudges along.', households=[
 dict(name='Seabright', funds=6400, people=[
  P('Hester', 'Seabright', 'she', 'elder', 3, ['outdoorsy', 'prickly', 'loyal'], 'Captained a ferry for thirty years. Still gives way to nobody.',
    look('f', .3, 'bun', '#9a9a9a', '#3f6f9a', 'sweater', '#46637f', 'chinos', '#33363d', '#5b3a20', h=.55, w=.55, m=.6, voice=.25, face=(.7, .4, .6, .6, .3, .4)), '', 0, {'fishing': 7, 'repair': 4, 'cooking': 3}, M, ('kind',), ('lazy',), [(60, 5, 'They filled in the harbour. I watched from the bench with my back to it.'), (12, 3, 'Gulliver carried the anchor up three steps. It is a doorstop now. It is the best doorstop.')]),
  P('Gulliver', 'Seabright', 'he', 'adult', 3, ['easygoing', 'handy', 'romantic'], 'Can tie forty knots and has never been on time.',
    look('m', .35, 'waves', '#5b3a20', '#3f6b4f', 'cardigan', '#6d8b6a', 'jeans', '#46637f', '#5b3a20', h=.66, w=.6, m=.6, voice=.3, face=(.6, .5, .6, .5, .5, .4), beard='full_beard'), 'trades', 2, {'repair': 4, 'woodwork': 3, 'music': 2}, ['she', 'they'], ('bold', 'playful'), ('jealous',), [(30, 4, 'Wrote to Oona. Did not post it. Wrote a better one. Did not post that either.')]),
  P('Wick', 'Seabright', 'they', 'child', 4, ['curious', 'geeky'], 'Collects things that used to be boats.', look('f', .4, 'crop', '#5b3a20', '#3f6b4f', 'hoodie', '#d8b46a', 'shorts', '#46637f', '#a34740', voice=.75))],
  ties=[T(0, 1, 58, parent=True), T(1, 2, 76, parent=True), T(0, 2, 70)]),
 dict(name='Brine', funds=11800, people=[
  P('Oona', 'Brine', 'she', 'adult', 6, ['bold', 'creative', 'hot_headed'], 'Paints storms. Occasionally is one.',
    look('f', .72, 'curls', '#7a2e1a', '#6b4a2a', 'blouse', '#a34740', 'skirt', '#33363d', '#1d1512', h=.52, w=.48, voice=.45, face=(.5, .6, .5, .6, .7, .6)), 'studio', 4, {'painting': 6, 'charm': 3}, ANY, ('easygoing', 'outdoorsy'), ('perfectionist',), [(300, 5, 'Left the harbour on the night bus. Gulliver was late, as usual. I did not wait, as usual.'), (2, 3, 'Somebody whistled my tune in the street. Only one person whistles it that badly.')]),
  P('Ferro', 'Brine', 'he', 'teen', 8, ['musical', 'gloomy'], 'Plays the bass because it asks fewer questions.', look('m', .68, 'long', '#1d1512', '#2a1d14', 'hoodie', '#33363d', 'jeans', '#33363d', '#1d1512', h=.6, w=.35, voice=.3), '', 0, {'music': 4})],
  ties=[T(0, 1, 44, parent=True)]),
 dict(name='Pilchard and Pilchard', funds=2300, people=[
  P('Basil', 'Pilchard', 'he', 'young_adult', 12, ['ambitious', 'tidy', 'foodie'], 'One half of a fish stall. The clean half.',
    look('m', .22, 'quiff', '#b9843f', '#7a8a92', 'shirt', '#efe6d6', 'chinos', '#46637f', '#5b3a20', h=.6, w=.4, voice=.5), 'kitchen', 1, {'cooking': 4, 'charm': 2}, ['he', 'they'], ('creative',), ('messy',)),
  P('Basilia', 'Pilchard', 'she', 'young_adult', 12, ['playful', 'messy', 'sociable'], 'The other half. Same day of birth, eleven minutes later, and she mentions it.',
    look('f', .22, 'braids', '#b9843f', '#7a8a92', 'tee', '#c96f4a', 'shorts', '#5a5f8a', '#d8b46a', h=.58, w=.5, voice=.65), 'shopkeeping', 1, {'charm': 4, 'humour': 3}, ANY, ('musical',), ('shy',))],
  ties=[T(0, 1, 38)]),
], ties=[
 X('gulliver', 'oona', 12, 34, 'ex', feels=['close'], felt=['hurt'], note='He was late for the bus. Twelve years ago.'),
 X('hester', 'oona', -40, felt=['furious'], note='She sold the boat.'), X('basil', 'hester', 22), X('basilia', 'wick', 40), X('ferro', 'wick', 26), X('basilia', 'oona', 44),
 X('hester', 'Walter Tully', 30, note='Letters for thirty years, mostly about hedges.'),
], news=['Three households from the old harbour have come to Alderwick. One of them brought an anchor.'])
def j(x): return json.dumps(x, ensure_ascii=False)
out = '[{' + ',\n'.join(f'"{k}": {j(cast[k])}' for k in ('id', 'name', 'about', 'news')) + ',\n"ties": [\n' + ',\n'.join('  ' + j(t) for t in cast['ties']) + '],\n"households": [\n' + ',\n'.join(' {"name": ' + j(h['name']) + f', "funds": {h["funds"]}, "people": [\n' + ',\n'.join('   ' + j(p) for p in h['people']) + '],\n  "ties": ' + j(h['ties']) + '}' for h in cast['households']) + ']}]\n'
open(os.path.join(ROOT, 'data/casts/harbour_folk.json'), 'w').write(out)
