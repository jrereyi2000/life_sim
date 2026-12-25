"""Who lives in Alderwick: ten households, their histories and what is unresolved between them."""
import json, os
from plan import ROOT
def look(body, skin, hair, hc, eyes, top, tc, bottom, bc, shoes, h=.5, w=.5, m=.5, voice=.5, face=(.5, .5, .5, .5, .5, .5), **more):
    a = dict(body=body, skin=skin, height=h, weight=w, muscle=m, hair=hair, hair_color=hc, eyes=eyes, face=dict(zip(('jaw', 'cheeks', 'nose', 'brow', 'lips', 'eye_size'), face)),
             top=top, top_color=tc, bottom=bottom, bottom_color=bc, shoes_color=shoes, voice=voice)
    a.update(more); return a
def P(first, last, pro, stage, age, traits, about, app, career='', rank=0, skills=None, likes=None, ons=(), offs=(), diary=()):
    p = dict(key=first.lower(), first=first, last=last, pronoun=pro, stage=stage, age=age, about=about, traits=traits, appearance=app)
    if skills: p['skills'] = skills
    if career: p['career'] = career; p['rank'] = rank
    if likes: p['likes'] = likes
    if ons: p['turn_ons'] = list(ons)
    if offs: p['turn_offs'] = list(offs)
    if diary: p['diary'] = [list(e) for e in diary]
    return p
def T(a, b, f, r=0, bond=None, parent=False):
    t = {'between': [a, b], 'friend': f}
    if r: t['romance'] = r
    if bond: t['bond'] = bond
    if parent: t['parent'] = True
    return t
def X(a, b, f, r=0, bond=None, parent=False, feels=(), felt=(), note=''):
    t = T(a, b, f, r, bond, parent)
    if feels: t['feels'] = list(feels)
    if felt: t['felt'] = list(felt)
    if note: t['note'] = note
    return t
M, W_, ANY = ['he', 'they'], ['she', 'they'], ['she', 'he', 'they']

first = json.load(open(os.path.join(ROOT, 'data/worlds/first_house.json')))['households'][0]
tully = dict(first, lot='maple_cottage')
for p in tully['people']: p['key'] = p['first'].lower()
tully['people'][0]['diary'] = [[3, 3, 'Lorcan from the evening shift moved my good ladle again. It is a small ladle. It is a big feeling.'], [1, 2, 'Mum rang to ask whether I am eating. I run the coffee counter of a café.']]

households = [
 tully,
 dict(name='Marchetti', lot='narrow_house', funds=640, people=[
  P('Ines', 'Marchetti', 'she', 'young_adult', 14, ['kind', 'forgetful', 'family_minded'], 'Two children, one wage, no spare minute. Laughs like a door opening.',
    look('f', .55, 'ponytail', '#1d1512', '#2a1d14', 'tee', '#d8b46a', 'jeans', '#46637f', '#efe6d6', h=.42, w=.44, voice=.6, face=(.35, .6, .5, .4, .7, .7)), 'shopkeeping', 1, {'charm': 2, 'parenting': 3, 'cooking': 1}, M, ('playful', 'handy'), ('messy',),
    [(40, 5, 'Jonah left on a Tuesday. He took the guitar and left the amplifier. I sold the amplifier.'), (2, 2, 'Tilda told her class that I am a spy. I have decided not to correct this.')]),
  P('Tilda', 'Marchetti', 'she', 'child', 4, ['bold', 'curious'], 'Will climb it, whatever it is.', look('f', .5, 'braids', '#3a2417', '#4a2f1b', 'sweater', '#c96f4a', 'leggings', '#6d8b6a', '#a34740', voice=.8), diary=[(1, 1, 'I found a snail and it is the mayor now.')]),
  P('Nico', 'Marchetti', 'he', 'toddler', 1.5, ['cheerful'], 'Knows eleven words. Nine are "no".', look('m', .5, 'curls', '#3a2417', '#4a2f1b', 'tee', '#7fa6a1', 'shorts', '#5a5f8a', '#efe6d6', voice=.9))],
  ties=[T(0, 1, 78, parent=True), T(0, 2, 80, parent=True), T(1, 2, 55)]),
 dict(name='Vance-Linden', lot='tall_house', funds=14800, people=[
  P('Tobias', 'Linden', 'he', 'adult', 11, ['kind', 'perfectionist', 'early_bird'], 'Irons his scrubs. Remembers every patient and none of the birthdays.',
    look('m', .22, 'quiff', '#8a5a2b', '#3f6f9a', 'shirt', '#7fa6a1', 'chinos', '#33363d', '#3a2417', h=.62, w=.42, voice=.35, face=(.6, .4, .5, .5, .4, .5)), 'medicine', 4, {'logic': 4, 'charm': 2, 'fitness': 1}, M, ('ambitious',), ('messy',), [(5, 2, 'Emil has started practising speeches in the shower. The acoustics are, sadly, excellent.')]),
  P('Emil', 'Vance', 'he', 'adult', 13, ['ambitious', 'sociable', 'vain'], 'Wants to be mayor so badly that he already waves like one.',
    look('m', .72, 'crop', '#1d1512', '#4a2f1b', 'shirt', '#efe6d6', 'chinos', '#46637f', '#1d1512', h=.55, w=.48, m=.5, voice=.3, face=(.7, .5, .5, .6, .5, .5)), 'council', 4, {'charm': 5, 'writing': 2}, M, ('perfectionist',), ('lazy',), [(6, 3, 'Augusta Harcourt called my fountain "a puddle with ambitions". In public. With a microphone.')]),
  P('Saskia', 'Linden', 'she', 'teen', 5, ['prickly', 'musical', 'night_owl'], 'Writes songs about people and denies it.',
    look('f', .3, 'bob', '#7a2e1a', '#3f6b4f', 'hoodie', '#33363d', 'jeans', '#33363d', '#a34740', h=.48, voice=.55), '', 0, {'music': 3, 'writing': 1}, diary=[(2, 2, 'Milo lent me his book. He wrote in the margins. The margins are better than the book.')]),
  P('Bram', 'Vance', 'he', 'child', 2, ['anxious', 'geeky'], 'Has a plan in case of volcano.', look('m', .5, 'curls', '#1d1512', '#4a2f1b', 'sweater', '#5a5f8a', 'chinos', '#8a4f6d', '#46637f', voice=.85), diary=[(1, 1, 'Two dads means two people telling you to wear a scarf.')])],
  ties=[T(0, 1, 66, 60, 'married'), T(0, 2, 48, parent=True), T(1, 2, 34, parent=True), T(0, 3, 60, parent=True), T(1, 3, 62, parent=True), T(2, 3, 30)]),
 dict(name='Tully', lot='bungalow', funds=9200, people=[
  P('Odile', 'Tully', 'she', 'elder', 3, ['green_fingered', 'bold', 'family_minded'], 'Taught half the town to read and has opinions on what they did with it.',
    look('f', .25, 'bun', '#9a9a9a', '#3f6f9a', 'cardigan', '#8a4f6d', 'skirt', '#33363d', '#3a2417', h=.4, w=.55, voice=.5, face=(.4, .6, .5, .4, .4, .5)), '', 0, {'gardening': 6, 'writing': 5, 'cooking': 4, 'parenting': 5}, M, diary=[(9, 2, 'Marigold asked me how to quiet a class. I told her: whisper. It works on husbands too.')]),
  P('Walter', 'Tully', 'he', 'elder', 6, ['gloomy', 'loyal', 'frugal'], 'Carried the post for forty years and read none of it, officially.',
    look('m', .28, 'crop', '#9a9a9a', '#7a8a92', 'sweater', '#6d8b6a', 'chinos', '#5a3b2a', '#3a2417', h=.52, w=.58, voice=.2, face=(.6, .4, .7, .6, .3, .4)), '', 0, {'fishing': 6, 'repair': 4, 'logic': 3}, W_, diary=[(12, 3, 'Fell out with Augusta over a hedge in the year of the flood. I am still right about the hedge.')])],
  ties=[T(0, 1, 72, 58, 'married')]),
 dict(name='Roe', lot='loft', funds=2100, people=[
  P('Caspian', 'Roe', 'he', 'adult', 9, ['creative', 'loner', 'dreamy'], 'Paints the pond every season. It has never looked like the pond.',
    look('m', .35, 'long', '#5b3a20', '#7a8a92', 'sweater', '#46637f', 'jeans', '#5a5f8a', '#5b3a20', h=.6, w=.35, voice=.3, face=(.5, .3, .6, .5, .4, .5)), 'studio', 3, {'painting': 5, 'fishing': 2, 'cooking': 1}, W_, ('kind', 'bookish'), ('ambitious',), [(20, 4, 'Nadia returned my scarf today. That was the last thing of mine she had. It smells of the hospital.')])], ties=[]),
 dict(name='Harcourt', lot='villa', funds=88000, people=[
  P('Augusta', 'Harcourt', 'she', 'elder', 7, ['perfectionist', 'prickly', 'ambitious'], 'Owns the hill, the view and, in her opinion, the weather.',
    look('f', .15, 'waves', '#9a9a9a', '#7a8a92', 'blouse', '#8a4f6d', 'skirt', '#8a4f6d', '#1d1512', h=.55, w=.4, voice=.4, face=(.6, .4, .6, .7, .3, .4)), '', 0, {'charm': 5, 'music': 4, 'logic': 4}, M, diary=[(8, 3, 'Percival proposed to a doctor. I would have preferred a lawyer, but one can at least ask her about one\u2019s knee.')]),
  P('Percival', 'Harcourt', 'he', 'adult', 6, ['romantic', 'curious', 'clumsy'], 'Reports the news and, by accident, often is it.',
    look('m', .18, 'waves', '#b9843f', '#3f6b4f', 'cardigan', '#d8b46a', 'chinos', '#5a5f8a', '#5a3b2a', h=.64, w=.45, voice=.45, face=(.4, .5, .6, .4, .5, .6)), 'press', 3, {'writing': 4, 'charm': 2}, W_, ('sharp_minded',), ('prickly',), [(8, 5, 'She said yes. Mother said "hm".')]),
  P('Nadia', 'Osei', 'she', 'adult', 4, ['sharp_minded', 'easygoing', 'active'], 'Unflappable. Has never once been flapped.',
    look('f', .85, 'bun', '#1d1512', '#2a1d14', 'blouse', '#7fa6a1', 'chinos', '#33363d', '#efe6d6', h=.6, w=.42, m=.6, voice=.45, face=(.5, .6, .4, .5, .7, .6)), 'medicine', 5, {'logic': 5, 'charm': 3, 'fitness': 3}, M, ('romantic', 'creative'), (), [(20, 3, 'Gave Caspian his scarf back. He looked at it as if it had died.')])],
  ties=[T(0, 1, 40, parent=True), T(0, 2, -6), T(1, 2, 62, 66, 'engaged')]),
 dict(name='Fenwick', lot='garden_house', funds=5200, people=[
  P('Joss', 'Fenwick', 'he', 'adult', 10, ['handy', 'easygoing', 'messy'], 'Can fix anything except the pile of things he is going to fix.',
    look('m', .3, 'buzz', '#7a2e1a', '#6b4a2a', 'tee', '#6d8b6a', 'jeans', '#46637f', '#5b3a20', h=.62, w=.66, m=.75, voice=.2, face=(.7, .5, .6, .6, .4, .4)), 'trades', 3, {'repair': 5, 'woodwork': 4, 'fishing': 3}, W_, diary=[(4, 2, 'The council wants the bench by Friday. The council did not say which Friday.')]),
  P('Marigold', 'Fenwick', 'she', 'adult', 9, ['family_minded', 'cheerful', 'outdoorsy'], 'Teaches one class of every age and comes home to another.',
    look('f', .62, 'curls', '#3a2417', '#6b4a2a', 'cardigan', '#d8b46a', 'skirt', '#6d8b6a', '#8a4f6d', h=.46, w=.6, voice=.62, face=(.4, .7, .5, .4, .6, .6)), 'teaching', 3, {'writing': 3, 'logic': 2, 'parenting': 4, 'gardening': 3}, M),
  P('Otto', 'Fenwick', 'he', 'teen', 7, ['active', 'bored_by_books'], 'Could be anywhere. Is usually up a tree.', look('m', .45, 'crop', '#7a2e1a', '#6b4a2a', 'tee', '#c96f4a', 'shorts', '#33363d', '#efe6d6', h=.6, m=.6, voice=.4), '', 0, {'fitness': 3}, diary=[(3, 2, 'Saskia said my singing was "brave". I looked it up. It is a compliment.')]),
  P('Poppy', 'Fenwick', 'she', 'child', 5, ['sociable', 'messy'], 'Best friends with everybody by lunchtime.', look('f', .5, 'ponytail', '#7a2e1a', '#6b4a2a', 'tee', '#a34740', 'leggings', '#5a5f8a', '#d8b46a', voice=.8)),
  P('Finn', 'Fenwick', 'he', 'baby', .4, [], 'New here.', look('m', .5, 'crop', '#5b3a20', '#6b4a2a', 'tee', '#efe6d6', 'shorts', '#efe6d6', '#efe6d6', voice=.9))],
  ties=[T(0, 1, 74, 62, 'married'), T(0, 2, 50, parent=True), T(1, 2, 52, parent=True), T(0, 3, 64, parent=True), T(1, 3, 72, parent=True), T(0, 4, 60, parent=True), T(1, 4, 70, parent=True), T(2, 3, 28), T(2, 4, 20), T(3, 4, 30)]),
 dict(name='Number Nine', lot='flatshare', funds=1900, people=[
  P('Jonah', 'Pell', 'he', 'young_adult', 15, ['musical', 'lazy', 'romantic'], 'Means every song and half the promises.',
    look('m', .42, 'long', '#1d1512', '#3f6b4f', 'hoodie', '#8a4f6d', 'jeans', '#33363d', '#33363d', h=.6, w=.38, voice=.35, face=(.5, .5, .5, .5, .5, .5), beard='stubble'), 'music_hall', 2, {'music': 5, 'charm': 3}, W_, ('kind',), ('perfectionist',), [(40, 4, 'I left. I wrote a song about it. Nobody has asked to hear it.'), (3, 3, 'Saw Nico at the shop. He said "no" to me. Fair.')]),
  P('Yuki', 'Tan', 'they', 'young_adult', 8, ['geeky', 'tidy', 'night_owl'], 'Labels the shelves in the fridge. The flat pretends not to see.',
    look('f', .25, 'bob', '#2b2b33', '#2a1d14', 'sweater', '#5a5f8a', 'chinos', '#33363d', '#efe6d6', h=.44, w=.4, voice=.55), 'shopkeeping', 2, {'coding': 4, 'logic': 3, 'charm': 1}, ANY, ('dreamy', 'bookish'), ('messy',), [(5, 2, 'Built a machine that counts how often Jonah says "tomorrow". It has overheated.')]),
  P('Tomasz', 'Zielny', 'he', 'young_adult', 11, ['active', 'loyal', 'foodie'], 'Will spot you at the gym and at the buffet.',
    look('m', .2, 'crop', '#d9b36c', '#3f6f9a', 'tee', '#33363d', 'shorts', '#46637f', '#a34740', h=.68, w=.55, m=.85, voice=.25, face=(.8, .5, .5, .6, .4, .4)), 'sport', 3, {'fitness': 5, 'cooking': 2, 'charm': 1}, W_, ('family_minded', 'kind'), (), [(2, 3, 'Ines smiled at me over the turnips. I now own nine turnips.')])],
  ties=[T(0, 1, 18), T(0, 2, 34), T(1, 2, 44)]),
 dict(name='Raman-Byrne', lot='white_box', funds=23500, people=[
  P('Priya', 'Raman', 'she', 'adult', 5, ['ambitious', 'jealous', 'geeky'], 'Runs a department, a marathon and a very quiet spreadsheet about her marriage.',
    look('f', .6, 'long', '#1d1512', '#2a1d14', 'blouse', '#33363d', 'chinos', '#33363d', '#1d1512', h=.5, w=.36, m=.5, voice=.5, face=(.5, .4, .5, .6, .6, .6)), 'software', 5, {'coding': 6, 'logic': 4, 'charm': 2}, M, ('bold',), ('lazy',), [(4, 3, 'Lorcan says the smile on the new waitress photo is "just a smile". I have zoomed in.')]),
  P('Lorcan', 'Byrne', 'he', 'adult', 8, ['foodie', 'bold', 'hot_headed'], 'Cooks like an argument he intends to win.',
    look('m', .2, 'quiff', '#7a2e1a', '#3f6b4f', 'shirt', '#a34740', 'jeans', '#33363d', '#1d1512', h=.58, w=.56, m=.6, voice=.25, face=(.7, .5, .6, .7, .4, .4), beard='short_beard'), 'kitchen', 5, {'cooking': 6, 'charm': 4}, W_, ('ambitious',), ('messy',), [(3, 3, 'Maren hides the good ladle. This is how wars begin.')])],
  ties=[T(0, 1, 46, 44, 'married')]),
 dict(name='Quill', lot='gable_cottage', funds=3300, people=[
  P('Beatrix', 'Quill', 'she', 'elder', 2, ['bookish', 'kind', 'homebody'], 'Runs the library by raising one eyebrow.',
    look('f', .78, 'bun', '#9a9a9a', '#2a1d14', 'cardigan', '#6d8b6a', 'skirt', '#5a5f8a', '#5b3a20', h=.38, w=.6, voice=.55, face=(.4, .7, .5, .4, .5, .5), glasses='round'), 'library_work', 4, {'writing': 5, 'logic': 4, 'cooking': 3, 'charm': 3}, M, diary=[(10, 4, 'Milo asked about his mother again. I told him about the lighthouse. It was not the whole of it.')]),
  P('Milo', 'Quill', 'he', 'teen', 4, ['shy', 'bookish'], 'Reads while walking. Has met every lamp post in town.',
    look('m', .75, 'curls', '#1d1512', '#2a1d14', 'sweater', '#7fa6a1', 'chinos', '#46637f', '#5b3a20', h=.52, w=.4, voice=.45, glasses='square'), '', 0, {'writing': 3, 'logic': 2}, diary=[(2, 3, 'Saskia gave the book back and had answered my notes. In pen.')])],
  ties=[T(0, 1, 76)]),
]
ties = [
 X('odile', 'maren', 62, parent=True), X('walter', 'maren', 55, parent=True), X('odile', 'wren', 66), X('walter', 'wren', 60),
 X('jonah', 'ines', -28, 6, 'ex', feels=['close'], felt=['hurt'], note='He left; the toddler is his.'), X('jonah', 'nico', 12, parent=True),
 X('tomasz', 'ines', 34, 24, note='Buys far too many turnips.'), X('caspian', 'nadia', 8, 10, 'ex', feels=['heartbroken']), X('percival', 'caspian', -22),
 X('maren', 'lorcan', -34, note='The matter of the ladle.'), X('emil', 'augusta', -45, felt=['furious'], note='The matter of the fountain.'), X('walter', 'augusta', -30, note='The matter of the hedge.'),
 X('odile', 'beatrix', 74), X('odile', 'marigold', 48, felt=['admires']), X('marigold', 'ines', 52), X('tobias', 'nadia', 44), X('joss', 'dele', 46), X('joss', 'tomasz', 26),
 X('saskia', 'milo', 40), X('saskia', 'otto', 14), X('otto', 'milo', 22), X('poppy', 'wren', 48), X('poppy', 'tilda', 58), X('wren', 'tilda', 30), X('bram', 'wren', 36), X('bram', 'poppy', 24),
 X('yuki', 'priya', 28), X('yuki', 'ines', 38), X('yuki', 'caspian', 20, 14, note='Neither has said anything. Both have noticed.'), X('priya', 'nadia', 18), X('priya', 'emil', 22), X('maren', 'marigold', 40), X('dele', 'beatrix', 34), X('jonah', 'saskia', 16),
 X('beatrix', 'caspian', 30), X('percival', 'emil', 20), X('walter', 'joss', 28), X('tobias', 'maren', 24), X('lorcan', 'tomasz', 30),
]
news = ['The fountain committee has met again. There is still no fountain.', 'For rent: a small house on Millers Walk. The tap drips in C sharp.', 'Engaged: Percival Harcourt and Dr Nadia Osei. No date yet, and Mrs Harcourt has no comment.']
