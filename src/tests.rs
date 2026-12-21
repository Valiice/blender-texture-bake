use std::fs;

use image::{Rgba, RgbaImage};

use crate::atlas::{Layout, Tile, UvRange, Wrap};
use crate::{Options, bake};

/// One part with a red and green texture that repeats twice, and one plain blue part without UVs.
const MODEL: &str = r##"<?xml version="1.0"?>
<COLLADA xmlns="http://www.collada.org/2005/11/COLLADASchema" version="1.4.1">
<library_images><image id="i"><init_from>./my%20tex.png</init_from></image></library_images>
<library_effects>
<effect id="e1"><profile_COMMON>
<newparam sid="su"><surface type="2D"><init_from>i</init_from></surface></newparam>
<newparam sid="sa"><sampler2D><source>su</source></sampler2D></newparam>
<technique sid="t"><phong><diffuse><texture texture="sa" texcoord="x"/></diffuse></phong></technique></profile_COMMON></effect>
<effect id="e2"><profile_COMMON><technique sid="t"><lambert><diffuse><color>0 0 1 1</color></diffuse></lambert></technique></profile_COMMON></effect>
</library_effects>
<library_materials><material id="m1"><instance_effect url="#e1"/></material><material id="m2"><instance_effect url="#e2"/></material></library_materials>
<library_geometries><geometry id="g"><mesh>
<source id="pos"><float_array id="pa" count="9">0 0 0 1 0 0 0 1 0</float_array><technique_common><accessor source="#pa" count="3" stride="3"><param name="X" type="float"/><param name="Y" type="float"/><param name="Z" type="float"/></accessor></technique_common></source>
<source id="uv"><float_array id="ua" count="6">0 0 2 0 0 1</float_array><technique_common><accessor source="#ua" count="3" stride="2"><param name="S" type="float"/><param name="T" type="float"/></accessor></technique_common></source>
<vertices id="v"><input semantic="POSITION" source="#pos"/></vertices>
<triangles material="a" count="1"><input semantic="VERTEX" source="#v" offset="0"/><input semantic="TEXCOORD" source="#uv" offset="1" set="0"/><p>0 0 1 1 2 2</p></triangles>
<triangles material="b" count="1"><input semantic="VERTEX" source="#v" offset="0"/><p>0 2 1</p></triangles>
</mesh></geometry></library_geometries>
<library_visual_scenes><visual_scene id="s"><node id="n"><instance_geometry url="#g"><bind_material><technique_common>
<instance_material symbol="a" target="#m1"/><instance_material symbol="b" target="#m2"/>
</technique_common></bind_material></instance_geometry></node></visual_scene></library_visual_scenes>
<scene><instance_visual_scene url="#s"/></scene>
</COLLADA>"##;

const RED: Rgba<u8> = Rgba([255, 0, 0, 255]);
const GREEN: Rgba<u8> = Rgba([0, 255, 0, 255]);
const BLUE: Rgba<u8> = Rgba([0, 0, 255, 255]);

fn red_green() -> RgbaImage {
    RgbaImage::from_fn(8, 8, |x, _| if x < 4 { RED } else { GREEN })
}

fn at(picture: &RgbaImage, uv: [f64; 2]) -> Rgba<u8> {
    let (w, h) = (f64::from(picture.width()), f64::from(picture.height()));
    *picture.get_pixel((uv[0] * w) as u32, ((1.0 - uv[1]) * h) as u32)
}

#[test]
fn bakes_a_whole_model() {
    let folder = std::env::temp_dir().join(format!("bake-atlas-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    let model = folder.join("model.dae");
    fs::write(&model, MODEL).unwrap();
    let options = Options {
        models: vec![],
        out: None,
        size: 256,
        margin: 8,
    };
    assert!(bake(&model, &options).unwrap_err().contains("my tex.png"));

    red_green().save(folder.join("my tex.png")).unwrap();
    let out = bake(&model, &options).unwrap();
    let picture = image::open(out.join("model_atlas.png")).unwrap().to_rgba8();
    let text = fs::read_to_string(out.join("model_baked.dae")).unwrap();
    let doc = roxmltree::Document::parse(&text).unwrap();
    let uvs = |id: &str| -> Vec<[f64; 2]> {
        let array = doc
            .descendants()
            .find(|n| n.attribute("id") == Some(id))
            .unwrap();
        let numbers: Vec<f64> = array
            .text()
            .unwrap()
            .split(' ')
            .map(|n| n.parse().unwrap())
            .collect();
        numbers.chunks(2).map(|c| [c[0], c[1]]).collect()
    };

    let [start, end, _] = uvs("uv_atlas0_array")[..] else {
        panic!("expected three UVs")
    };
    for (part, color) in [(0.125, RED), (0.375, GREEN), (0.625, RED), (0.875, GREEN)] {
        assert_eq!(
            at(
                &picture,
                [start[0] + (end[0] - start[0]) * part, start[1] + 0.01]
            ),
            color
        );
    }
    let plain = uvs("atlas_color_1_array");
    assert_eq!(plain.len(), 3);
    assert_eq!(at(&picture, plain[0]), BLUE);
    assert_eq!(
        doc.descendants()
            .filter(|n| n.tag_name().name() == "material")
            .count(),
        1
    );
    assert!(
        doc.descendants()
            .filter_map(|n| n.attribute("target"))
            .all(|t| t == "#baked_material")
    );
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn mirrored_and_negative_uvs_keep_their_colors() {
    let range = UvRange::covering([[-1.0, 0.0], [1.0, 1.0]]);
    assert_eq!(
        range,
        UvRange {
            min: [-1.0, 0.0],
            repeats: [2.0, 1.0]
        }
    );
    let layout = Layout::new(128, 4, 1).unwrap();
    let picture = layout.paint(&[Tile {
        texture: red_green(),
        wrap: [Wrap::Mirror, Wrap::Repeat],
        range,
    }]);
    for (u, color) in [(-0.75, GREEN), (-0.25, RED), (0.25, RED), (0.75, GREEN)] {
        assert_eq!(
            at(&picture, layout.map(0, range, [u, 0.5])),
            color,
            "u = {u}"
        );
    }
}

#[test]
fn too_many_textures_is_an_error() {
    assert!(Layout::new(64, 8, 16).is_err());
}
