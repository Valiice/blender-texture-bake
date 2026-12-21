"""Bake every texture of a model into one picture and one material.

blender -b --python-exit-code 1 -P bake_atlas.py -- model.dae [--out FOLDER] [--size 1024] [--margin 8]
"""
import argparse
import sys
import xml.etree.ElementTree as ET
from pathlib import Path
from urllib.parse import unquote

import bpy

IMPORTERS = {
    ".dae": lambda p: bpy.ops.wm.collada_import(filepath=p),
    ".fbx": lambda p: bpy.ops.import_scene.fbx(filepath=p),
    ".obj": lambda p: bpy.ops.wm.obj_import(filepath=p),
    ".glb": lambda p: bpy.ops.import_scene.gltf(filepath=p),
    ".gltf": lambda p: bpy.ops.import_scene.gltf(filepath=p),
}
COLLADA = "{http://www.collada.org/2005/11/COLLADASchema}"


def parse_args():
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    parser = argparse.ArgumentParser(prog="bake_atlas.py", description="Bake a model's textures into one picture.")
    parser.add_argument("model", type=Path, help=", ".join(IMPORTERS))
    parser.add_argument("--out", type=Path, help="output folder (default: 'baked' next to the model)")
    parser.add_argument("--size", type=int, default=1024, help="picture width and height in pixels")
    parser.add_argument("--margin", type=int, default=8, help="pixels painted past each edge")
    args = parser.parse_args(argv)
    args.model = args.model.resolve()
    args.out = (args.out or args.model.parent / "baked").resolve()
    if not args.model.is_file():
        parser.error(f"file not found: {args.model}")
    if args.model.suffix.lower() not in IMPORTERS:
        parser.error(f"unsupported format {args.model.suffix}, use one of: {', '.join(IMPORTERS)}")
    if args.size < 1 or args.margin < 0:
        parser.error("--size must be at least 1 and --margin at least 0")
    return args


def missing_dae_textures(dae):
    """Blender drops missing .dae textures silently, so read the file itself."""
    root = ET.parse(dae).getroot()
    files = {i.get("id"): i.findtext(f"{COLLADA}init_from") for i in root.iter(f"{COLLADA}image")}
    used = {s.findtext(f"{COLLADA}init_from") for s in root.iter(f"{COLLADA}surface")}
    paths = {unquote(files[u]).removeprefix("file:///") for u in used if files.get(u)}
    return sorted(p for p in paths if not (dae.parent / p).is_file())


def import_model(path):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    suffix = path.suffix.lower()
    if suffix == ".dae":
        if bpy.app.version >= (5, 0, 0):
            sys.exit("Blender 5 cannot open .dae files, use Blender 4.5 LTS")
        missing = missing_dae_textures(path)
        if missing:
            sys.exit(f"Missing textures, put them in {path.parent}: {', '.join(missing)}")
    IMPORTERS[suffix](str(path))
    missing = [i.name for i in bpy.data.images if i.source == "FILE" and not i.size[0]]
    if missing:
        sys.exit(f"Missing or unreadable textures: {', '.join(missing)}")


def join_meshes():
    meshes = [o for o in bpy.context.scene.objects if o.type == "MESH" and o.data.polygons]
    if not meshes:
        sys.exit("No mesh found in the model")
    bpy.ops.object.select_all(action="DESELECT")
    for o in meshes:
        o.hide_set(False)
        o.select_set(True)
        # Joining matches UV maps by name, different names scramble the textures.
        source = next((u for u in o.data.uv_layers if u.active_render), None) or o.data.uv_layers.new()
        source.name = "source"
    bpy.context.view_layer.objects.active = meshes[0]
    bpy.ops.object.make_single_user(object=True, obdata=True)
    if len(meshes) > 1:
        bpy.ops.object.join()
    return bpy.context.view_layer.objects.active


def add_atlas_uv(obj):
    uvs = obj.data.uv_layers
    uvs["source"].active_render = True
    uvs.active = uvs.new(name="Atlas")
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.reveal()
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(island_margin=0.01)
    bpy.ops.object.mode_set(mode="OBJECT")


def prepare_materials(obj, image):
    """Select the empty picture in every material, Blender bakes into the selected image node."""
    if not obj.data.materials:
        obj.data.materials.append(None)
    for slot in obj.material_slots:
        if not slot.material:
            slot.material = bpy.data.materials.new("plain")
        slot.material.use_nodes = True
        nodes = slot.material.node_tree.nodes
        for node in nodes:
            node.select = False
            if node.type == "BSDF_PRINCIPLED":
                # Metal has no diffuse color and would bake black.
                metallic = node.inputs["Metallic"]
                for link in list(metallic.links):
                    slot.material.node_tree.links.remove(link)
                metallic.default_value = 0
        target = nodes.new("ShaderNodeTexImage")
        target.image = image
        target.select = True
        nodes.active = target


def bake(image, png, margin):
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 1
    bpy.ops.object.bake(type="DIFFUSE", pass_filter={"COLOR"}, margin=margin)
    image.filepath_raw = str(png)
    image.file_format = "PNG"
    image.save()


def use_atlas(obj, image):
    for name in [u.name for u in obj.data.uv_layers if u.name != "Atlas"]:
        obj.data.uv_layers.remove(obj.data.uv_layers[name])
    material = bpy.data.materials.new("baked")
    material.use_nodes = True
    tree = material.node_tree
    texture = tree.nodes.new("ShaderNodeTexImage")
    texture.image = image
    shader = next(n for n in tree.nodes if n.type == "BSDF_PRINCIPLED")
    texture.location = (shader.location.x - 340, shader.location.y)
    tree.links.new(texture.outputs["Color"], shader.inputs["Base Color"])
    obj.data.materials.clear()
    obj.data.materials.append(material)


def main():
    args = parse_args()
    import_model(args.model)
    obj = join_meshes()
    add_atlas_uv(obj)
    image = bpy.data.images.new("atlas", args.size, args.size)
    prepare_materials(obj, image)

    args.out.mkdir(parents=True, exist_ok=True)
    base = args.out / args.model.stem
    bake(image, f"{base}_atlas.png", args.margin)
    use_atlas(obj, image)
    # TexTools (FFXIV) skips every mesh whose name does not end in a group and part number.
    obj.name = f"{args.model.stem} Part 0.0"
    bpy.ops.wm.save_as_mainfile(filepath=f"{base}_baked.blend")
    bpy.ops.export_scene.fbx(filepath=f"{base}_baked.fbx", add_leaf_bones=False, path_mode="COPY", embed_textures=True)
    print("Done:", args.out)


main()
