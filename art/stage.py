"""Blender's side: a solid becomes a mesh, gets its stone, its light and its picture."""
import ctypes
import math
import sys
import bpy
import numpy as np
import openvdb


def quiet():
    """This may take all the processor nobody else wants, and no more."""
    try:
        k = ctypes.windll.kernel32
        k.GetCurrentProcess.restype = ctypes.c_void_p
        k.SetPriorityClass(ctypes.c_void_p(k.GetCurrentProcess()), 0x40)
    except (AttributeError, OSError):
        pass


def clean():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def solid(name, block, d, material=None, flat=False):
    """The surface where the distance is 0, as an object."""
    d = np.clip(np.asarray(d, np.float32), -4 * block.step, 4 * block.step)
    d = np.broadcast_to(d, block.shape)
    grid = openvdb.FloatGrid(4 * block.step)
    # A copy, since what was only broadcast may not be written to, and OpenVDB refuses such an array.
    grid.copyFromArray(np.array(d, np.float32, order="C"))
    points, tris, quads = grid.convertToPolygons(0.0, 0.0)
    verts = points * block.step + block.low
    mesh = bpy.data.meshes.new(name)
    # OpenVDB winds its faces the other way round.
    faces = [tuple(reversed(f)) for f in quads.tolist()] + [tuple(reversed(f)) for f in tris.tolist()]
    mesh.from_pydata(verts.tolist(), [], faces)
    mesh.update()
    if not flat:
        mesh.shade_smooth()
    item = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(item)
    if material:
        mesh.materials.append(material)
    return item


def rgb(hex_, a=1.0):
    def lin(c):
        c /= 255
        return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4
    h = hex_.lstrip("#")
    return tuple(lin(int(h[i:i + 2], 16)) for i in (0, 2, 4)) + (a,)


class Nodes:
    def __init__(self, material):
        material.use_nodes = True
        self.tree = material.node_tree
        self.tree.nodes.clear()

    def add(self, kind, **values):
        node = self.tree.nodes.new(kind)
        for key, value in values.items():
            if key.startswith("in_"):
                node.inputs[key[3:].replace("_", " ")].default_value = value
            else:
                setattr(node, key, value)
        return node

    def link(self, a, b):
        self.tree.links.new(a, b)


def stone(name="stone", light="#a9a7a3", dark="#77756f", grain=1.0, rough=0.78, seed=0.0):
    """Smooth grey stone: fine grain, faint clouds, edges worn a little lighter and hollows a little darker."""
    m = bpy.data.materials.new(name)
    n = Nodes(m)
    out = n.add("ShaderNodeOutputMaterial")
    bsdf = n.add("ShaderNodeBsdfPrincipled", in_Roughness=rough)
    bsdf.inputs["Specular IOR Level"].default_value = 0.35
    n.link(bsdf.outputs[0], out.inputs[0])
    where = n.add("ShaderNodeTexCoord")
    clouds = n.add("ShaderNodeTexNoise", noise_dimensions="4D", in_Scale=1.9, in_Detail=6.0, in_Roughness=0.62, in_W=seed)
    n.link(where.outputs["Object"], clouds.inputs["Vector"])
    speck = n.add("ShaderNodeTexNoise", noise_dimensions="4D", in_Scale=62.0, in_Detail=3.0, in_Roughness=0.7, in_W=seed + 3)
    n.link(where.outputs["Object"], speck.inputs["Vector"])
    tone = n.add("ShaderNodeMapRange", in_From_Min=0.32, in_From_Max=0.68)
    n.link(clouds.outputs[0], tone.inputs["Value"])
    mix = n.add("ShaderNodeMix", data_type="RGBA")
    mix.inputs["A"].default_value = rgb(dark)
    mix.inputs["B"].default_value = rgb(light)
    # Worn edges and deep hollows.
    worn = n.add("ShaderNodeNewGeometry")
    edge = n.add("ShaderNodeMapRange", in_From_Min=0.47, in_From_Max=0.56, in_To_Min=-0.35, in_To_Max=0.55)
    n.link(worn.outputs["Pointiness"], edge.inputs["Value"])
    both = n.add("ShaderNodeMath", operation="ADD", use_clamp=True)
    half = n.add("ShaderNodeMath", operation="MULTIPLY_ADD")
    half.inputs[1].default_value = 0.55
    half.inputs[2].default_value = 0.22
    n.link(tone.outputs[0], half.inputs[0])
    n.link(half.outputs[0], both.inputs[0])
    n.link(edge.outputs[0], both.inputs[1])
    grainy = n.add("ShaderNodeMath", operation="MULTIPLY_ADD")
    grainy.inputs[1].default_value = 0.55 * grain
    grainy.inputs[2].default_value = -0.275 * grain
    n.link(speck.outputs[0], grainy.inputs[0])
    total = n.add("ShaderNodeMath", operation="ADD", use_clamp=True)
    n.link(both.outputs[0], total.inputs[0])
    n.link(grainy.outputs[0], total.inputs[1])
    n.link(total.outputs[0], mix.inputs["Factor"])
    n.link(mix.outputs["Result"], bsdf.inputs["Base Color"])
    # Pores and the strokes of the tool, hardly to be seen.
    pits = n.add("ShaderNodeTexVoronoi", voronoi_dimensions="3D", feature="F1", in_Scale=26.0)
    n.link(where.outputs["Object"], pits.inputs["Vector"])
    hole = n.add("ShaderNodeMapRange", in_From_Min=0.0, in_From_Max=0.16, in_To_Min=0.0, in_To_Max=1.0)
    n.link(pits.outputs["Distance"], hole.inputs["Value"])
    some = n.add("ShaderNodeTexNoise", noise_dimensions="4D", in_Scale=7.0, in_Detail=2.0, in_W=seed + 9)
    n.link(where.outputs["Object"], some.inputs["Vector"])
    few = n.add("ShaderNodeMapRange", in_From_Min=0.52, in_From_Max=0.62)
    n.link(some.outputs[0], few.inputs["Value"])
    depth = n.add("ShaderNodeMix", data_type="FLOAT")
    depth.inputs[2].default_value = 1.0
    n.link(few.outputs[0], depth.inputs["Factor"])
    n.link(hole.outputs[0], depth.inputs[3])
    first = n.add("ShaderNodeBump", in_Strength=0.35 * grain, in_Distance=0.02)
    n.link(depth.outputs[0], first.inputs["Height"])
    second = n.add("ShaderNodeBump", in_Strength=0.16 * grain, in_Distance=0.012)
    n.link(speck.outputs[0], second.inputs["Height"])
    n.link(first.outputs[0], second.inputs["Normal"])
    n.link(second.outputs[0], bsdf.inputs["Normal"])
    return m


def plain(name, colour, rough=0.4, metal=0.0, coat=0.0, glow=0.0, spec=0.5):
    m = bpy.data.materials.new(name)
    n = Nodes(m)
    out = n.add("ShaderNodeOutputMaterial")
    bsdf = n.add("ShaderNodeBsdfPrincipled", in_Roughness=rough, in_Metallic=metal)
    bsdf.inputs["Base Color"].default_value = rgb(colour)
    bsdf.inputs["Specular IOR Level"].default_value = spec
    bsdf.inputs["Coat Weight"].default_value = coat
    bsdf.inputs["Coat Roughness"].default_value = 0.12
    if glow:
        bsdf.inputs["Emission Color"].default_value = rgb(colour)
        bsdf.inputs["Emission Strength"].default_value = glow
    n.link(bsdf.outputs[0], out.inputs[0])
    return m


def aim(item, at):
    from mathutils import Vector
    item.rotation_euler = (Vector(at) - item.location).to_track_quat("-Z", "Y").to_euler()


def light(where, at, size, watts, colour="#ffffff", shape="DISK"):
    data = bpy.data.lights.new("light", "AREA")
    data.shape, data.size, data.energy, data.color = shape, size, watts, rgb(colour)[:3]
    item = bpy.data.objects.new("light", data)
    item.location = where
    bpy.context.scene.collection.objects.link(item)
    aim(item, at)
    return item


def sky(colour="#aab4c4", strength=0.35, low="#4a443e"):
    world = bpy.data.worlds.new("sky")
    bpy.context.scene.world = world
    world.use_nodes = True
    t = world.node_tree
    t.nodes.clear()
    out, back = t.nodes.new("ShaderNodeOutputWorld"), t.nodes.new("ShaderNodeBackground")
    where, split = t.nodes.new("ShaderNodeTexCoord"), t.nodes.new("ShaderNodeSeparateXYZ")
    ramp = t.nodes.new("ShaderNodeValToRGB")
    span = t.nodes.new("ShaderNodeMapRange")
    span.inputs["From Min"].default_value = -1
    t.links.new(where.outputs["Generated"], split.inputs[0])
    t.links.new(split.outputs["Z"], span.inputs["Value"])
    t.links.new(span.outputs[0], ramp.inputs[0])
    ramp.color_ramp.elements[0].color, ramp.color_ramp.elements[1].color = rgb(low), rgb(colour)
    ramp.color_ramp.elements[0].position, ramp.color_ramp.elements[1].position = 0.35, 0.72
    t.links.new(ramp.outputs[0], back.inputs[0])
    back.inputs[1].default_value = strength
    t.links.new(back.outputs[0], out.inputs[0])


def camera(at, turn=32.0, lift=-4.0, far=9.0, lens=85.0, size=None):
    """Looks at a point from `turn` degrees beside the face and `lift` degrees above it."""
    data = bpy.data.cameras.new("camera")
    data.lens = lens
    if size:
        data.type, data.ortho_scale = "ORTHO", size
    item = bpy.data.objects.new("camera", data)
    a, e = math.radians(turn), math.radians(lift)
    item.location = (at[0] + far * math.sin(a) * math.cos(e), at[1] - far * math.cos(a) * math.cos(e), at[2] + far * math.sin(e))
    bpy.context.scene.collection.objects.link(item)
    aim(item, at)
    bpy.context.scene.camera = item
    return item


def shoot(path, wide=800, high=None, samples=64, gpu=True, look="None", exposure=0.0, view="Khronos PBR Neutral"):
    s = bpy.context.scene
    s.render.engine = "CYCLES"
    c = s.cycles
    c.samples, c.use_denoising, c.denoiser = samples, True, "OPENIMAGEDENOISE"
    c.denoising_input_passes = "RGB_ALBEDO_NORMAL"
    c.max_bounces, c.diffuse_bounces = 6, 4
    c.use_adaptive_sampling, c.adaptive_threshold = True, 0.02
    if gpu:
        prefs = bpy.context.preferences.addons["cycles"].preferences
        prefs.compute_device_type = "OPTIX"
        prefs.get_devices()
        for device in prefs.devices:
            device.use = device.type == "OPTIX"
        c.device = "GPU" if any(d.use for d in prefs.devices) else "CPU"
    s.render.film_transparent = True
    s.render.resolution_x, s.render.resolution_y, s.render.resolution_percentage = wide, high or wide, 100
    s.render.image_settings.file_format, s.render.image_settings.color_mode = "PNG", "RGBA"
    s.render.image_settings.color_depth = "16"
    s.view_settings.view_transform = view
    s.view_settings.look = look
    s.view_settings.exposure = exposure
    s.render.filepath = path
    bpy.ops.render.render(write_still=True)


def arguments():
    return sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
