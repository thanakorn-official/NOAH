"""The statues: one moai for each program, each with the one thing that tells what the program does.

Every function builds its statue in the scene. All of them look towards -y; x is to the right. What is `near` is made
for the smallest sizes, 32 pixels and less: fewer parts, and the thing it is about larger."""
import math
import numpy as np
import bpy
import moai
import stage
from carve import F, Block, box, cross, cut, drum, egg, join, length, placed, rod, whole

STEP = 0.014
# Where every statue stands. What has shoulders is cut lower.
GROUND = -0.11
CROWN = 2.0


def set_step(step):
    global STEP
    if STEP != step:
        _heads.clear()
    STEP = step


_groups = []


class apart:
    """What is made inside is lit as if it stood alone: no shadow falls from it on the rest, nor from the rest on it."""

    def __enter__(self):
        self.before = set(bpy.data.objects)

    def __exit__(self, *_):
        group = bpy.data.collections.new("apart")
        for item in set(bpy.data.objects) - self.before:
            group.objects.link(item)
        _groups.append(group)


# ---- what things are made of ----------------------------------------------------------------------------------------
def grey(**kw):
    return stage.stone("grey", **{"light": "#c4c5c6", "dark": "#86888d", "rough": 0.6, **kw})


def basalt():
    return stage.stone("basalt", light="#5b5e66", dark="#33353b", rough=0.5)


def scoria():
    return stage.stone("scoria", light="#b9553f", dark="#85382b", grain=1.8, rough=0.85)


# ---- the head, carved once and placed as often as it is needed -----------------------------------------------------
_heads = {}


def head_block():
    if "h" not in _heads:
        h = Block((-0.66, -0.92, -0.16), (0.66, 0.52, 2.10), STEP)
        _heads["h"] = (h, whole(h, moai.head(h)))
    return _heads["h"]


def statue(name="moai", at=(0, 0, 0), turn=(-9, 0, 0), size=1.0, bust=True, material=None, more=None, low=-0.72, foot=True):
    """A moai whose chin stands at `at`. `turn` is that of its head; the shoulders stay upright."""
    h, d = head_block()
    step = STEP * max(1.0, size)
    s = size
    span = ((-1.0, -1.15, low - 0.04), (1.0, 0.85, 2.3)) if bust else ((-0.85, -1.15, -0.5), (0.85, 0.95, 2.35))
    b = Block([a * s + o for a, o in zip(span[0], at)], [a * s + o for a, o in zip(span[1], at)], step)
    stone = placed(b, h, d, at=at, turn=turn, size=s, pivot=(0, 0.1, 0.1))
    if bust:
        local = type("Local", (), {})()
        local.x, local.y, local.z = (b.x - F(at[0])) / F(s), (b.y - F(at[1])) / F(s), (b.z - F(at[2])) / F(s)
        stone = join(stone, moai.bust(local, low) * F(s), 0.05 * s)
    elif foot:
        # A short neck, drawn back under the jaw, and cut flat where it stands.
        x, y, z = (b.x - F(at[0])) / F(s), (b.y - F(at[1])) / F(s), (b.z - F(at[2])) / F(s)
        neck = cross(cross(np.abs(x) - F(0.405), np.abs(y - F(0.045)) - F(0.345), 0.10), np.abs(z - F(0.06)) - F(0.30), 0.02)
        stone = np.maximum(join(stone, neck * F(s), 0.045 * s), (F(GROUND) - z) * F(s))
    if more:
        stone = more(b, stone)
    return stage.solid(name, b, stone, material or grey())


def smooth_box(name, at, size, edge, material, turn=(0, 0, 0), segments=6):
    bpy.ops.mesh.primitive_cube_add(size=1)
    item = bpy.context.object
    item.name = name
    item.scale = size
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    item.location = at
    item.rotation_euler = [math.radians(a) for a in turn]
    bevel = item.modifiers.new("edge", "BEVEL")
    bevel.width, bevel.segments, bevel.limit_method = edge, segments, "NONE"
    item.data.materials.append(material)
    for p in item.data.polygons:
        p.use_smooth = True
    item.modifiers.new("normals", "WEIGHTED_NORMAL")
    return item


def cylinder(name, at, r, h, edge, material, turn=(0, 0, 0), r2=None):
    bpy.ops.mesh.primitive_cone_add(vertices=128, radius1=r, radius2=r if r2 is None else r2, depth=h)
    item = bpy.context.object
    item.name = name
    item.location = at
    item.rotation_euler = [math.radians(a) for a in turn]
    bevel = item.modifiers.new("edge", "BEVEL")
    bevel.width, bevel.segments, bevel.limit_method, bevel.angle_limit = edge, 5, "ANGLE", math.radians(40)
    item.data.materials.append(material)
    for p in item.data.polygons:
        p.use_smooth = True
    item.modifiers.new("normals", "WEIGHTED_NORMAL")
    return item


def slab(name, outline, at, thick, edge, material, turn=(0, 0, 0)):
    """A flat shape of some thickness, standing up and facing -y. `outline` is a closed line of (x, z)."""
    data = bpy.data.curves.new(name, "CURVE")
    data.dimensions, data.fill_mode = "2D", "BOTH"
    data.extrude, data.bevel_depth, data.bevel_resolution = thick / 2 - edge, edge, 5
    loops = outline if isinstance(outline[0][0], (list, tuple)) else [outline]
    for loop in loops:
        line = data.splines.new("POLY")
        line.points.add(len(loop) - 1)
        for p, (x, z) in zip(line.points, loop):
            p.co = (x, z, 0, 1)
        line.use_cyclic_u = True
    item = bpy.data.objects.new(name, data)
    bpy.context.scene.collection.objects.link(item)
    item.location = at
    from mathutils import Euler
    stand = Euler((math.pi / 2, 0, 0)).to_matrix()
    item.rotation_euler = (Euler([math.radians(a) for a in turn]).to_matrix() @ stand).to_euler()
    data.materials.append(material)
    return item


def plate(name, line, at, thick, edge, material, turn=(0, 0, 0), step=0.011):
    """A flat shape cut from a plate, standing up and facing -y, with round edges. `line` is a closed line of (x, z)."""
    from carve import outline
    xs, zs = [p[0] for p in line], [p[1] for p in line]
    m = 0.06
    b = Block((min(xs) - m, -thick / 2 - m, min(zs) - m), (max(xs) + m, thick / 2 + m, max(zs) + m), step)
    item = stage.solid(name, b, whole(b, cross(outline(line, b.x, b.z), np.abs(b.y) - F(thick / 2), edge)), material)
    item.location = at
    item.rotation_euler = [math.radians(a) for a in turn]
    return item


def rounded(w, h, r, n=10, at=(0, 0)):
    """The outline of a rectangle with round corners."""
    out = []
    for cx, cy, a0 in ((w / 2 - r, h / 2 - r, 0), (-w / 2 + r, h / 2 - r, 90), (-w / 2 + r, -h / 2 + r, 180), (w / 2 - r, -h / 2 + r, 270)):
        for k in range(n + 1):
            a = math.radians(a0 + 90 * k / n)
            out.append((at[0] + cx + r * math.cos(a), at[1] + cy + r * math.sin(a)))
    return out


def words(text, at, size, thick, edge, material, turn=(0, 0, 0), font=None, align="CENTER"):
    data = bpy.data.curves.new("words", "FONT")
    data.body, data.size, data.extrude, data.bevel_depth, data.bevel_resolution = text, size, thick / 2, edge, 3
    data.align_x, data.align_y = align, "CENTER"
    if font:
        data.font = bpy.data.fonts.load(font)
    item = bpy.data.objects.new("words", data)
    bpy.context.scene.collection.objects.link(item)
    item.location = at
    from mathutils import Euler
    stand = Euler((math.pi / 2, 0, 0)).to_matrix()
    item.rotation_euler = (Euler([math.radians(a) for a in turn]).to_matrix() @ stand).to_euler()
    data.materials.append(material)
    return item


# ---- the statues ---------------------------------------------------------------------------------------------------
def hat(at=(0, 0, 0), turn=(-9, 0, 0), size=1.0, r=0.53, h=0.185, material=None, squash=0.96):
    """The pukao: a broad drum of stone with its knob, seated on the crown and standing out over the brow."""
    top = Block((-0.74, -0.84, 1.62), (0.74, 0.76, 2.62), STEP)
    low = drum(top, (0, -0.03, 1.87 + h), r, h, 0.07, squash=squash, r2=r * 0.95)
    knob = drum(top, (0, -0.03, 1.87 + 2 * h + 0.07), r * 0.46, 0.09, 0.045, squash=squash)
    solid = whole(top, join(low, knob, 0.03))
    s = size
    b = Block([v * s + o for v, o in zip((-0.85, -1.05, 1.40), at)], [v * s + o for v, o in zip((0.85, 1.2, 2.85), at)], STEP * max(1.0, s))
    return stage.solid("hat", b, placed(b, top, solid, at=at, turn=turn, size=s, pivot=(0, 0.1, 0.1)), material or scoria())


def noah(near=False):
    """The hub: the one that wears the red topknot."""
    turn = (-9, 0, 0)
    statue("moai", turn=turn, bust=not near)
    hat(turn=turn)


def chat(near=False):
    """A word spoken: the bubble stands in front of its mouth."""
    from carve import outline
    with apart():
        statue("moai", at=(0.22, 0.15, 0), turn=(-5, 0, 0), bust=False)
    with apart():
        blue = stage.plain("blue", "#2a63f0", rough=0.5, coat=0.12)
        white = stage.plain("white", "#fbfaf6", rough=0.5)
        k = 1.24 if near else 1.08
        w, h, r, thick, a = 1.36 * k, 1.0 * k, 0.40 * k, 0.34, 26
        at = (-0.24, -1.20, 1.50) if near else (-0.54, -1.00, 1.55)
        b = Block((-w / 2 - 0.08, -thick / 2 - 0.06, -h / 2 - 0.45 * k), (w / 2 + 0.08, thick / 2 + 0.06, h / 2 + 0.08), 0.010)
        body = outline(rounded(w, h, r, 14), b.x, b.z)
        # The tail grows out of the lower edge and points at the mouth.
        tail = outline([(-0.02 * k, -h / 2 + 0.16), (0.40 * k, -h / 2 + 0.20), (0.53 * k, -h / 2 - 0.27 * k), (0.49 * k, -h / 2 - 0.29 * k)], b.x, b.z)
        item = stage.solid("bubble", b, whole(b, cross(join(body, tail, 0.10), np.abs(b.y) - F(thick / 2), 0.10)), blue)
        item.location, item.rotation_euler = at, (0, 0, math.radians(a))
        c, n = math.cos(math.radians(a)), math.sin(math.radians(a))
        for i in (-1, 0, 1):
            cylinder("dot", (at[0] + i * 0.31 * k * c + 0.18 * n, at[1] + i * 0.31 * k * n - 0.18 * c, at[2]), 0.108 * k, 0.07, 0.025, white, turn=(90, 0, a))


KEYS = ["#f0a91b", "#2a63ea", "#159a78", "#e2472f", "#7450ee", "#f1efe8"]


def deck():
    """It looks over its board of keys."""
    turn = (-6, 0, 0)
    statue("moai", at=(-0.26, 0.42, 0.64), turn=turn, bust=False)
    lean = (-20, 0, 0)
    case = stage.plain("case", "#1a1b1f", rough=0.5, coat=0.1)
    smooth_box("board", (0, -0.60, 0.22), (2.34, 0.22, 1.62), 0.11, case, turn=lean)
    from mathutils import Euler, Vector
    e = Euler([math.radians(a) for a in lean])
    for i, hue in enumerate(KEYS):
        p = Vector(((i % 3 - 1) * 0.70, -0.13, 0.345 - (i // 3) * 0.69))
        p.rotate(e)
        smooth_box("key", (p.x, -0.60 + p.y, 0.22 + p.z), (0.59, 0.17, 0.59), 0.10, stage.plain("key" + str(i), hue, rough=0.62, spec=0.25, glow=0.10), turn=lean)


ROLES = ["#f2a516", "#2a63ea", "#159a78"]


def workspace():
    """A team in a row; the one in front leads and wears the hat."""
    for i in range(3):
        s = 1.0 - 0.07 * i
        at = (-0.66 + 0.36 * i, -0.75 + 0.86 * i, 0.0)
        with apart():
            statue(f"moai{i}", at=(at[0], at[1], GROUND * (1 - s)), turn=(-6, 0, 0), size=s, bust=False)
            if i == 0:
                hat(at=at, turn=(-6, 0, 0), size=s, material=stage.stone("amber", light="#f2a11a", dark="#d6820a", grain=1.2, rough=0.8))


def keeptang():
    """A bank for coins: one is just going in."""
    turn = (-5, 0, 0)

    def slot(b, stone):
        return cut(stone, box(b, (0, 0.12, 2.0), (0.46, 0.085, 0.30), 0.02), 0.03)
    statue("moai", turn=turn, bust=False, more=slot)
    gold = stage.plain("gold", "#f0aa12", rough=0.33, metal=0.75, coat=0.1)
    at = (0, 0.12, 2.25)
    cylinder("coin", at, 0.60, 0.13, 0.035, gold, turn=(90, 0, 0))
    bpy.ops.mesh.primitive_torus_add(major_radius=0.505, minor_radius=0.034, major_segments=128, minor_segments=16, location=(at[0], at[1] - 0.066, at[2]), rotation=(math.pi / 2, 0, 0))
    bpy.context.object.data.materials.append(gold)
    bpy.ops.object.shade_smooth()
    words("฿", (at[0], at[1] - 0.07, at[2] + 0.16), 0.98, 0.06, 0.016, gold, font="C:/Windows/Fonts/LeelaUIb.ttf")


LIGHTS = {"live": "#21a75d", "cut": "#e03a30", "none": "#9a9ca1"}


def microphone(state="live", near=False):
    """It speaks into a microphone; cut off, a red band lies over its mouth and the microphone is gone."""
    turn = (-5, 0, 0)
    statue("moai", turn=turn, bust=False)
    from mathutils import Vector
    if state == "cut":
        h, d = head_block()
        b = Block((-0.62, -0.95, -0.1), (0.62, 0.55, 1.1), STEP)
        x, y, z = b.x, b.y, b.z
        skin = placed(b, h, d, turn=turn, pivot=(0, 0.1, 0.1)) - F(0.035)
        tilt = z - F(0.475) - F(0.10) * (y + F(0.4))
        stage.solid("band", b, cross(skin, np.abs(tilt) - F(0.17), 0.02), stage.plain("band", "#e0301f", rough=0.55, coat=0.1))
        return
    hue = LIGHTS[state]
    body = stage.plain("body", "#1a1b1f", rough=0.45, coat=0.2)
    ring = stage.plain("ring", hue, rough=0.4, glow=0.8 if state != "none" else 0.0)
    mesh = stage.plain("mesh", "#a9adb5", rough=0.38, metal=0.9)
    k = 1.25 if near else 1.0
    top, foot = Vector((-0.02, -1.20, 0.70)), Vector((0.80, -1.50, -0.03))
    way = (top - foot).normalized()
    deg = [math.degrees(a) for a in way.to_track_quat("Z", "Y").to_euler()]
    bpy.ops.mesh.primitive_uv_sphere_add(segments=96, ring_count=48, radius=0.37 * k, location=top)
    bpy.context.object.data.materials.append(mesh)
    bpy.ops.object.shade_smooth()
    cylinder("ring", top - way * 0.34 * k, 0.33 * k, 0.16 * k, 0.035, ring, turn=deg)
    middle = (top - way * 0.40 * k + foot) / 2
    cylinder("handle", middle, 0.16 * k, (top - way * 0.40 * k - foot).length, 0.05, body, turn=deg, r2=0.26 * k)


def battery(state="live", level=0.62):
    """A cell of stone whose charge is jade; the terminal sits on its crown."""
    hues = {"live": ("#2fd08a", "#0c9a5c"), "low": ("#ff7a4d", "#d93c24"), "none": ("#c4c5c6", "#86888d")}[state]
    charge = stage.stone("charge", light=hues[0], dark=hues[1], grain=0.35, rough=0.32)
    item = statue("moai", turn=(0, 0, 0), bust=False)
    item.data.materials.append(charge)
    line = GROUND + level * (CROWN - GROUND)
    for face in item.data.polygons:
        face.material_index = 1 if face.center.z < line else 0
    steel = stage.plain("steel", "#9fa3ab", rough=0.35, metal=0.95)
    cylinder("terminal", (0, 0.0, 2.02), 0.30, 0.26, 0.05, steel)


def calendar():
    """A page of the calendar with a face of its own: its red band is the brow."""
    b = Block((-1.25, -1.05, -0.25), (1.25, 0.45, 2.35), STEP)
    page = box(b, (0, 0.08, 0.86), (1.05, 0.17, 1.02), 0.11)
    k = 1.20

    class Face:
        x, y, z = b.x / F(k), (b.y - F(0.34)) / F(k), (b.z - F(0.02)) / F(k)
    stage.solid("page", b, moai.features(Face, page / F(k), 0.0, chin=False) * F(k), grey())
    red = stage.plain("red", "#dd3321", rough=0.5, coat=0.12)
    smooth_box("band", (0, -0.10, 1.90), (2.20, 0.66, 0.50), 0.13, red)
    steel = stage.plain("steel", "#b9bcc3", rough=0.3, metal=0.95)
    for x in (-0.55, 0.55):
        bpy.ops.mesh.primitive_torus_add(major_radius=0.20, minor_radius=0.06, major_segments=64, minor_segments=24, location=(x, -0.06, 2.16), rotation=(0, math.pi / 2, 0))
        bpy.context.object.data.materials.append(steel)
        bpy.ops.object.shade_smooth()


def cast():
    """A head that comes out of the screen."""
    turn = (-5, 0, 0)
    statue("moai", at=(0, -0.50, 0.08), turn=turn, size=0.96, bust=False, foot=False)
    case = stage.plain("case", "#1d1e22", rough=0.45, coat=0.15)
    glass = stage.plain("glass", "#08a9c4", rough=0.45, glow=0.55)
    smooth_box("screen", (0, 0.14, 1.06), (2.70, 0.20, 1.78), 0.12, case)
    smooth_box("glass", (0, 0.04, 1.06), (2.44, 0.06, 1.52), 0.03, glass)
    smooth_box("neck", (0, 0.24, 0.06), (0.60, 0.16, 0.50), 0.05, case)
    smooth_box("foot", (0, 0.20, -0.22), (1.35, 0.66, 0.12), 0.055, case)


def killterminal():
    """A head of black basalt whose eyes are a prompt."""
    turn = (0, 0, 0)
    statue("moai", turn=turn, bust=False, material=basalt())
    glow = stage.plain("glow", "#3fe070", rough=0.4, glow=2.2)
    for a, c in (((-0.325, -0.51, 1.400), (-0.140, -0.52, 1.30)), ((-0.140, -0.52, 1.30), (-0.325, -0.51, 1.200))):
        b = Block((-0.44, -0.64, 1.10), (-0.06, -0.36, 1.50), 0.006)
        stage.solid("prompt", b, whole(b, rod(b, a, c, 0.042)), glow)
    b = Block((0.08, -0.64, 1.10), (0.46, -0.36, 1.32), 0.006)
    stage.solid("cursor", b, whole(b, rod(b, (0.150, -0.51, 1.215), (0.360, -0.50, 1.215), 0.042)), glow)


POINTER = [(-0.30, 0.52), (0.44, -0.02), (0.11, -0.07), (0.29, -0.40), (0.10, -0.50), (-0.08, -0.17), (-0.30, -0.41)]


def multidesk():
    """Two that share one pointer. Cast does this today; the statue stands where the old program is still installed."""
    for at in ((0.62, 0.42, 0), (-0.52, -0.30, 0)):
        with apart():
            statue("moai", at=at, turn=(-6, 0, 0), bust=False)
    with apart():
        dark = stage.plain("rim", "#1a1b1f", rough=0.5, coat=0.1)
        wide = [(x * 1.34 + 0.01, z * 1.26 + 0.01) for x, z in POINTER]
        plate("rim", wide, (1.02, -1.30, 0.42), 0.16, 0.05, dark, turn=(0, 0, 24))
        plate("pointer", POINTER, (1.02 + 0.03, -1.30 - 0.07, 0.42), 0.20, 0.06, stage.plain("yellow", "#f5b31f", rough=0.5, coat=0.1), turn=(0, 0, 24))


ALL = {"noah": noah, "chat": chat, "deck": deck, "workspace": workspace, "keeptang": keeptang, "microphone": microphone, "battery": battery, "calendar": calendar, "cast": cast, "killterminal": killterminal, "multidesk": multidesk}


LAMPS = [
    ((-3.4, -4.2, 5.4), (0, -0.2, 0.9), 1.5, 760, "#fff4e6"),
    ((4.6, -3.0, 1.6), (0, 0, 0.9), 3.5, 62, "#dbe4f4"),
    ((3.2, 3.2, 3.6), (0, 0, 1.2), 1.1, 560, "#f2f5ff"),
]


def lights():
    """One set of lights for all: the day falls on the face, the side of the head lies in the shade."""
    stage.sky("#c9d2e0", 0.30, "#3b3734")
    for group in _groups or [None]:
        for lamp in LAMPS:
            item = stage.light(*lamp)
            if group:
                item.light_linking.receiver_collection = group
                item.light_linking.blocker_collection = group


def frame(turn):
    """How wide and high the statue is when it is looked at from there, and the middle of it: ((x, y, z), wide, high)."""
    a = math.radians(turn)
    right = np.array([math.cos(a), math.sin(a), 0.0])
    graph = bpy.context.evaluated_depsgraph_get()
    low, high = np.array([1e9, 1e9]), np.array([-1e9, -1e9])
    for item in bpy.context.scene.objects:
        if item.type not in ("MESH", "CURVE", "FONT"):
            continue
        seen = item.evaluated_get(graph)
        mesh = seen.to_mesh()
        v = np.empty(len(mesh.vertices) * 3, np.float32)
        mesh.vertices.foreach_get("co", v)
        m = np.array(seen.matrix_world)
        v = v.reshape(-1, 3) @ m[:3, :3].T + m[:3, 3]
        flat = np.stack([v @ right, v[:, 2]], 1)
        low, high = np.minimum(low, flat.min(0)), np.maximum(high, flat.max(0))
        seen.to_mesh_clear()
    wide, tall = high - low
    middle = (low + high) / 2
    return tuple(right * middle[0] + np.array([0, 0, middle[1]])), float(wide), float(tall)


def fresh():
    """An empty scene for the next statue."""
    stage.clean()
    _groups.clear()
