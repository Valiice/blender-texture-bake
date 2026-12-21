use std::fs;

use image::{Rgba, RgbaImage};

use crate::atlas::{Layout, Tile, UvRange, Wrap};
use crate::dae::Model;
use crate::matrix::Matrix;
use crate::scene::Scene;
use crate::{Options, bake, fbx};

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
    let fbx = fs::read(out.join("model_baked.fbx")).unwrap();
    assert!(fbx.starts_with(b"Kaydara FBX Binary"));
    for name in ["normal", "mask", "index"] {
        assert!(out.join(format!("model_{name}.png")).is_file());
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

/// The same model, held by an arm bone that sits 5 up and is turned a quarter.
fn skinned() -> String {
    let skin = r##"<library_controllers><controller id="c"><skin source="#g">
<bind_shape_matrix>2 0 0 0 0 2 0 0 0 0 2 0 0 0 0 1</bind_shape_matrix>
<source id="jn"><Name_array id="ja" count="2">hip arm</Name_array></source>
<source id="bm"><float_array id="ba" count="32">1 0 0 0 0 1 0 0 0 0 1 0 0 0 0 1 0 1 0 -5 -1 0 0 0 0 0 1 0 0 0 0 1</float_array></source>
<source id="we"><float_array id="wa" count="2">1 0.5</float_array></source>
<joints><input semantic="JOINT" source="#jn"/><input semantic="INV_BIND_MATRIX" source="#bm"/></joints>
<vertex_weights count="3"><input semantic="JOINT" source="#jn" offset="0"/><input semantic="WEIGHT" source="#we" offset="1"/>
<vcount>1 2 1</vcount><v>0 0 0 1 1 1 1 0</v></vertex_weights>
</skin></controller></library_controllers><library_visual_scenes>"##;
    let bones = r#"<node id="h" sid="hip" name="hip" type="JOINT"><node id="a" sid="arm" name="arm" type="JOINT">
<translate>0 5 0</translate><rotate>0 0 1 90</rotate></node></node><node id="n">"#;
    MODEL
        .replace("<library_visual_scenes>", skin)
        .replace(r#"<node id="n">"#, bones)
        .replace(
            r##"<instance_geometry url="#g">"##,
            r##"<instance_controller url="#c">"##,
        )
        .replace("</instance_geometry>", "</instance_controller>")
}

#[test]
fn bones_and_weights_reach_the_fbx() {
    let text = skinned();
    let doc = roxmltree::Document::parse(&text).unwrap();
    let scene = Scene::read(&Model::read(&doc).unwrap(), |_, uv| uv).unwrap();
    assert_eq!(scene.mesh.points[1], [2.0, 0.0, 0.0]);
    assert_eq!(scene.mesh.triangles.len(), 2);
    assert_eq!(
        scene.mesh.weights,
        [vec![(0, 1.0)], vec![(0, 0.5), (1, 0.5)], vec![(1, 1.0)]]
    );
    assert_eq!(scene.bones[1].parent, Some(0));
    // The place in the scene and the place in the skin describe the same bone.
    let (scene_place, skin_place) = (scene.bones[1].local, scene.bones[1].bind.unwrap());
    for point in [[0.0, 0.0, 0.0], [1.0, 2.0, 3.0]] {
        let (a, b) = (scene_place.point(point), skin_place.point(point));
        assert!(
            a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-9),
            "{a:?} {b:?}"
        );
    }
    let file = fbx::write(&scene, "model", "model_atlas.png");
    for name in [
        &b"model Part 0.0\0\x01Model"[..],
        b"arm\0\x01Model",
        b"model_atlas.png",
    ] {
        assert!(file.windows(name.len()).any(|w| w == name));
    }
}

#[test]
fn a_matrix_survives_being_taken_apart() {
    let turn = |[x, y, z]: [f64; 3]| {
        let about = |axis, angle| Matrix::rotation(axis, angle);
        about([0.0, 0.0, 1.0], z)
            .times(&about([0.0, 1.0, 0.0], y))
            .times(&about([1.0, 0.0, 0.0], x))
    };
    for angles in [
        [10.0, 20.0, 30.0],
        [-170.0, 5.0, 100.0],
        [30.0, 90.0, 0.0],
        [0.0, -90.0, 45.0],
    ] {
        for size in [[1.0, 2.0, 3.0], [-1.0, 1.0, 1.0]] {
            let whole = Matrix::translation([1.0, 2.0, 3.0])
                .times(&turn(angles))
                .times(&Matrix::scale(size));
            let [position, rotation, scale] = whole.decompose();
            let again = Matrix::translation(position)
                .times(&turn(rotation))
                .times(&Matrix::scale(scale));
            let same = whole
                .0
                .iter()
                .flatten()
                .zip(again.0.iter().flatten())
                .all(|(a, b)| (a - b).abs() < 1e-6);
            assert!(same, "{angles:?} {size:?}");
        }
    }
}
