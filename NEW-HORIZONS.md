# Blender texture bake guide: Kiki from New Horizons

How to turn Kiki from Animal Crossing: New Horizons into a model with one picture, and put her in FFXIV. This is the Switch version of Kiki. For the 3DS version, and for models in general, use [the first guide](README.md).

Tested in Blender 4.5 LTS: every Blender step below was run on Kiki, and TexTools accepted the result. The mod itself was not tested in game.

Kiki comes from a pack with all the cats. That makes a few things different from the 3DS model:

| | New Leaf (3DS) | New Horizons (Switch) |
|---|---|---|
| Model | one file for each cat | one `Cat.fbx` for almost all cats, opens as Bob |
| Shirts | one | six on top of each other, you keep one |
| Eyes and mouth | one picture each | 16 eyes and 9 mouths to choose from |
| Surface detail | none | normal maps: fur, cuffs, seams |
| Bones | 1 for each body part | 51, several for one body part |

> [!NOTE]
> The exe from the first guide does not work well here. It keeps all six shirts and leaves out the normal maps. Do this one by hand.

---

## 1. Prepare the folder

1. Make a new, empty folder.
2. Copy `Cat.fbx` into it.
3. Copy the folder `04 - Kiki` into it and rename that copy to `00 - Bob`.

`Cat.fbx` always looks for its pictures in `00 - Bob`. With this trick it finds Kiki's pictures and you do not have to change them one by one. For another cat, copy that cat's folder instead. Ankha and Raymond have their own model, `CatAnkha.fbx` and `CatRaymond.fbx`, which were not tested.

**Want another face?** The model uses `mEye_Alb.0.png` and `mMouth_Alb.0.png`. To use another face, replace those two with another number. Replace `mEye_Nrm.0.png` and `mMouth_Nrm.0.png` with the same numbers.

---

## 2. Import and choose the shirt

1. In a new Blender scene, press `A` and then `Delete`.
2. Go to **File > Import > FBX** and pick your `Cat.fbx`.
3. Press `Z` and choose **Material Preview**.
4. In the list at the top right, delete every `CatShirt` except `CatShirt__TshirtsL`.

![the six shirts](images/nh-kiki-1-shirts.png)

`N` has no sleeves, `H` has short sleeves and `L` has long sleeves. `OnePiece` is a dress. Kiki's shirt picture has long sleeves with cuffs, so `TshirtsL` fits her. For another cat, look at `mTops_Nrm.png` to see which shape was drawn.

---

## 3. Join the parts

1. Click the shirt, then hold `Shift` and click the eyes, mouth, ears (`Body__mCapVis`) and last the body (`Body__mBody`). Do not select the bones.
2. With the mouse over the 3D view, press `Ctrl+J`.

You do not have to rename UV maps this time, they already have the same name.

3. In the **Data** tab (green triangle), open **Color Attributes** and press **-** until the list is empty.

**Do not skip step 3.** The Switch model has hidden colors painted on the mesh, and Kiki's body is black in them. Blender does not show them here, but FFXIV darkens the picture with them, so her body turns black in game.

---

## 4. Fix the materials

Open the **Shading** tab. Use the **Slot** menu above the nodes to go through the four materials.

1. **All four:** set **Metallic** to `0` on the Principled BSDF. It comes in as `1`, and then the baked picture is black.
2. **Only `mTops`:** the shirt has a hole for the neck, but Blender does not know that. Paint it in the color of her fur:
   - Drag `mTops_OP.png` from your folder into the nodes and set its **Color Space** to **Non-Color**.
   - Press `Shift+A` and add **Color > Mix Color**.
   - Connect the **Color** of `mTops_OP` to **Factor**, and the **Color** of the shirt picture to **B**.
   - Click the color next to **A** and type the Hex value `28283E`. For another cat, pick the color of its fur.
   - Connect **Result** to **Base Color**.

![neck hole](images/nh-kiki-2-neck.png)

---

## 5. Make room for one picture

Every part gets a quarter of the new picture. Do not use Smart UV Project like in the first guide: it turns the parts around, and then the normal maps are wrong.

1. In the **Data** tab (green triangle), open **UV Maps** and press **+**. Name the new one `Atlas` and keep it highlighted. Leave the camera icon on `UVChannel_1`.
2. Open the **UV Editing** tab. In the bar above the left half, set the pivot point to **2D Cursor**. Press `N` there and open the **View** tab to see the **2D Cursor** numbers.
3. With the mouse over the right half, press `Alt+A` to select nothing.
4. In the **Material** tab, click a material and press **Select**.
5. Type the cursor numbers from the table. With the mouse over the left half, press `A`, then `S`, type `0.48` and press `Enter`.
6. With the mouse over the right half, press `Alt+A`. Do steps 4 and 5 again for the next material.

| Material | 2D Cursor X | 2D Cursor Y | Goes to |
|---|---|---|---|
| `mBody` | 0 | 1 | top left |
| `mMouth` | 1 | 1 | top right |
| `mTops` | 0 | 0 | bottom left |
| `mEye` | 1 | 0 | bottom right |

Press `Tab` when all four are done.

---

## 6. Bake the colors

1. In the **Shading** tab, add an **Image Texture** node with a new picture: name `atlas`, 1024 x 1024. Do not connect it.
2. Copy the node to the other three materials. In each material, click it last, so it has a white outline.
3. In the **Render** tab, set **Render Engine** to **Cycles** and open **Bake**. Set **Bake Type** to **Diffuse**, turn **Direct** and **Indirect** off, and keep **Color** on. Set the margin size to `8 px`.
4. Click Kiki in the 3D view and press **Bake**.
5. In the **UV Editing** tab, pick `atlas` and use **Image > Save As**. Save it as `Kiki_atlas.png`.

With the UV map on top it looks like this:

![atlas with UV map](images/nh-kiki-3-atlas.png)

---

## 7. Bake the normal maps

This keeps the fur, cuffs and seams. It is the same bake, but with the normal maps in place of the colors.

1. In each of the four materials, drag from the **Color** dot of the normal map picture (it ends in `_Nrm`) to **Base Color**. This replaces the old line.
2. In one `atlas` node, make a new picture called `normal`, 1024 x 1024, and set its **Color Space** to **Non-Color**. Pick that same picture in the other three `atlas` nodes. Keep those nodes selected.
3. Click Kiki and press **Bake** again, with the same settings.
4. Save it as `Kiki_normal.png`.

![normal map](images/nh-kiki-4-normal.png)

Use **Diffuse** here too, not the bake type called Normal. That one also changes the blue part of the picture, and FFXIV reads blue as how see-through the model is.

---

## 8. Use the new pictures

1. In **UV Maps**, delete `UVChannel_1`. Only `Atlas` stays.
2. In the **Material** tab, remove all four materials. Add a new one called `baked`.
3. Add an **Image Texture** with `atlas` and connect it to **Base Color**.
4. Add an **Image Texture** with `normal`, and a **Vector > Normal Map** node. Connect the picture to **Color**, and **Normal** to **Normal**.

![new material](images/nh-kiki-5-material.png)

She should look the same as before, now with one material:

![final](images/nh-kiki-6-final.png)

Save your work. Then select Kiki and her bones and use **File > Export > FBX**, with **Limit to: Selected Objects** on and **Add Leaf Bones** off.

---

## 9. Use it in FFXIV

The steps are the same as [Use it in FFXIV](README.md#use-it-in-ffxiv) in the first guide. This part has the numbers and bone names for this Kiki.

### Size and pose

Export the Toad Suit for Lalafell from TexTools (`c1101`). Import the suit and your Kiki in a new, empty scene. Select **Kiki's** bones, then choose one:

| | Original shape | Longer legs |
|---|---|---|
| Size, in Object Mode | `S` `4.45` | `S` `3.74` |
| `Arm_1_L`, in Pose Mode | `R` `Y` `45` | `R` `Y` `45` |
| `Arm_1_R` | `R` `Y` `-45` | `R` `Y` `-45` |
| `Leg_1_L` and `Leg_1_R` together | nothing | `S` `Z` `1.45` |
| Feet on the floor, in Object Mode | nothing | `G` `Z` `0.12` |
| Height with ears | 1.7 m | 1.5 m |

Set the pivot point to **Individual Origins** for the legs. The numbers are for a Lalafell. For another race, change the size until her neck is as high as the suit's neck.

**Original shape** looks like the real Kiki. Her hips and knees are 6 to 8 cm lower than the player's, so sitting and kicking can look a bit odd. From left to right: right size, arms down, pose test.

![original shape](images/nh-kiki-7-original-shape.png)

**Longer legs** follows the player's legs more closely:

![longer legs](images/nh-kiki-8-longer-legs.png)

### Bones

First remove her old bones like in part D of the first guide: apply the **Armature** modifier, clear the parent, apply all transforms and delete the bones.

This Kiki has several bones for one FFXIV bone, such as `Arm_1_L` and `Arm_1_L_Sub`. Renaming is not enough, they have to be added together. A small script does that:

1. Click Kiki.
2. Open the **Scripting** tab and press **New**.
3. Paste the text of [merge_kiki_bones.py](ffxiv/merge_kiki_bones.py) and press the **Run** button (the triangle).

She now has 20 vertex groups with FFXIV names. This is what the script does:

| Kiki's bones | FFXIV bone |
|---|---|
| `Head`, `Ear_1_L`, `Ear_1_R` | `j_kao` |
| `Neck` | `j_kubi` |
| `Spine_3`, `Spine_2`, `Spine_1` | `j_sebo_c`, `j_sebo_b`, `j_sebo_a` |
| `Waist` and the tail | `j_kosi` |
| `Clavicle_L` | `j_sako_l` |
| `Arm_1_L`, `Arm_1_L_Sub` | `j_ude_a_l` |
| `Arm_2_L` | `j_ude_b_l` |
| `Leg_1_L`, `Leg_1_L_Sub` | `j_asi_a_l` |
| `Leg_2_L`, `Leg_2_L_Sub` | `j_asi_c_l` |
| `Ankle_L`, `Toe_L` | `j_asi_d_l`, `j_asi_e_l` |

The right side is the same with `_R` and `_r`. If you kept a `OnePiece` dress, it also has `Skirt` bones. Add those to the list in the script, for example `'Skirt_LB': 'j_kosi'`.

Then attach her to the FFXIV bones, name her `Kiki Part 0.0` and export, like in parts F and G of the first guide.

### TexTools

Follow part H of the first guide with these files:

| Texture | File |
|---|---|
| Diffuse | `Kiki_atlas.png` |
| Normal | `Kiki_normal.png` |
| Mask | [ffxiv/mask.png](ffxiv/mask.png) |
| Index | [ffxiv/index.png](ffxiv/index.png) |

**Turn off Automatically Adjust Scale** when you import the model. With it on, TexTools shrinks both versions to about 0.6 m, and then her arms and legs stretch when she moves.

---

## Problems

| You see | Fix |
|---|---|
| Bob instead of Kiki | The folder `00 - Bob` still has Bob's pictures (step 1) |
| Model is pink | The folder is not called exactly `00 - Bob`, or is not next to `Cat.fbx` (step 1) |
| Baked picture is black | Metallic is not `0` in all four materials (step 4) |
| Several shirts through each other | Delete the other five before you join (step 2) |
| White patch in the neck | The neck hole is not filled (step 4). The white collar itself belongs there |
| Body is black in FFXIV, but the ears, face and shirt are fine | The hidden colors are still on the mesh. Delete the **Color Attributes** (step 3) and export again |
| Parts overlap in the picture | Something else was still selected when you scaled a part (step 5) |
| Bumps look wrong or colored | The `normal` picture is not set to Non-Color, or Smart UV Project was used |
| The script stops with `KeyError` | It names a bone that is not in its list. Add it to `MAP` |
| Kiki is tiny in game | Turn off Automatically Adjust Scale |

---

Kiki and Animal Crossing belong to Nintendo. This repo does not include the model.
