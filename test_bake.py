"""Self-check: blender -b --python-exit-code 1 -P test_bake.py"""
import subprocess
import tempfile
from pathlib import Path

import bpy

SCRIPT = Path(__file__).with_name("bake_atlas.py")
COLORS = {"red": (1, 0, 0, 1), "green": (0, 1, 0, 1), "blue": (0, 0, 1, 1)}


def textured_plane(folder, name, color, x, metallic):
    image = bpy.data.images.new(name, 8, 8)
    image.pixels = color * 64
    image.filepath_raw = str(folder / f"{name}.png")
    image.file_format = "PNG"
    image.save()
    material = bpy.data.materials.new(name)
    material.use_nodes = True
    tree = material.node_tree
    texture = tree.nodes.new("ShaderNodeTexImage")
    texture.image = image
    shader = next(n for n in tree.nodes if n.type == "BSDF_PRINCIPLED")
    shader.inputs["Metallic"].default_value = metallic
    tree.links.new(texture.outputs["Color"], shader.inputs["Base Color"])
    bpy.ops.mesh.primitive_plane_add(location=(x, 0, 0))
    plane = bpy.context.object
    plane.data.uv_layers[0].name = f"uv_{name}"
    for loop in plane.data.uv_layers[0].data:
        loop.uv = loop.uv * 3  # repeats, and every part has its own UV map name
    plane.data.materials.append(material)


def color_at(image, u, v):
    w, h = image.size
    start = (int(v * h) * w + int(u * w)) * 4
    return tuple(round(c) for c in image.pixels[start:start + 4])


with tempfile.TemporaryDirectory() as tmp:
    folder = Path(tmp)
    bpy.ops.wm.read_factory_settings(use_empty=True)
    for n, (name, color) in enumerate(COLORS.items()):
        textured_plane(folder, name, color, n * 3, metallic=n % 2)
    bpy.ops.export_scene.gltf(filepath=str(folder / "model.glb"))
    subprocess.run([bpy.app.binary_path, "-b", "--python-exit-code", "1", "-P", str(SCRIPT), "--",
                    str(folder / "model.glb"), "--size", "256"], check=True, stdout=subprocess.DEVNULL)

    bpy.ops.wm.open_mainfile(filepath=str(folder / "baked" / "model_baked.blend"))
    mesh, = [o for o in bpy.data.objects if o.type == "MESH"]
    assert mesh.name == "model Part 0.0", mesh.name
    assert len(mesh.data.materials) == 1 and [u.name for u in mesh.data.uv_layers] == ["Atlas"]
    atlas = bpy.data.images.load(str(folder / "baked" / "model_atlas.png"))
    assert tuple(atlas.size) == (256, 256)
    seen = []
    for face in sorted(mesh.data.polygons, key=lambda f: f.center.x):
        uvs = [mesh.data.uv_layers[0].data[i].uv for i in face.loop_indices]
        seen.append(color_at(atlas, sum(u.x for u in uvs) / len(uvs), sum(u.y for u in uvs) / len(uvs)))
    # glTF splits each plane into two triangles, so drop repeats.
    assert list(dict.fromkeys(seen)) == list(COLORS.values()), seen
    bpy.ops.wm.read_factory_settings(use_empty=True)
print("OK")
