# Blender texture bake guide

How to turn a model with several textures into a model with one picture, by hand in Blender. The example is Kiki from Animal Crossing: New Leaf. She has four parts (body, eyes, mouth, shirt), each with its own texture.

Written for Blender 4.5 LTS. Every step was tested on Kiki, and she looked the same before and after.

There are three ways to do this:

| | You need | Opens | Gives you |
|---|---|---|---|
| [The exe](#the-exe) | Windows 10 or 11, nothing else | `.dae` | picture + `.dae` |
| [The script](#the-script) | Blender | `.dae`, `.fbx`, `.obj`, `.glb`, `.gltf` | picture + `.fbx` + `.blend` |
| By hand, steps 1 to 9 | Blender | anything Blender opens | whatever you export |

> [!NOTE]
> **Already have the model in Blender with its textures showing?**
>
> Start at step 2. If she looks very dark, that is only the viewport lighting. It does not affect the bake.

---

## 1. Import the model

1. Keep the `.dae` in the same folder as its PNG files. Kiki needs `b0.png`, `e.0.png`, `m.0.png` and `cloth.png`.
2. In a new Blender scene, press `A` and then `Delete` to remove the cube, camera and light.
3. Go to **File > Import > Collada (.dae)** and pick the model.
4. Press `Z` and choose **Material Preview**. You should see the textures. Pink means a PNG is missing or has the wrong name.

> [!WARNING]
> **Blender 5 cannot open `.dae` files**
>
> Use Blender 4.5 LTS for the import.

---

## 2. Give every part the same UV map name

A UV map tells Blender which bit of the picture goes where on the model. Each part comes in with a different UV map name, and that breaks the textures when you join them.

1. Click the body.
2. On the right, open the **Data** tab (green triangle) and open **UV Maps**.
3. Double-click the name and change it to `UVMap`.
4. Do the same for the eyes, mouth and shirt.

It looks like this before you rename it:

![uv name](images/kiki-bake-1-uv-name.png)

---

## 3. Join the parts

1. Click the body, then hold `Shift` and click the eyes, mouth and shirt. Do not select the bones.
2. With the mouse over the 3D view, press `Ctrl+J`.

Kiki is now one object and should look the same as before. If her textures are scrambled, press `Ctrl+Z` and check the names from step 2.

---

## 4. Add a second UV map for the new picture

1. In **UV Maps**, press **+**.
2. Rename the new one to `Atlas`.
3. Click `Atlas` so it is highlighted in blue.
4. Leave the camera icon switched on for `UVMap`.

![atlas uv](images/kiki-bake-2-atlas-uv.png)

This matters: Blender reads the old textures through the map with the camera, and paints the new picture using the highlighted map.

Now spread the model out over the new map:

1. With the mouse over the 3D view, press `Tab` to enter Edit Mode.
2. Press `A` to select everything.
3. Press `U` and choose **Smart UV Project**.
4. Set **Island Margin** to `0.01` and confirm.
5. Press `Tab` to go back to Object Mode.

---

## 5. Make the empty picture

1. Open the **Shading** tab at the top of the window. The nodes are in the bottom half.
2. Press `Shift+A` and add **Texture > Image Texture**.
3. On that node, press **New**. Name it `atlas`, set width and height to `1024`, and confirm.
4. Do not connect it to anything.
5. Select the node and press `Ctrl+C`.
6. Use the **Slot 1** menu above the nodes to go to Slot 2, and press `Ctrl+V`. Repeat for Slots 3 and 4.
7. Go through all four slots once more and click the `atlas` node in each, so it has a white outline.

![node](images/kiki-bake-3-node.png)

Blender bakes into the selected image node of each material. If a different node is selected, it can overwrite the wrong picture.

---

## 6. Bake

1. Go back to the **Layout** tab and click Kiki so she is selected.
2. Open the **Render** tab on the right (the camera back icon).
3. Set **Render Engine** to **Cycles**.
4. Open **Bake** and copy these settings:

| Setting | Value |
|---|---|
| Bake Type | Diffuse |
| Direct | off |
| Indirect | off |
| Color | on |
| Selected to Active | off |
| Margin > Size | 8 px |

![bake settings](images/kiki-bake-4-bake-settings.png)

5. Press **Bake**. It should only take a moment.

---

## 7. Save the picture

Blender does not save the baked picture for you. If you close it now, the picture is gone.

1. Open the **UV Editing** tab.
2. In the left half, pick `atlas` from the image menu at the top.
3. Go to **Image > Save As** and save it as a PNG.

It should look something like this. The lines are the UV map and are not part of the picture.

![result](images/kiki-bake-5-result.png)

---

## 8. Use the new picture on the model

1. In **UV Maps**, select `UVMap` and press **-** to delete it. Only `Atlas` stays.
2. Open the **Material** tab (red ball) and press **-** until all four materials are gone.
3. Press **+**, then **New**. Name it `baked`.
4. In the **Shading** tab, add an **Image Texture** node and pick `atlas` from its image menu.
5. Connect its **Color** dot to **Base Color**.

![new material](images/kiki-bake-6-new-material.png)

Kiki should look the same as when you started, now with one material and one picture:

![final](images/kiki-bake-7-final.png)

---

## 9. Export

1. Save your work with **File > Save As**.
2. Go to **File > Export > FBX**.
3. In the export options, open **Armature** and turn off **Add Leaf Bones**. Otherwise Blender adds extra bones.

---

## Problems

| You see | Fix |
|---|---|
| Model is pink | A PNG is missing or has the wrong name (step 1) |
| Model looks very dark | Viewport lighting. Press `Z` and choose Material Preview |
| Textures scrambled after joining | The UV maps had different names (step 2) |
| Baked picture is black | Turn off Direct and Indirect, and set Metallic to 0 in each material |
| "No active image found" | One of the four materials has no selected `atlas` node (step 5) |
| "Circular dependency" | The `atlas` node was connected before baking. Disconnect it |
| New picture is scrambled | `Atlas` was not highlighted, or the camera icon was not on `UVMap` (step 4) |
| No Bake panel | Render Engine is not set to Cycles (step 6) |
| Thin lines on the model | Raise the Margin and bake again |

---

## The exe

1. Download `bake-atlas.exe` from [Releases](../../releases/latest).
2. Keep your `.dae` in the same folder as its textures.
3. Drag the `.dae` onto `bake-atlas.exe`. You can drag several at once.

You do not need Blender, Python or the C++ redistributable. The results go in a `baked` folder next to the model and replace older copies there:

- `<model>_atlas.png`: the single picture
- `<model>_baked.dae`: the model using that picture, bones included

Keep those two files together. The model keeps its separate parts, but they all share one material and one picture.

Windows may show "Windows protected your PC" the first time, because the exe is not signed. Choose **More info > Run anyway**, or build it yourself with `cargo build --release`.

The picture is 1024 x 1024. For other sizes, use a terminal:

```
bake-atlas.exe model.dae --size 2048 --margin 16 --out some-folder
```

It bakes color only. Blender 5 cannot open `.dae` files, so use Blender 4.5 LTS if you want to open the result there.

### How the exe works

A `.dae` is a text file. It lists the shape, the bones, which texture each part uses, and the UVs: the numbers that say which spot of the texture goes on which corner of the model. The exe changes the UVs and textures, and leaves the rest alone.

1. **Read the model.** It finds every material and the texture or plain color behind it. If a texture file is missing, it stops and names the file.
2. **Divide the picture into a grid.** Every material gets one square. Kiki has four materials, so her picture is a 2 x 2 grid.
3. **Copy each texture into its square.** Textures are scaled to fit. If a model repeats a texture, the repeats are drawn too. Each square gets an 8 pixel border, so colors from one square do not leak into the next.
4. **Move the UVs.** Each UV is shrunk and shifted so it points at the same spot as before, now inside its square.
5. **Write the new model.** All materials are replaced by one that uses the new picture. The original files are not changed.

This is not the same as baking in Blender. Blender unfolds the model again and paints the colors onto the new layout. The exe keeps the old layout and moves the textures together. The model looks the same either way, but the two pictures look different, so do not mix the picture from one with the model from the other.

The code is in `src`: `dae.rs` reads and rewrites the model, `atlas.rs` makes the picture, and `main.rs` handles files and options.

---

## The script

`bake_atlas.py` does steps 1 to 9 for you inside Blender. You need Blender and this file. You do not need to install Python, Blender has its own.

```
blender -b --python-exit-code 1 -P bake_atlas.py -- "path/to/model.dae"
```

If your terminal does not know `blender`, use the full path. In PowerShell:

```powershell
& "C:\Program Files\Blender Foundation\Blender 4.5\blender.exe" -b --python-exit-code 1 -P bake_atlas.py -- "path\to\model.dae"
```

It opens `.dae`, `.fbx`, `.obj`, `.glb` and `.gltf` files. The results go in a `baked` folder next to the model and replace older copies there:

- `<model>_atlas.png`: the single picture
- `<model>_baked.fbx`: the model using that picture, bones included
- `<model>_baked.blend`: the same, to open in Blender

| Option | Default | What it does |
|---|---|---|
| `--out FOLDER` | `baked` next to the model | Where the results go |
| `--size 2048` | `1024` | Width and height of the picture |
| `--margin 16` | `8` | Pixels painted past each edge, raise it if you see thin lines |

It bakes color only. Transparency, normal maps and shine maps are not included.

To check that it works with your Blender version, run `blender -b --python-exit-code 1 -P test_bake.py`. It prints `OK`.

---

Kiki and Animal Crossing belong to Nintendo. This repo does not include the model or its textures.
