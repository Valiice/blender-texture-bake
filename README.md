# Blender texture bake guide

How to turn a model with several textures into a model with one picture, by hand in Blender. The example is Kiki from Animal Crossing: New Leaf. She has four parts (body, eyes, mouth, shirt), each with its own texture.

Written for Blender 4.5 LTS. Steps 1 to 9 were tested on Kiki, and she looked the same before and after.

**Using the Switch version of Kiki?** See [Kiki from New Horizons](NEW-HORIZONS.md). That model has six shirts, normal maps and more bones.

There are three ways to do this. To put the result in FFXIV, go to [Use it in FFXIV](#use-it-in-ffxiv).

| | You need | Opens | Gives you |
|---|---|---|---|
| [The exe](#the-exe) | Windows 10 or 11, nothing else | `.dae` | picture + `.fbx` + `.dae` + blank FFXIV textures |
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
4. If the model is for FFXIV, first give it a name that ends in `0.0`, such as `Kiki Part 0.0`. TexTools skips it otherwise.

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
- `<model>_baked.fbx`: the model using that picture, bones included. It is one mesh with one material. Blender and TexTools both open it
- `<model>_baked.dae`: the same model in its old format, still in separate parts
- `<model>_normal.png`, `<model>_mask.png`, `<model>_index.png`: blank textures for [FFXIV](#use-it-in-ffxiv). You can ignore them for anything else

Keep these files together. There is no `.blend`, only Blender can make those: open the `.fbx` and save it.

Windows may show "Windows protected your PC" the first time, because the exe is not signed. Choose **More info > Run anyway**, or build it yourself with `cargo build --release`.

The picture is 1024 x 1024. For other sizes, use a terminal:

```
bake-atlas.exe model.dae --size 2048 --margin 16 --out some-folder
```

It bakes color only. Blender 5 cannot open `.dae` files, so open the `.fbx` there.

### How the exe works

A `.dae` is a text file. It lists the shape, the bones, which texture each part uses, and the UVs: the numbers that say which spot of the texture goes on which corner of the model. The exe changes the UVs and textures, and leaves the rest alone.

1. **Read the model.** It finds every material and the texture or plain color behind it. If a texture file is missing, it stops and names the file.
2. **Divide the picture into a grid.** Every material gets one square. Kiki has four materials, so her picture is a 2 x 2 grid:

   ![picture from the exe](images/kiki-exe-picture.png)

3. **Copy each texture into its square.** Textures are scaled to fit. If a model repeats a texture, the repeats are drawn too. Each square gets an 8 pixel border, so colors from one square do not leak into the next.
4. **Move the UVs.** Each UV is shrunk and shifted so it points at the same spot as before, now inside its square.
5. **Write the new `.dae`.** All materials are replaced by one that uses the new picture. The original files are not changed.
6. **Write the `.fbx`.** All parts become one mesh made of triangles, with the same bones and weights as the original.

This is not the same as baking in Blender. Blender unfolds the model again and paints the colors onto the new layout. The exe keeps the old layout and moves the textures together. The model looks the same either way, but the two pictures look different, so do not mix the picture from one with the model from the other.

The code is in `src`: `dae.rs` reads and rewrites the model, `atlas.rs` makes the picture, `scene.rs` collects the shape and bones (with the math in `matrix.rs`), `fbx.rs` writes the `.fbx`, and `main.rs` handles files and options.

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

## Use it in FFXIV

This turns a baked model into a full body mod on the Toad Suit. It works for any model with a head, body, arms and legs. Kiki on a Lalafell is the example, so **her numbers are only examples**: follow the steps and use the numbers that fit your model.

You need TexTools, Blender 4.5 and Penumbra. You only need the Toad Suit (body), not the Toad Head.

First pick how your model should fit. If its shape is close to a person, both ways give nearly the same result.

| | Fit the player's body | Keep the original shape |
|---|---|---|
| What you do | stretch arms and legs until they match the player | only change the size and lower the arms |
| Movement | follows the player closely | the more the shape differs, the odder big moves look, like kicks and sitting |
| Kiki on a Lalafell | "long legs", 1.3 m with ears | "short legs", 1.6 m with ears |

Only Kiki was tested: the Blender steps were done with her numbers and TexTools accepted the result.

![result](images/kiki-ffxiv-6-result.png)

From left to right: Lalafell with long legs, Lalafell with short legs, Miqo'te with long legs, Miqo'te with short legs.

### A. Get the Toad Suit

1. In TexTools, search for **Toad Suit** and open its model. Pick the race you want to replace. Kiki uses Lalafell (`c1101`), and female Lalafell use the same model. See **Other races** for the rest.
2. Export it as FBX.

### B. Make your model the right size

1. In a new Blender scene, delete everything. Then use **File > Import > FBX** twice: once for the suit and once for `<model>_baked.fbx`.
2. Press `Numpad 1` for the front view. Click **your model's** bones, not the suit's. Put its feet on the floor (the red line) with `G` `Z` if they are not there yet.
3. Press `S` and move the mouse until the size is right, then click. You can also type a number and press `Enter`.
   - **Fit the player's body:** the distance from hips to neck is the same as on the suit.
   - **Keep the original shape:** the feet are on the floor and the neck is as high as the suit's neck.

The number depends on how big your model was made, so it is different for every model. For Kiki it was `0.0215` to fit the body and `0.0328` to keep her shape.

This is Kiki sized to fit the body. Her legs are still too short and her arms still point sideways:

![size](images/kiki-ffxiv-1-size.png)

### C. Move the arms and legs onto the FFXIV bones

Do not move the suit or its bones. The game has fixed bones, so your model has to fit them.

1. Keep your model's bones selected and press `Ctrl+Tab` for Pose Mode.
2. In the bar above the 3D view, set the pivot point to **Individual Origins**.
3. Click a bone and use the keys from the table. Move the mouse until it looks right, or type a number. Left and right are the model's own.

**Fit the player's body**

| Goal | Bones | Keys | Kiki's number |
|---|---|---|---|
| Legs as long as the suit's | both upper legs (`Lfoot1`, `Rfoot1`) | `S` `Z` | `2.7` |
| Hips on the suit's hips | left upper leg | `G` `X` | `0.024` |
| | right upper leg | `G` `X` | `-0.024` |
| Arms along the suit's arms | left upper arm (`Larm1`) | `R` `Y` | `45` |
| | right upper arm (`Rarm1`) | `R` `Y` | `-45` |
| Elbows on the suit's elbows | both upper arms | `S` | `1.15` |

Skip a row if that part already fits. Then press `Ctrl+Tab` to go back to Object Mode, and use `G` `Z` to put the feet back on the floor (`0.242` for Kiki).

It is right when shoulders, elbows, hips and knees sit on the suit's bones. A few centimetres off is fine:

![fitted](images/kiki-ffxiv-2-fitted.png)

**Keep the original shape**

Only turn the two upper arms, like in the table above, until they point the same way as the suit's arms. Press `Ctrl+Tab` to go back to Object Mode. Leave the legs, the head and the height alone. The arms can be longer or shorter than the suit's:

![short fitted](images/kiki-ffxiv-7-short-fitted.png)

### D. Remove the old bones

1. Click the model itself. In the **Modifiers** tab (blue wrench), open the menu of the **Armature** modifier and choose **Apply**. This keeps the new pose.
2. Press `Alt+P` and choose **Clear Parent and Keep Transformation**.
3. Press `Ctrl+A` and choose **All Transforms**.
4. Click the old bones and delete them.

### E. Rename the vertex groups to FFXIV bones

A vertex group says which points follow which bone. The game finds bones by name, so renaming the groups is enough. You do not have to paint weights.

1. Click the model and open the **Data** tab (green triangle), then **Vertex Groups**.
2. Double-click each name and change it to the FFXIV bone for that body part. Your model's old names can be different from Kiki's:

| Body part | Kiki's name | FFXIV name |
|---|---|---|
| Head | `head` | `j_kao` |
| Chest | `chest` | `j_sebo_c` |
| Belly | `base` | `j_sebo_a` |
| Hips | `waist` | `j_kosi` |
| Upper arm, lower arm (left) | `Larm1`, `Larm2` | `j_ude_a_l`, `j_ude_b_l` |
| Upper arm, lower arm (right) | `Rarm1`, `Rarm2` | `j_ude_a_r`, `j_ude_b_r` |
| Upper leg, lower leg (left) | `Lfoot1`, `Lfoot2` | `j_asi_a_l`, `j_asi_c_l` |
| Upper leg, lower leg (right) | `Rfoot1`, `Rfoot2` | `j_asi_a_r`, `j_asi_c_r` |

If your model has more parts, these are the other names: neck `j_kubi`, hands `j_te_l` and `j_te_r`, feet `j_asi_d_l` and `j_asi_d_r`.

**Kept the original shape with short legs?** If your model's hips are about as high as the suit's knees, use `j_asi_b_l` and `j_asi_b_r` for the upper legs instead. The legs then hang on the player's knees. Kiki's short legs version does this.

Every group needs an FFXIV name. Parts without a bone of their own, like a tail, wings or a hat, join the closest body part. This is how Kiki's tail joins her hips, because Lalafell have no tail bones:

1. Press `Tab` for Edit Mode and `Alt+A` to select nothing. Click `tail1` and press **Select**, then do the same for `tail2`.
2. Click `j_kosi`, set **Weight** to `1` and press **Assign**. Press `Tab` again.
3. Remove the groups `tail1` and `tail2` with the **-** button.

Before and after:

![vertex groups](images/kiki-ffxiv-3-vertex-groups.png)

### F. Attach the model to the FFXIV bones

1. Delete the parts of the Toad Suit. Keep its bones.
2. Click your model, hold `Shift` and click the FFXIV bones. Press `Ctrl+P` and choose **Armature Deform**. Do not choose "With Automatic Weights", that would replace the groups you just made.
3. Test it: click the bones, go to Pose Mode and rotate an arm. Undo it with `Ctrl+Z` before you go on.

If your model never had bones or vertex groups, skip parts D and E and do choose **With Automatic Weights** here. That was not tested for this guide, so check every arm and leg in step 3.

![pose test](images/kiki-ffxiv-5-pose-test.png)

The short legs version:

![short pose test](images/kiki-ffxiv-8-short-pose-test.png)

### G. Name and export

1. Click your model, press `F2` and give it a name that ends in `Part 0.0`, such as `Kiki Part 0.0`. Without those numbers TexTools skips it.

![mesh name](images/kiki-ffxiv-4-mesh-name.png)

2. Select the model and the bones. Go to **File > Export > FBX**.
3. Turn on **Limit to: Selected Objects**, and under **Armature** turn off **Add Leaf Bones**.

### H. Make the mod in TexTools

The button names here come from TexTools 3.1.1.7. Kiki's own mod was built with TexTools' command line, so these clicks were not tested one by one.

1. Go to **View > Transaction Manager**. Set **Transaction Target** to **PMP**, choose where to save, and press **Begin Transaction**. TexTools then writes a mod file and leaves your game alone.
2. **Model:** open the Toad Suit model of your race, choose your FBX, **turn off Automatically Adjust Scale** and import it. With that option on, TexTools can shrink a model that is much bigger than the suit, see **Why TexTools can shrink your model** below. Save.
3. **Material:** open the material and press **Load Preset**. Choose `character`, then `Default Monster - Diffuse + Mask`. The Toad Suit has no color texture of its own, and this preset adds one. Then press **Make Textures Unique**, so you do not change the textures of another item. Save.
4. **Textures:** press **View/Edit Texture** for each one, load the file and save:

| Texture | File from the exe | What it does |
|---|---|---|
| Diffuse | `<model>_atlas.png` | the colors |
| Normal | `<model>_normal.png` | flat, no bumps |
| Mask | `<model>_mask.png` | no shine |
| Index | `<model>_index.png` | everything uses the first color row, which is white in this preset |

5. **Hide the player's head:** press **View/Edit Metadata**. In the equipment part, turn on only `EnableBodyFlags` and `BodyHideGorget`, and turn off everything else. The Toad Suit set then hides the whole head, hair included. Save.
6. Back in the Transaction Manager, press **Commit Transaction**. Import the `.pmp` in Penumbra.

You can also do step 5 in Penumbra. Open the mod's advanced editing window, go to **Meta Manipulations** and add an **EQP** entry for set `6089`, slot Body, with only those two boxes on. That is entry `129`.

### Why TexTools can shrink your model

**Automatically Adjust Scale** measures your model from corner to corner and compares it with the suit you replace. If they differ by 30% or more, TexTools thinks you mixed up units like inches and centimetres. It then tries a fixed list of conversions and uses the first one that brings your model close to the suit's size.

Kiki's short legs version is almost twice as big as the Lalafell suit, because of her big head and ears. The first match is `0.3937` (centimetres to inches), so she goes from 1.6 m to 0.6 m. Her long legs version is also too big, but no conversion fits, so she keeps her size.

- **To stop it:** untick **Automatically Adjust Scale** in the import options when you import. Your model keeps the size from Blender, where its joints match the bones, so nothing stretches.
- **If you leave it on:** check the size after importing. Whether it shrinks depends on your model. Kiki with short legs kept her size on a Lalafell with her `head` bone at `S` `0.8`, but not at `0.85`.
- **If you want the tiny version:** leave it on, but the limbs will stretch when you move. TexTools shrinks the model but not the bones, because the skeleton belongs to the game. Kiki's tiny arm is at about 0.25 m, but the shoulder bone it turns around is still at about 0.6 m. The arm swings in a big circle while the chest stays in place, and the skin between them is pulled along.

There are two ways to get a tiny model that does not stretch.

**Tiny and still moving (not tested):** the bones have to shrink too, and TexTools cannot do that. The **Customize+** plugin can. Import your model at its normal size with the option off, then scale the root bone (`n_root`) in Customize+ to about `0.4` on all axes. Only you see this, unless you sync mods with others.

**Tiny and solid:** let everything follow the hips. In part E, remove all vertex groups, make one new group called `j_kosi`, and assign the whole model to it with weight `1`. It then moves as one solid figure, without moving its arms and legs.

![shrunk](images/kiki-ffxiv-9-shrunk.png)

From left to right: shrunk and standing still, shrunk and moving, tiny and solid in that same pose.

### More versions in one mod

You can put several versions in one mod and choose in Penumbra. Make each version with the steps above. In Penumbra, add a **single select** option group to the mod with one option for each version, such as `Long legs` and `Original short legs`. Give each option its own model file (`c1101e6089_top.mdl` for Lalafell). Keep the material, textures and EQP entry in the default part, because all versions use them.

### Other races

- The head is hidden for every race that wears the suit, but the model only changes for the race you replaced. Other races look headless until you replace theirs too.
- `c0101` covers male and `c0201` covers female characters of the other races, unless a race has its own model.
- A model with a big head gets very big on tall races. Kiki with short legs is about 3.1 to 3.5 m with ears. Her head is more than half of her height. If that is too big, make the `head` bone smaller in part C.
- All races share one Toad Suit material, so one material is enough.

### A tail that moves (Miqo'te)

Miqo'te have tail bones called `n_sippo_a` to `n_sippo_e`.

1. Fit the model to `c0201` for female or `c0101` for male.
2. Export a Miqo'te tail from TexTools too and import it in Blender. Delete the tail itself and keep its bones.
3. Click the tail bones, hold `Shift` and click the suit's bones. Press `Ctrl+J` to make one skeleton.
4. In part C, also turn Kiki's tail so it lies along those bones.
5. In part E, rename `tail1` and `tail2` to `n_sippo_a` and `n_sippo_c` instead of using `j_kosi`. For a smoother bend, divide the tail over all the tail bones.

To give Miqo'te their own model next to the normal one, add an **EQDP** entry in Penumbra: set `6089`, slot Body, race Miqo'te, with **Model** on. The model file is then `c0801e6089_top.mdl` for female and `c0701e6089_top.mdl` for male.

### Problems in FFXIV

| You see | Fix |
|---|---|
| TexTools says "Model is corrupt or otherwise invalid" | The mesh name does not end in `0.0` (part G) |
| Blender gives "float division by zero" on the suit, or its bones are huge | The suit was exported with `ConsoleTools.exe` on a PC that uses a decimal comma. Delete the new files in TexTools' `Skeletons` folder and export from the normal TexTools window |
| Your model is tiny in game | TexTools shrank it. Import again with **Automatically Adjust Scale** off (part H, step 2) |
| Parts of your model are black, but the picture is fine | The mesh has hidden colors on it. In Blender, delete everything in **Data > Color Attributes** and export again |
| Your own head sticks out | The metadata is missing (part H, step 5) |
| Your character has no head | You have a race whose model was not replaced |
| Another mod shows up instead | Two mods replace the Toad Suit. Turn one off |

---

Kiki and Animal Crossing belong to Nintendo. This repo does not include the model or its textures.
