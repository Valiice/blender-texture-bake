//! Writes a scene as a binary FBX 7.4 file, the format Blender and TexTools both open.

use crate::matrix::Matrix;
use crate::scene::Scene;

const VERSION: u32 = 7400;
/// FBX checks these three against each other, so they are always written together.
const FILE_ID: [u8; 16] = [
    0x28, 0xb3, 0x2a, 0xeb, 0xb6, 0x24, 0xcc, 0xc2, 0xbf, 0xc8, 0xb0, 0x2a, 0xa9, 0x2b, 0xfc, 0xf1,
];
const TIME_ID: &str = "1970-01-01 10:00:00:000";
const FOOT_ID: [u8; 16] = [
    0xfa, 0xbc, 0xab, 0x09, 0xd0, 0xc8, 0xd4, 0x66, 0xb1, 0x76, 0xfb, 0x83, 0x1c, 0xf7, 0x26, 0x7e,
];
const END: [u8; 16] = [
    0xf8, 0x5a, 0x8c, 0x6a, 0xde, 0xf5, 0xd9, 0x7e, 0xec, 0xe9, 0x0c, 0xe3, 0x75, 0x8f, 0x29, 0x0b,
];

const MESH: i64 = 1000;
const GEOMETRY: i64 = 1001;
const MATERIAL: i64 = 1002;
const TEXTURE: i64 = 1003;
const VIDEO: i64 = 1004;
const SKIN: i64 = 1005;
const POSE: i64 = 1006;
const DOCUMENT: i64 = 1007;
const BONES: i64 = 1_000_000;
const BONE_DATA: i64 = 2_000_000;
const CLUSTERS: i64 = 3_000_000;

enum Value {
    Bool(bool),
    Int(i32),
    Long(i64),
    Double(f64),
    Text(String),
    Raw(Vec<u8>),
    Ints(Vec<i32>),
    Doubles(Vec<f64>),
}

impl From<i32> for Value {
    fn from(v: i32) -> Self {
        Self::Int(v)
    }
}
impl From<i64> for Value {
    fn from(v: i64) -> Self {
        Self::Long(v)
    }
}
impl From<f64> for Value {
    fn from(v: f64) -> Self {
        Self::Double(v)
    }
}
impl From<&str> for Value {
    fn from(v: &str) -> Self {
        Self::Text(v.to_owned())
    }
}
impl From<Vec<i32>> for Value {
    fn from(v: Vec<i32>) -> Self {
        Self::Ints(v)
    }
}
impl From<Vec<f64>> for Value {
    fn from(v: Vec<f64>) -> Self {
        Self::Doubles(v)
    }
}

struct Element {
    name: &'static str,
    values: Vec<Value>,
    children: Vec<Element>,
}

fn element(name: &'static str, values: Vec<Value>, children: Vec<Element>) -> Element {
    Element {
        name,
        values,
        children,
    }
}

fn leaf(name: &'static str, value: impl Into<Value>) -> Element {
    element(name, vec![value.into()], vec![])
}

/// An object name, the way binary FBX joins it with its class.
fn named(name: &str, class: &str) -> Value {
    Value::Text(format!("{name}\0\u{1}{class}"))
}

fn property(name: &str, kind: &str, label: &str, flags: &str, values: Vec<Value>) -> Element {
    let mut all: Vec<Value> = vec![name.into(), kind.into(), label.into(), flags.into()];
    all.extend(values);
    element("P", all, vec![])
}

fn vector(name: &str, kind: &str, v: [f64; 3]) -> Element {
    property(name, kind, "", "A", v.map(Value::from).into())
}

fn properties(list: Vec<Element>) -> Element {
    element("Properties70", vec![], list)
}

impl Value {
    fn write(&self, out: &mut Vec<u8>) {
        let array = |out: &mut Vec<u8>, code: u8, count: usize, size: usize| {
            out.push(code);
            for n in [count, 0, count * size] {
                out.extend((n as u32).to_le_bytes());
            }
        };
        match self {
            Self::Bool(v) => out.extend([b'C', u8::from(*v)]),
            Self::Int(v) => {
                out.push(b'I');
                out.extend(v.to_le_bytes());
            }
            Self::Long(v) => {
                out.push(b'L');
                out.extend(v.to_le_bytes());
            }
            Self::Double(v) => {
                out.push(b'D');
                out.extend(v.to_le_bytes());
            }
            Self::Text(v) => {
                out.push(b'S');
                out.extend((v.len() as u32).to_le_bytes());
                out.extend(v.as_bytes());
            }
            Self::Raw(v) => {
                out.push(b'R');
                out.extend((v.len() as u32).to_le_bytes());
                out.extend(v);
            }
            Self::Ints(v) => {
                array(out, b'i', v.len(), 4);
                out.extend(v.iter().flat_map(|n| n.to_le_bytes()));
            }
            Self::Doubles(v) => {
                array(out, b'd', v.len(), 8);
                out.extend(v.iter().flat_map(|n| n.to_le_bytes()));
            }
        }
    }
}

const NOTHING: [u8; 13] = [0; 13];

impl Element {
    fn write(&self, out: &mut Vec<u8>) {
        let start = out.len();
        out.extend([0; 12]);
        out.push(self.name.len() as u8);
        out.extend(self.name.as_bytes());
        let values_start = out.len();
        for value in &self.values {
            value.write(out);
        }
        let values_size = out.len() - values_start;
        for child in &self.children {
            child.write(out);
        }
        if !self.children.is_empty() || self.values.is_empty() {
            out.extend(NOTHING);
        }
        let header = [out.len(), self.values.len(), values_size];
        for (n, number) in header.into_iter().enumerate() {
            out[start + n * 4..][..4].copy_from_slice(&(number as u32).to_le_bytes());
        }
    }
}

pub fn write(scene: &Scene, name: &str, picture: &str) -> Vec<u8> {
    let mut out = b"Kaydara FBX Binary\x20\x20\x00\x1a\x00".to_vec();
    out.extend(VERSION.to_le_bytes());
    let objects = objects(scene, name, picture);
    let top = [
        header(),
        element("FileId", vec![Value::Raw(FILE_ID.to_vec())], vec![]),
        leaf("CreationTime", TIME_ID),
        leaf("Creator", "bake-atlas"),
        settings(scene),
        documents(),
        element("References", vec![], vec![]),
        definitions(&objects),
        element("Objects", vec![], objects),
        element("Connections", vec![], connections(scene)),
    ];
    for element in top {
        element.write(&mut out);
    }
    out.extend(NOTHING);
    out.extend(FOOT_ID);
    out.extend([0; 4]);
    out.resize(out.len() + 16 - out.len() % 16, 0);
    out.extend(VERSION.to_le_bytes());
    out.extend([0; 120]);
    out.extend(END);
    out
}

fn header() -> Element {
    element(
        "FBXHeaderExtension",
        vec![],
        vec![
            leaf("FBXHeaderVersion", 1003),
            leaf("FBXVersion", VERSION as i32),
            leaf("Creator", "bake-atlas"),
        ],
    )
}

fn settings(scene: &Scene) -> Element {
    let int = |name, v: i32| property(name, "int", "Integer", "", vec![v.into()]);
    // Up, front (with its direction) and side axis: the same choices FBX itself uses.
    let (up, front, front_sign, side) = match scene.up {
        'X' => (0, 2, 1, 1),
        'Z' => (2, 1, -1, 0),
        _ => (1, 2, 1, 0),
    };
    let centimeters = scene.meters_per_unit * 100.0;
    let list = vec![
        int("UpAxis", up),
        int("UpAxisSign", 1),
        int("FrontAxis", front),
        int("FrontAxisSign", front_sign),
        int("CoordAxis", side),
        int("CoordAxisSign", if scene.up == 'X' { -1 } else { 1 }),
        property(
            "UnitScaleFactor",
            "double",
            "Number",
            "",
            vec![centimeters.into()],
        ),
        property(
            "OriginalUnitScaleFactor",
            "double",
            "Number",
            "",
            vec![centimeters.into()],
        ),
    ];
    element(
        "GlobalSettings",
        vec![],
        vec![leaf("Version", 1000), properties(list)],
    )
}

/// FBX's own reader finds no objects at all without a document that owns the scene.
fn documents() -> Element {
    let document = element(
        "Document",
        vec![DOCUMENT.into(), "Scene".into(), "Scene".into()],
        vec![properties(vec![]), leaf("RootNode", 0_i64)],
    );
    element("Documents", vec![], vec![leaf("Count", 1), document])
}

fn definitions(objects: &[Element]) -> Element {
    let mut counts: Vec<(&str, i32)> = vec![("GlobalSettings", 1)];
    for object in objects {
        match counts.iter_mut().find(|(name, _)| *name == object.name) {
            Some((_, count)) => *count += 1,
            None => counts.push((object.name, 1)),
        }
    }
    let total: i32 = counts.iter().map(|(_, count)| count).sum();
    let mut list = vec![leaf("Version", 100), leaf("Count", total)];
    list.extend(
        counts.into_iter().map(|(name, count)| {
            element("ObjectType", vec![name.into()], vec![leaf("Count", count)])
        }),
    );
    element("Definitions", vec![], list)
}

fn objects(scene: &Scene, name: &str, picture: &str) -> Vec<Element> {
    let mut list = vec![
        geometry(scene, name),
        element(
            "Model",
            // TexTools skips every mesh whose name does not end in a group and part number.
            vec![
                MESH.into(),
                named(&format!("{name} Part 0.0"), "Model"),
                "Mesh".into(),
            ],
            vec![
                leaf("Version", 232),
                properties(vec![]),
                element("Shading", vec![Value::Bool(true)], vec![]),
                leaf("Culling", "CullingOff"),
            ],
        ),
        element(
            "Material",
            vec![MATERIAL.into(), named("baked", "Material"), "".into()],
            vec![
                leaf("Version", 102),
                leaf("ShadingModel", "lambert"),
                leaf("MultiLayer", 0),
                properties(vec![vector("DiffuseColor", "Color", [1.0; 3])]),
            ],
        ),
        element(
            "Video",
            vec![VIDEO.into(), named("atlas", "Video"), "Clip".into()],
            vec![
                leaf("Type", "Clip"),
                leaf("UseMipMap", 0),
                leaf("Filename", picture),
                leaf("RelativeFilename", picture),
            ],
        ),
        element(
            "Texture",
            vec![TEXTURE.into(), named("atlas", "Texture"), "".into()],
            vec![
                leaf("Type", "TextureVideoClip"),
                leaf("Version", 202),
                element("TextureName", vec![named("atlas", "Texture")], vec![]),
                element("Media", vec![named("atlas", "Video")], vec![]),
                leaf("FileName", picture),
                leaf("RelativeFilename", picture),
            ],
        ),
    ];
    if !scene.bones.is_empty() {
        list.extend(skeleton(scene, name));
    }
    list
}

fn geometry(scene: &Scene, name: &str) -> Element {
    let mesh = &scene.mesh;
    let corners = || mesh.triangles.iter().flatten();
    let layer = |name, title: &str, mapping: &str, reference: &str, data: Vec<Element>| {
        let mut list = vec![
            leaf("Version", 101),
            leaf("Name", title),
            leaf("MappingInformationType", mapping),
            leaf("ReferenceInformationType", reference),
        ];
        list.extend(data);
        element(name, vec![0.into()], list)
    };
    // The last corner of a face is marked by flipping its bits.
    let indices: Vec<i32> = mesh
        .triangles
        .iter()
        .flat_map(|[a, b, c]| [a.point as i32, b.point as i32, !(c.point as i32)])
        .collect();
    let normals: Vec<f64> = corners().flat_map(|c| c.normal).collect();
    let uvs: Vec<f64> = corners().flat_map(|c| c.uv).collect();
    let uv_indices: Vec<i32> = (0..corners().count() as i32).collect();
    let used = [
        "LayerElementNormal",
        "LayerElementMaterial",
        "LayerElementUV",
    ];
    let layers = used.map(|kind| {
        element(
            "LayerElement",
            vec![],
            vec![leaf("Type", kind), leaf("TypedIndex", 0)],
        )
    });
    let mut layer_list = vec![leaf("Version", 100)];
    layer_list.extend(layers);
    element(
        "Geometry",
        vec![GEOMETRY.into(), named(name, "Geometry"), "Mesh".into()],
        vec![
            leaf("GeometryVersion", 124),
            leaf(
                "Vertices",
                mesh.points.iter().flatten().copied().collect::<Vec<f64>>(),
            ),
            leaf("PolygonVertexIndex", indices),
            layer(
                "LayerElementNormal",
                "",
                "ByPolygonVertex",
                "Direct",
                vec![leaf("Normals", normals)],
            ),
            layer(
                "LayerElementUV",
                "UVMap",
                "ByPolygonVertex",
                "IndexToDirect",
                vec![leaf("UV", uvs), leaf("UVIndex", uv_indices)],
            ),
            layer(
                "LayerElementMaterial",
                "",
                "AllSame",
                "IndexToDirect",
                vec![leaf("Materials", vec![0])],
            ),
            element("Layer", vec![0.into()], layer_list),
        ],
    )
}

fn bone_id(base: i64, bone: usize) -> i64 {
    base + bone as i64
}

/// Where every bone is when the skin is attached.
fn bind_poses(scene: &Scene) -> Vec<Matrix> {
    let mut poses: Vec<Matrix> = Vec::new();
    for bone in &scene.bones {
        let parent = bone.parent.map_or(Matrix::IDENTITY, |p| poses[p]);
        poses.push(bone.bind.unwrap_or_else(|| parent.times(&bone.local)));
    }
    poses
}

fn numbers(m: &Matrix) -> Vec<f64> {
    (0..4)
        .flat_map(|c| (0..4).map(move |r| m.0[r][c]))
        .collect()
}

fn skeleton(scene: &Scene, name: &str) -> Vec<Element> {
    let poses = bind_poses(scene);
    let mut list = Vec::new();
    let pose_node = |id: i64, m: &Matrix| {
        element(
            "PoseNode",
            vec![],
            vec![leaf("Node", id), leaf("Matrix", numbers(m))],
        )
    };
    let mut pose = vec![
        leaf("Type", "BindPose"),
        leaf("Version", 100),
        leaf("NbPoseNodes", 1 + scene.bones.len() as i32),
        pose_node(MESH, &Matrix::IDENTITY),
    ];
    for (n, bone) in scene.bones.iter().enumerate() {
        let [position, rotation, scale] = bone.local.decompose();
        list.push(element(
            "NodeAttribute",
            vec![
                bone_id(BONE_DATA, n).into(),
                named(&bone.name, "NodeAttribute"),
                "LimbNode".into(),
            ],
            vec![leaf("TypeFlags", "Skeleton")],
        ));
        list.push(element(
            "Model",
            vec![
                bone_id(BONES, n).into(),
                named(&bone.name, "Model"),
                "LimbNode".into(),
            ],
            vec![
                leaf("Version", 232),
                properties(vec![
                    vector("Lcl Translation", "Lcl Translation", position),
                    vector("Lcl Rotation", "Lcl Rotation", rotation),
                    vector("Lcl Scaling", "Lcl Scaling", scale),
                ]),
            ],
        ));
        pose.push(pose_node(bone_id(BONES, n), &poses[n]));
    }
    list.push(element(
        "Pose",
        vec![POSE.into(), named(name, "Pose"), "BindPose".into()],
        pose,
    ));
    list.push(element(
        "Deformer",
        vec![SKIN.into(), named(name, "Deformer"), "Skin".into()],
        vec![leaf("Version", 101), leaf("Link_DeformAcuracy", 50.0)],
    ));
    for (n, bone) in scene.bones.iter().enumerate() {
        let moved: Vec<(i32, f64)> = scene
            .mesh
            .weights
            .iter()
            .enumerate()
            .flat_map(|(point, list)| {
                list.iter()
                    .filter(|(b, _)| *b == n)
                    .map(move |(_, w)| (point as i32, *w))
            })
            .collect();
        let (points, weights): (Vec<i32>, Vec<f64>) = moved.into_iter().unzip();
        let mut cluster = vec![
            leaf("Version", 100),
            element("UserData", vec!["".into(), "".into()], vec![]),
        ];
        if !points.is_empty() {
            cluster.extend([leaf("Indexes", points), leaf("Weights", weights)]);
        }
        let to_bone = poses[n].inverse().unwrap_or(Matrix::IDENTITY);
        cluster.extend([
            leaf("Transform", numbers(&to_bone)),
            leaf("TransformLink", numbers(&poses[n])),
        ]);
        list.push(element(
            "Deformer",
            vec![
                bone_id(CLUSTERS, n).into(),
                named(&bone.name, "SubDeformer"),
                "Cluster".into(),
            ],
            cluster,
        ));
    }
    list
}

fn connections(scene: &Scene) -> Vec<Element> {
    let connect = |child: i64, parent: i64| {
        element("C", vec!["OO".into(), child.into(), parent.into()], vec![])
    };
    let color = vec![
        "OP".into(),
        TEXTURE.into(),
        MATERIAL.into(),
        "DiffuseColor".into(),
    ];
    let mut list = vec![
        connect(MESH, 0),
        connect(GEOMETRY, MESH),
        connect(MATERIAL, MESH),
        connect(VIDEO, TEXTURE),
        element("C", color, vec![]),
    ];
    if !scene.bones.is_empty() {
        list.push(connect(SKIN, GEOMETRY));
    }
    for (n, bone) in scene.bones.iter().enumerate() {
        list.push(connect(
            bone_id(BONES, n),
            bone.parent.map_or(0, |p| bone_id(BONES, p)),
        ));
        list.push(connect(bone_id(BONE_DATA, n), bone_id(BONES, n)));
        list.push(connect(bone_id(CLUSTERS, n), SKIN));
        list.push(connect(bone_id(BONES, n), bone_id(CLUSTERS, n)));
    }
    list
}
