"""Material names -> library texture + tint, per swatch. Writes assets/objects/swatches.json; resolve() is the reference lookup
(ObjectLibrary.ts does the same): objects[model][swatch][name] > objects[model]['*'][name] > sets[swatch][name] > base[name] > base['family:*'].
Entry: tex, tint (sRGB hex, multiplied), and optional rough (multiplier), metal, scale (UV multiplier), normal (strength), coat, sheen,
glow (emissive strength, tint is the colour), glass (opacity), add."""
import json
import os

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../..'))


def m(tex, tint='#ffffff', **k):
    return dict(tex=tex, tint=tint, **k)


FAB = dict(sage='#93a283', rust='#a85a3e', navy='#3a4c6e', cream='#e9deca', charcoal='#55565b')
ACC = dict(sage='#e9deca', rust='#e6d2ae', navy='#d9b88a', cream='#a9b59a', charcoal='#c98a5a')
WOOD = dict(oak='wood_oak', walnut='wood_walnut', white='wood_white', black='wood_black')

base = {
    'wood:*': m('wood_oak'), 'wood:main': m('wood_oak'), 'wood:front': m('wood_oak'), 'wood:oak': m('wood_oak'), 'wood:second': m('wood_oak', '#f3e4cf'),
    'wood:trim': m('wood_white'), 'wood:riser': m('wood_white'), 'wood:inner': m('wood_pale'), 'wood:dark': m('wood_walnut'), 'wood:black': m('wood_black'), 'wood:white': m('wood_white'), 'wood:grey': m('wood_grey'), 'wood:pale': m('wood_pale'),
    'fabric:*': m('linen', '#d9cfbd'), 'fabric:main': m('linen', FAB['sage']), 'fabric:second': m('linen', ACC['sage']), 'fabric:seat': m('linen', FAB['sage']),
    'fabric:clothes': m('linen', '#ffffff'), 'fabric:throw': m('knit', '#d9b27c'), 'fabric:duvet': m('cotton', FAB['sage']), 'fabric:canvas': m('linen', '#efe6d4'), 'fabric:dark': m('linen', '#3b3b40'),
    'cotton:*': m('cotton', '#f6f1e6'), 'cotton:sheet': m('cotton', '#f4efe4'), 'cotton:pillow': m('cotton', '#f8f4ea'), 'cotton:stripe': m('stripe'), 'cotton:towel': m('knit', '#e9e2d2'),
    'leather:*': m('leather', '#8a5a3a'), 'leather:black': m('leather', '#2d2b2b'),
    'metal:*': m('metal_brushed', '#c9c9c8'), 'metal:handle': m('metal_brushed', '#c9b17f', rough=.9), 'metal:steel': m('metal_brushed', '#cfd0d0', scale=2, normal=.4), 'metal:chrome': m('metal_brushed', '#e4e6e8', rough=.35, normal=.3),
    'metal:brass': m('metal_brushed', '#d8b46a', rough=.8), 'metal:gilt': m('metal_brushed', '#dcb865'), 'metal:dark': m('metal_cast', '#3a3a3c', metal=.6), 'metal:iron': m('metal_cast', '#2c2c2e', metal=.5),
    'metal:main': m('metal_brushed', '#d8b46a', rough=.8), 'metal:copper': m('metal_brushed', '#d08a62', rough=.8), 'metal:bronze': m('metal_cast', '#8c6a3f', metal=.9, rough=.7),
    'paint:*': m('lacquer', '#ece7dc'), 'paint:body': m('lacquer', '#efece4'), 'paint:trim': m('lacquer', '#f1ede4'), 'paint:text': m('lacquer', '#2f2f31'), 'paint:black': m('lacquer', '#26262a'), 'paint:white': m('lacquer', '#f2efe8'),
    'paint:accent': m('lacquer', '#d9783f'), 'paint:red': m('lacquer', '#b8402f'), 'paint:green': m('lacquer', '#4d6b52'), 'paint:blue': m('lacquer', '#40658a'), 'paint:yellow': m('lacquer', '#dcae4b'),
    'ceramic:*': m('ceramic', '#f7f5f0'), 'ceramic:main': m('ceramic', '#f7f5f0'), 'ceramic:pot': m('terracotta'), 'ceramic:glaze': m('ceramic', '#6f8f98'),
    'stone:*': m('granite'), 'stone:top': m('granite', '#ddd6ca', rough=.6, coat=.4), 'stone:marble': m('marble'), 'stone:slate': m('slate', '#ffffff'), 'stone:concrete': m('concrete'), 'stone:hearth': m('slate', '#e6e6e6'),
    'brick:*': m('brick'), 'soil:*': m('soil'), 'grass:*': m('turf'), 'bark:*': m('bark_oak'), 'bark:oak': m('bark_oak'), 'bark:birch': m('bark_birch'), 'wicker:*': m('wicker'),
    'plastic:*': m('plastic', '#e9e6df'), 'plastic:black': m('plastic', '#26272a'), 'plastic:grey': m('plastic', '#8d8f92'), 'plastic:main': m('plastic', '#e9e6df'), 'rubber:*': m('rubber', '#2b2b2d'),
    'paper:*': m('paper'), 'paper:mount': m('paper', '#f7f3e8'), 'wood:frame': m('wood_walnut', coat=.4), 'wood:mantel': m('wood_oak', '#e8d8c0'), 'brick:soot': m('brick', '#4a4340'), 'glass:screenoff': m('ceramic', '#111316', coat=.6), 'plastic:key': m('plastic', '#d8d6d0'), 'plastic:grille': m('plastic', '#3a3a3d'), 'metal:street': m('metal_cast', '#33403c', metal=.4), 'ceramic:lamp': m('ceramic', '#5f7f86'), 'rubber:tyre': m('rubber', '#2b2b2d'), 'plastic:trim': m('plastic', '#1d1e20'), 'plastic:amber': m('plastic', '#e8902a', rough=.5), 'plastic:tail': m('plastic', '#a81f1a', rough=.45), 'metal:alloy': m('metal_brushed', '#c8cacc', rough=.8), 'glass:car': m('ceramic', '#141a1e', rough=.25, coat=1), 'glass:lamp': m('ceramic', '#eef2f2', rough=.2, coat=1),
    'glow:off': m('ceramic', '#fff6e0'), 'wood:slat': m('wood_oak', '#c89a6a', rough=1.1), 'wood:sign': m('wood_white', '#2f4a46'), 'glass:frostgreen': m('ceramic', '#cfe6dc', glass=.5, rough=1.5), 'paint:road': m('lacquer', '#e4e1d8', rough=2, coat=0), 'fabric:awning': m('linen', '#f6efdf'), 'cotton:check': m('cotton', '#ffffff'),
    'water:pond': m('ceramic', '#4f7f7c', glass=.78, water=1, rough=.15), 'fabric:reed': m('knit', '#6b4526'), 'leaf:pad': m('plastic', '#ffffff', rough=1.2), 'paper:runner': m('paper', '#ffffff'), 'paint:core': m('lacquer', '#26361c'), 'fabric:rope': m('knit', '#c9b48c'), 'rubber:belt': m('rubber', '#1f2022'), 'leather:pad': m('leather', '#2d2b2b'), 'fabric:felt': m('velvet', '#a03030'), 'fabric:sofa': m('linen', '#ffffff'), 'paper:pages': m('paper', '#fff6e2'), 'food:*': m('food', rough=.8), 'food:wet': m('food', rough=.35, coat=.5, normal=.5),
    'food:icing': m('lacquer', rough=1.2, coat=.2), 'food:skin': m('plastic', '#ffffff', rough=1.05, normal=.4), 'fabric:blanket': m('knit', '#cfe0dc'), 'fabric:plush': m('knit', '#ffffff', sheen=.6), 'fabric:ribbon': m('cotton', '#d9543f', sheen=.6), 'fabric:velvetbox': m('velvet', '#5a2440'), 'fabric:umbrella': m('cotton', '#c0533a'), 'fabric:bag': m('linen', '#c9603f'), 'plastic:ball': m('plastic', '#ffffff', rough=.7), 'plastic:bag': m('plastic', '#2f3338', rough=.55), 'glass:gem': m('ceramic', '#e8f6ff', glass=.8, rough=.2), 'wood:toy': m('wood_white', '#ffffff'), 'wood:binding': m('lacquer', '#efe3c8'), 'wood:body': m('wood_oak', '#ffdca8', coat=.8), 'wood:side': m('wood_walnut', coat=.6), 'art:canvas': m('art_hills'), 'water:drink': m('ceramic', '#cfe8ee', glass=.3, water=0, rough=.2), 'water:puddle': m('ceramic', '#b9c9cc', glass=.45, water=1, rough=.1), 'food:wax': m('lacquer', rough=1.4, coat=0), 'glass:*': m('ceramic', '#f3fbfa', glass=.09, coat=0, rough=.3), 'glass:dark': m('ceramic', '#1b1e22', glass=.72, rough=.3), 'plastic:foam': m('plastic', '#ffffff'), 'stone:main': m('marble'), 'glass:frost': m('ceramic', '#f4f6f4', glass=.62, rough=2.6), 'glass:mirror': m('ceramic', '#f2f5f5', rough=.12, normal=0, metal=1, coat=0, mirror=1),
    'glass:tint': m('ceramic', '#7fa6a0', glass=.4, rough=.3), 'water:*': m('ceramic', '#8fbcbc', glass=.5, water=1, rough=.2),
    'glow:*': m('ceramic', '#ffd6a0', glow=6), 'glow:shade': m('linen', '#ffe6c6', glow=1.6), 'glow:glass': m('ceramic', '#ffe3bf', glow=2.2), 'glow:dial': m('ceramic', '#ffd28a', glow=2.5), 'glow:bulb': m('ceramic', '#ffd9a6', glow=8), 'fabric:shade': m('linen', '#f1e4cd'), 'glow:led': m('ceramic', '#7ff0a0', glow=3), 'glow:ember': m('soil', '#ff6a24', glow=5), 'glow:cool': m('ceramic', '#dcebff', glow=4),
    'glow:red': m('ceramic', '#ff4030', glow=3),
    'flame:*': m('flame', '#ffffff', glow=5, add=1),
    'screen:*': m('screen_tv', glow=1.3, coat=.6), 'screen:pc': m('screen_pc', glow=1.3), 'screen:phone': m('screen_phone', glow=1.1), 'screen:off': m('ceramic', '#17191c'),
    'art:*': m('art_harbour', coat=.1), 'art:photos': m('art_photos', coat=.3), 'print:signs': m('sign_atlas'), 'print:news': m('newspaper'), 'print:homework': m('homework'), 'print:book': m('bookpage'), 'print:chalk': m('chalkboard'),
    'print:*': m('sign_atlas'),
    'rug:*': m('rug_large', FAB['sage']), 'rug:edge': m('linen', '#e2d7c2'),
    'leaf:*': m('leaf_broad'), 'leaf:petal': m('paper', '#ffffff', normal=.3), 'leaf:plain': m('leaf_broad', '#ffffff'),
    'leaves:oak': m('leaves_oak'), 'leaves:birch': m('leaves_birch'), 'leaves:hedge': m('leaves_hedge'), 'leaves:grass': m('grass_blades'), 'leaves:*': m('leaves_hedge'),
}

sets = {}


def s(name, **k):
    sets.setdefault(name, {}).update({a.replace('_', ':', 1): b for a, b in k.items()})


for n, t in WOOD.items():
    s(n, wood_main=m(t), wood_front=m(t))
sets['black']['metal:handle'] = m('metal_brushed', '#c9b17f', rough=.9)
sets['walnut']['fabric:seat'] = m('linen', '#c9b797')
sets['white']['fabric:seat'] = m('linen', '#a9b9bd')
sets['black']['fabric:seat'] = m('linen', '#8a8d8f')
s('slate', wood_front=m('wood_white', '#5f7078'), wood_main=m('wood_white', '#5f7078'), ceramic_main=m('ceramic', '#5d6a72'), paint_body=m('lacquer', '#5d6a72'))
for n, c in FAB.items():
    s(n, fabric_main=m('linen', c), fabric_seat=m('linen', c), fabric_duvet=m('cotton', c), fabric_second=m('linen', ACC[n]), rug_main=m('rug_large', c), rubber_main=m('rubber', c), fabric_curtain=m('linen', c, scale=1.5))
for n, c in dict(white='#f3f1eb', mint='#a9d1bf', black='#2a2b2e', red='#b33c30', blue='#3f6a92', coral='#e58a70', steel='#c4c6c7', cream='#efe5d0').items():
    s(n, paint_body=m('lacquer', c), ceramic_main=m('ceramic', c), plastic_main=m('plastic', c))
s('steel', paint_body=m('metal_brushed', '#c6c8c9', scale=2.2, normal=.3))
s('brass', metal_main=m('metal_brushed', '#d8b46a', rough=.8))
s('black', metal_main=m('metal_cast', '#2b2b2d', metal=.4))
s('white', metal_main=m('lacquer', '#f0ede6'))
for n in ('harbour', 'hills', 'abstract', 'portrait'):
    s(n, art_main=m('art_' + n, coat=.1))
s('stone', stone_main=m('granite', '#ddd8ce'))
s('bronze', stone_main=m('metal_cast', '#94703f', metal=.9, rough=.7))
s('coral', leaf_petal=m('paper', '#ef8468', normal=.3))
s('white', leaf_petal=m('paper', '#fbf7ec', normal=.3))
s('violet', leaf_petal=m('paper', '#9a7cc4', normal=.3))

objects = {}


def o(model, swatch='*', **k):
    objects.setdefault(model, {}).setdefault(swatch, {}).update({a.replace('_', ':', 1): b for a, b in k.items()})


for q in ('round', 'large', 'small'):
    for n, c in FAB.items():
        o('rug_' + q, n, rug_main=m('rug_' + q, c if q != 'small' else c, sheen=.3), rug_edge=m('linen', c))
for n, c in FAB.items():
    o('sofa_three', n, fabric_main=m('velvet' if n in ('rust', 'navy') else 'linen', c))
    o('armchair_reading', n, fabric_main=m('velvet' if n in ('sage', 'rust', 'navy') else 'linen', c))
    o('yoga_mat', n, rubber_main=m('rubber', c))
    o('chair_office', n, fabric_main=m('knit', c, scale=2.2))
o('sink_bathroom', 'oak', ceramic_main=m('ceramic', '#f7f5f0'), wood_front=m('wood_oak'))
o('sink_bathroom', 'white', wood_front=m('wood_white'))
o('sink_bathroom', 'slate', ceramic_main=m('ceramic', '#f7f5f0'), wood_front=m('wood_white', '#5f7078'))
for a in ('shower_basic', 'shower_rain'):
    o(a, 'white', stone_main=m('marble', scale=1.5), ceramic_main=m('ceramic', '#f7f5f0'))
    o(a, 'slate', stone_main=m('slate', scale=1.2), ceramic_main=m('ceramic', '#5d6a72'))
for a in ('counter_plain', 'counter_corner', 'counter_island', 'sink_kitchen'):
    o(a, 'white', stone_top=m('wood_oak', coat=.4))
    o(a, 'slate', stone_top=m('marble', coat=.6))
    o(a, 'black', stone_top=m('marble', coat=.6))
    o(a, 'oak', stone_top=m('granite', '#e6e0d4', rough=.6, coat=.4))
    o(a, 'walnut', stone_top=m('marble', coat=.6))
o('door_panel', 'red', wood_main=m('wood_white', '#b5432f'))
o('door_panel', 'blue', wood_main=m('wood_white', '#3f6687'))
for n, c in dict(blue='#6d93ae', coral='#e08d74', mint='#a6cdba').items():
    for a in ('bed_child', 'toy_box', 'dollhouse'):
        o(a, n, wood_main=m('wood_white', c), fabric_duvet=m('cotton', c))
o('fireplace', 'brick', brick_main=m('brick'))
o('fireplace', 'stone', brick_main=m('stone_wall'))
o('fireplace', 'white', brick_main=m('brick_white_obj'))
o('guitar_stand', 'oak', wood_body=m('wood_oak', '#ffdca8', coat=.8), wood_side=m('wood_walnut', coat=.6))
o('guitar_stand', 'black', wood_body=m('wood_black', coat=.9), wood_side=m('wood_black', coat=.9))
o('guitar_stand', 'red', wood_body=m('wood_oak', '#c0402c', coat=.9), wood_side=m('wood_walnut', '#b04a38', coat=.9))
o('stereo', 'oak', wood_main=m('wood_oak'))
o('stereo', 'red', wood_main=m('lacquer', '#b33c30'))
o('piano_upright', 'black', wood_main=m('lacquer', '#1d1c1e', rough=.45, coat=1))
o('piano_upright', 'walnut', wood_main=m('wood_walnut', coat=.7))
o('fence_wood', 'oak', wood_main=m('wood_grey', '#e2d3bd'))
for a in ('chair_garden', 'table_garden', 'bench_park'):
    o(a, 'oak', wood_main=m('wood_oak', '#e9dcc8', rough=1.25))
o('filing_cabinet', 'oak', paint_body=m('wood_oak'))
o('filing_cabinet', 'steel', paint_body=m('lacquer', '#8b979b'))
o('exam_bed', 'white', leather_main=m('leather', '#e9e9e6'))
o('exam_bed', 'mint', leather_main=m('leather', '#9fcab8'))
o('garden_bed', '*', wood_main=m('wood_grey', '#dcc8ac'))
for n, c in dict(blue=('#5b9ec4', '#f2efe4'), coral=('#e58a70', '#f6e3b4'), mint=('#8fcdb4', '#f2efe4')).items():
    o('paddling_pool', n, paint_body=m('lacquer', c[0], rough=.8), paint_accent=m('lacquer', c[1], rough=.8), paint_blue=m('lacquer', '#8cc7dc'), paint_yellow=m('lacquer', '#ffdf62', rough=.8))
o('hollow_oak', '*', paint_accent=m('lacquer', '#c4553a'), paint_trim=m('lacquer', '#efe6d2'), soil_main=m('soil', '#b9a58c'))
o('mailbox', 'black', paint_body=m('lacquer', '#2c2d30'))
o('mailbox', 'red', paint_accent=m('lacquer', '#e8d9b0'))


o('weight_bench', 'red', leather_pad=m('leather', '#2d2b2b'), paint_body=m('lacquer', '#b33c30'))


def resolve(model, swatch, name):
    ob = objects.get(model, {})
    for t in (ob.get(swatch, {}), ob.get('*', {}), sets.get(swatch, {}), base):
        if name in t:
            return t[name]
    return base[name.split(':')[0] + ':*']


def write():
    f = lambda d, i: '{\n' + ',\n'.join('  ' * i + json.dumps(k) + ': ' + (json.dumps(v, separators=(',', ':')) if 'tex' in v else f(v, i + 1)) for k, v in d.items()) + '\n' + '  ' * (i - 1) + '}'
    os.makedirs(ROOT + '/assets/objects', exist_ok=True)
    open(ROOT + '/assets/objects/swatches.json', 'w').write(f(dict(base=base, sets=sets, objects=objects), 1) + '\n')


if __name__ == '__main__':
    write()
    lib = json.load(open(ROOT + '/assets/textures/library.json'))
    used = {e['tex'] for d in [base, *sets.values(), *[v for q in objects.values() for v in q.values()]] for e in d.values()}
    print('missing textures:', used - set(lib))
