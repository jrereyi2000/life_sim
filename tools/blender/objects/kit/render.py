"""Contact sheets with Cycles (CPU): one tile per model."""
import json
import math
import os
import numpy as np
import bpy
from mathutils import Vector, Matrix
from . import glb
from .core import hexcol, state
from .shapes import lathe, ball, rod

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../../..'))
LIB = json.load(open(ROOT + '/assets/textures/library.json'))
_mats, _imgs = {}, {}


def _img(name, data):
    k = (name, data)
    if k not in _imgs:
        im = bpy.data.images.load(f'{ROOT}/assets/textures/{name}_{"n" if data else "a"}.webp')
        im.colorspace_settings.name = 'Non-Color' if data else 'sRGB'
        im.alpha_mode = 'CHANNEL_PACKED'
        _imgs[k] = im
    return _imgs[k]


def material(e, lit=True):
    key = json.dumps(e, sort_keys=True) + str(lit)
    if key in _mats:
        return _mats[key]
    L = LIB[e['tex']]
    ma = bpy.data.materials.new('m')
    ma.use_nodes = True
    nt = ma.node_tree
    N, K = nt.nodes, nt.links
    p = N['Principled BSDF']
    uv = N.new('ShaderNodeUVMap')
    mp = N.new('ShaderNodeMapping')
    k = 1 if L.get('img') else e.get('scale', 1) / L['tile']
    mp.inputs['Scale'].default_value = (k, k, 1)
    K.new(uv.outputs[0], mp.inputs[0])
    a, n = N.new('ShaderNodeTexImage'), N.new('ShaderNodeTexImage')
    a.image, n.image = _img(e['tex'], False), _img(e['tex'], True)
    if L.get('img'):
        a.extension = n.extension = 'EXTEND'
    for t in (a, n):
        K.new(mp.outputs[0], t.inputs[0])
    vc = N.new('ShaderNodeVertexColor')
    vc.layer_name = 'Col'
    m1, m2 = N.new('ShaderNodeMix'), N.new('ShaderNodeMix')
    for q in (m1, m2):
        q.data_type = 'RGBA'
        q.blend_type = 'MULTIPLY'
        q.inputs['Factor'].default_value = 1
    K.new(a.outputs[0], m1.inputs['A'])
    m1.inputs['B'].default_value = (*hexcol(e['tint']), 1)
    K.new(m1.outputs['Result'], m2.inputs['A'])
    K.new(vc.outputs[0], m2.inputs['B'])
    K.new(m2.outputs['Result'], p.inputs['Base Color'])
    sep = N.new('ShaderNodeSeparateColor')
    K.new(n.outputs[0], sep.inputs[0])
    ro = N.new('ShaderNodeMath')
    ro.operation = 'MULTIPLY'
    ro.use_clamp = True
    ro.inputs[1].default_value = e.get('rough', 1)
    K.new(sep.outputs[2], ro.inputs[0])
    K.new(ro.outputs[0], p.inputs['Roughness'])
    p.inputs['Metallic'].default_value = e.get('metal', L.get('metal', 0))
    cb = N.new('ShaderNodeCombineColor')
    K.new(sep.outputs[0], cb.inputs[0])
    K.new(sep.outputs[1], cb.inputs[1])
    cb.inputs[2].default_value = 1
    nm = N.new('ShaderNodeNormalMap')
    nm.uv_map = 'UVMap'
    nm.inputs['Strength'].default_value = e.get('normal', 1)
    K.new(cb.outputs[0], nm.inputs['Color'])
    K.new(nm.outputs[0], p.inputs['Normal'])
    p.inputs['Coat Weight'].default_value = e.get('coat', L.get('coat', 0)) * .6
    p.inputs['Sheen Weight'].default_value = e.get('sheen', L.get('sheen', 0)) * .5
    if e.get('glow') and lit:
        K.new(m2.outputs['Result'], p.inputs['Emission Color'])
        p.inputs['Emission Strength'].default_value = e['glow'] * .6
    if e.get('glass'):
        p.inputs['Alpha'].default_value = e['glass']
    if L.get('alpha'):
        K.new(a.outputs[1], p.inputs['Alpha'])
    _mats[key] = ma
    return ma


def add_mesh(q, e, M=Matrix(), lit=True):
    me = bpy.data.meshes.new('m')
    P = q['pos'][:, [0, 2, 1]] * [1, -1, 1]
    me.from_pydata(P.tolist(), [], q['idx'].tolist())
    li = q['idx'].reshape(-1)
    uvl = me.uv_layers.new(name='UVMap')
    uv = q['uv'][li].copy()
    uv[:, 1] = 1 - uv[:, 1]
    uvl.data.foreach_set('uv', uv.astype(np.float32).ravel())
    ca = me.color_attributes.new('Col', 'FLOAT_COLOR', 'CORNER')
    ca.data.foreach_set('color', np.column_stack([q['col'][li], np.ones(len(li))]).astype(np.float32).ravel())
    me.polygons.foreach_set('use_smooth', [True] * len(me.polygons))
    me.normals_split_custom_set((q['nrm'][li][:, [0, 2, 1]] * [1, -1, 1]).tolist())
    me.materials.append(material(e, lit))
    ob = bpy.data.objects.new('o', me)
    ob.matrix_world = M
    bpy.context.scene.collection.objects.link(ob)
    return ob


def figure(x, z):
    """1.75 m grey stand-in for scale."""
    state.lod = 0
    g = [ball(.105, 16, sy=1.25).at(0, 1.62, 0), lathe([(.05, 1.42), (.055, 1.5)], 12), lathe([(0, .8), (.15, .82), (.165, .92), (.135, 1.1), (.17, 1.3), (.15, 1.42), (.06, 1.47), (0, 1.47)], 18).scale(1.15, 1, .72)]
    for s in (-1, 1):
        g += [rod((s * .09, .86, 0), (s * .1, .06, 0), .075, 12, r1=.042), rod((s * .19, 1.4, 0), (s * .25, .82, .03), .045, 10, r1=.032), ball(.05, 10).scale(.8, .6, 1.9).at(s * .1, .03, .05)]
    g = sum(g).at(x, 0, z)
    P = g.V[g.F].reshape(-1, 3)
    from .core import corner_normals
    n = corner_normals(g.V, g.F, g.S).reshape(-1, 3)
    return add_mesh(dict(pos=P, nrm=n, uv=P[:, :2], col=np.ones((len(P), 3)), idx=np.arange(len(P)).reshape(-1, 3)), dict(tex='plastic', tint='#8d9aa3'))


def setup(px, spp):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    _mats.clear()
    _imgs.clear()
    sc = bpy.context.scene
    sc.render.engine = 'CYCLES'
    sc.cycles.samples = spp
    sc.cycles.use_denoising = True
    sc.cycles.max_bounces = 4
    sc.cycles.transparent_max_bounces = 12
    sc.render.threads_mode = 'FIXED'
    sc.render.threads = 2
    sc.render.resolution_x = sc.render.resolution_y = px
    sc.view_settings.view_transform = 'AgX'
    sc.view_settings.look = 'AgX - Medium High Contrast'
    sc.view_settings.exposure = .35
    w = bpy.data.worlds.new('w')
    sc.world = w
    w.use_nodes = True
    w.node_tree.nodes['Background'].inputs[0].default_value = (.75, .85, 1, 1)
    w.node_tree.nodes['Background'].inputs[1].default_value = .55
    li = bpy.data.lights.new('s', 'SUN')
    li.energy = 3.2
    li.angle = .12
    li.color = (1, .93, .82)
    so = bpy.data.objects.new('s', li)
    so.rotation_euler = (math.radians(48), math.radians(6), math.radians(-38))
    sc.collection.objects.link(so)
    cam = bpy.data.objects.new('c', bpy.data.cameras.new('c'))
    cam.data.lens = 60
    sc.collection.objects.link(cam)
    sc.camera = cam
    return sc, cam


def tile(sc, cam, path, swatch, resolve, lod=0, fig=None, az=30, el=20, open_=0.0, hide=(), place='floor', lit=True, zoom=1.0, only=None, crop=None):
    keep = {cam}
    for ob in list(sc.collection.objects):
        if ob.type == 'MESH':
            bpy.data.meshes.remove(ob.data)
    d = glb.read(path)
    lo, hi = np.full(3, 9e9), np.full(3, -9e9)
    for n, p in d['parts'].items():
        if any(n.startswith(h) for h in hide) or (only and n not in only):
            continue
        M = Matrix()
        ex = p['extras']
        if open_ and ex.get('axis'):
            ax = dict(x=(1, 0, 0), y=(0, 0, 1), z=(0, -1, 0))[ex['axis']]
            pv = Vector((p['pivot'][0], -p['pivot'][2], p['pivot'][1]))
            M = Matrix.Translation(pv) @ Matrix.Rotation(math.radians(ex['angle'] * open_), 4, ax) @ Matrix.Translation(-pv)
        elif open_ and ex.get('slide'):
            s = ex['slide']
            M = Matrix.Translation((s[0] * open_, -s[2] * open_, s[1] * open_))
        L = p['lods'][lod] or p['lods'][0]
        for m, q in L.items():
            add_mesh(q, resolve(d['name'], swatch, m), M, lit)
            lo, hi = np.minimum(lo, q['pos'].min(0)), np.maximum(hi, q['pos'].max(0))
    if crop:
        lo, hi = np.array(crop[0], float), np.array(crop[1], float)
    if fig is None:
        fig = place == 'floor' and (hi - lo).max() > .45
    if fig:
        figure(lo[0] - .42, min(0, lo[2] + .3))
        lo[0] -= .7
        hi[1] = max(hi[1], 1.75)
    c = (lo + hi) / 2
    r = np.linalg.norm(hi - lo) / 2
    y0 = 0 if place in ('floor', 'rug') else (lo[1] - .001)
    big = 60
    P = [(-big, y0, -big), (big, y0, -big), (big, y0, big), (-big, y0, big)]
    if place in ('floor', 'rug', 'surface', 'item'):
        fl = dict(pos=np.array(P) - [0, .001, 0], nrm=np.tile([0, 1., 0], (4, 1)), uv=np.array(P)[:, [0, 2]], col=np.ones((4, 3)), idx=np.array([[0, 2, 1], [0, 3, 2]]))
        add_mesh(fl, dict(tex='paint_wall', tint='#d8d2c6'))
    elif place == 'wall':
        z = lo[2] - .001
        W = np.array([(-big, -big, z), (big, -big, z), (big, big, z), (-big, big, z)])
        add_mesh(dict(pos=W, nrm=np.tile([0, 0, 1.], (4, 1)), uv=W[:, :2], col=np.ones((4, 3)), idx=np.array([[0, 1, 2], [0, 2, 3]])), dict(tex='paint_wall', tint='#d8d2c6'))
    a, e = math.radians(az), math.radians(el)
    dr = Vector((math.sin(a) * math.cos(e), -math.cos(a) * math.cos(e), math.sin(e)))
    tgt = Vector((c[0], -c[2], c[1]))
    dist = r / math.sin(cam.data.angle / 2) * 1.02 / zoom
    cam.location = tgt + dr * dist
    cam.rotation_euler = (-dr).to_track_quat('-Z', 'Y').to_euler()
    cam.data.clip_end = 500
    sc.render.filepath = '/tmp/_tile.png'
    sc.render.image_settings.file_format = 'PNG'
    bpy.ops.render.render(write_still=True)
    im = bpy.data.images.load('/tmp/_tile.png', check_existing=False)
    w, h = im.size
    px = np.empty(w * h * 4, np.float32)
    im.pixels.foreach_get(px)
    bpy.data.images.remove(im)
    return px.reshape(h, w, 4)[::-1, :, :3]


def sheet(out, tiles, cols, quality=80):
    from .tex import save
    h, w = tiles[0].shape[:2]
    rows = -(-len(tiles) // cols)
    S = np.ones((rows * h, cols * w, 3))
    for i, t in enumerate(tiles):
        S[i // cols * h:(i // cols + 1) * h - 2, i % cols * w:(i % cols + 1) * w - 2] = t[:-2, :-2]
    save(out, S, quality)
