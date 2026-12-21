//! The model as plain numbers: one joined mesh of triangles, its bones and its weights.

use std::collections::HashMap;

use roxmltree::Node;

use crate::dae::{
    Model, Result, child, children, corners, descendant, geometry_of, is, link, number, parse,
    stride, text,
};
use crate::matrix::{Matrix, Vec3, face_normal};

pub struct Bone {
    pub name: String,
    pub parent: Option<usize>,
    pub local: Matrix,
    /// Where the bone was when the skin was attached. Only bones that move the skin have it.
    pub bind: Option<Matrix>,
}

#[derive(Clone, Copy)]
pub struct Corner {
    pub point: usize,
    pub normal: Vec3,
    pub uv: [f64; 2],
}

#[derive(Default)]
pub struct Mesh {
    pub points: Vec<Vec3>,
    /// For every point, the bones that move it and how much.
    pub weights: Vec<Vec<(usize, f64)>>,
    pub triangles: Vec<[Corner; 3]>,
}

pub struct Scene {
    pub up: char,
    pub meters_per_unit: f64,
    pub bones: Vec<Bone>,
    pub mesh: Mesh,
}

/// One use of a shape in the model.
struct Instance<'a> {
    geometry: &'a str,
    skin: Option<Node<'a, 'a>>,
    world: Matrix,
}

#[derive(Default)]
struct Walk<'a> {
    bones: Vec<Bone>,
    /// Bones are named by sid in one kind of file and by id in the other.
    bone_names: HashMap<&'a str, usize>,
    instances: Vec<Instance<'a>>,
}

impl Scene {
    pub fn read(model: &Model, move_uv: impl Fn(usize, [f64; 2]) -> [f64; 2]) -> Result<Self> {
        let root = model.doc.root_element();
        let mut walk = Walk::default();
        for scene in root.descendants().filter(|n| is(*n, "visual_scene")) {
            for node in children(scene, "node") {
                walk.node(node, None, &Matrix::IDENTITY, &Matrix::IDENTITY, model)?;
            }
        }

        let mut mesh = Mesh::default();
        for instance in &walk.instances {
            add_instance(
                &mut mesh,
                instance,
                &mut walk.bones,
                &walk.bone_names,
                model,
                &move_uv,
            )?;
        }
        if mesh.triangles.is_empty() {
            return Err("the model has no visible shapes".into());
        }
        let asset = child(root, "asset");
        let up = asset.and_then(|a| child(a, "up_axis")).map(text);
        let meter = asset
            .and_then(|a| child(a, "unit"))
            .and_then(|u| u.attribute("meter"));
        Ok(Self {
            up: up.and_then(|u| u.chars().next()).unwrap_or('Y'),
            meters_per_unit: meter.and_then(|m| m.parse().ok()).unwrap_or(1.0),
            bones: walk.bones,
            mesh,
        })
    }
}

impl<'a> Walk<'a> {
    /// `since_bone` is the movement since the closest parent bone, `world` since the root.
    fn node(
        &mut self,
        node: Node<'a, 'a>,
        parent: Option<usize>,
        since_bone: &Matrix,
        world: &Matrix,
        model: &Model<'a>,
    ) -> Result<()> {
        let own = transform(node)?;
        let world = world.times(&own);
        let mut since_bone = since_bone.times(&own);
        let mut parent = parent;
        if node.attribute("type") == Some("JOINT") {
            let index = self.bones.len();
            let names = ["sid", "id", "name"].map(|a| node.attribute(a));
            for name in names.into_iter().flatten() {
                self.bone_names.entry(name).or_insert(index);
            }
            let name = node.attribute("name").or(names[0]).or(names[1]);
            let name = name.map_or_else(|| format!("bone_{index}"), str::to_owned);
            self.bones.push(Bone {
                name,
                parent,
                local: since_bone,
                bind: None,
            });
            (parent, since_bone) = (Some(index), Matrix::IDENTITY);
        }
        for inner in node.children() {
            if is(inner, "node") {
                self.node(inner, parent, &since_bone, &world, model)?;
            } else if is(inner, "instance_geometry") || is(inner, "instance_controller") {
                let id = link(inner, "url").ok_or("a shape in the scene has no link")?;
                let geometry =
                    geometry_of(id, &model.ids).ok_or("a shape in the scene is missing")?;
                let skin = model.ids.get(id).and_then(|c| child(*c, "skin"));
                self.instances.push(Instance {
                    geometry,
                    skin,
                    world,
                });
            }
        }
        Ok(())
    }
}

fn transform(node: Node) -> Result<Matrix> {
    let mut all = Matrix::IDENTITY;
    for step in node.children().filter(Node::is_element) {
        let name = step.tag_name().name();
        if !["matrix", "translate", "rotate", "scale"].contains(&name) {
            continue;
        }
        let numbers: Vec<f64> = parse(text(step))?;
        let matrix = match (name, numbers.as_slice()) {
            ("matrix", n) => Matrix::from_rows(n),
            ("translate", [x, y, z]) => Some(Matrix::translation([*x, *y, *z])),
            ("scale", [x, y, z]) => Some(Matrix::scale([*x, *y, *z])),
            ("rotate", [x, y, z, angle]) => Some(Matrix::rotation([*x, *y, *z], *angle)),
            _ => None,
        };
        all = all
            .times(&matrix.ok_or_else(|| format!("a <{name}> has the wrong amount of numbers"))?);
    }
    Ok(all)
}

fn add_instance(
    mesh: &mut Mesh,
    instance: &Instance,
    bones: &mut [Bone],
    bone_names: &HashMap<&str, usize>,
    model: &Model,
    move_uv: &impl Fn(usize, [f64; 2]) -> [f64; 2],
) -> Result<()> {
    let geometry = *model
        .ids
        .get(instance.geometry)
        .ok_or("a shape is missing")?;
    let shape = child(geometry, "mesh").ok_or("only mesh shapes are supported")?;
    let vertices = child(shape, "vertices").ok_or("a shape has no vertices")?;
    let points = vectors(
        input(vertices, "POSITION").ok_or("a shape has no positions")?,
        model,
    )?;

    // A skin is placed by its bones, so the scene position of the node does not count.
    let place = match instance.skin.and_then(|s| child(s, "bind_shape_matrix")) {
        Some(bind) => {
            Matrix::from_rows(&parse::<f64>(text(bind))?).ok_or("a skin has a broken matrix")?
        }
        None if instance.skin.is_some() => Matrix::IDENTITY,
        None => instance.world,
    };
    let first = mesh.points.len();
    mesh.points.extend(points.iter().map(|p| place.point(*p)));
    match instance.skin {
        Some(skin) => mesh
            .weights
            .extend(read_skin(skin, points.len(), bones, bone_names, model)?),
        None => mesh.weights.resize(mesh.points.len(), Vec::new()),
    }

    let shared_normals = input(vertices, "NORMAL")
        .map(|i| vectors(i, model))
        .transpose()?;
    for part in model
        .parts
        .iter()
        .filter(|p| p.faces.parent_element() == Some(shape))
    {
        let faces = part.faces;
        let position = input(faces, "VERTEX")
            .and_then(|i| number(i, "offset"))
            .unwrap_or(0);
        let own_normals = match input(faces, "NORMAL") {
            Some(i) => Some((number(i, "offset").unwrap_or(0), vectors(i, model)?)),
            None => None,
        };
        let uv_offset = part
            .uv
            .as_ref()
            .and_then(|uv| number(uv.input, "offset"))
            .unwrap_or(0);
        for triangle in triangles(faces)? {
            let mut corners = Vec::with_capacity(3);
            for corner in &triangle {
                let index = |offset: usize| corner.get(offset).copied().unwrap_or(usize::MAX);
                let point = index(position);
                if point >= points.len() {
                    return Err("a face uses a point that does not exist".into());
                }
                let normal = match (&own_normals, &shared_normals) {
                    (Some((offset, normals)), _) => normals.get(index(*offset)),
                    (None, Some(normals)) => normals.get(point),
                    (None, None) => None,
                };
                let old_uv = part
                    .uv
                    .as_ref()
                    .map_or([0.5; 2], |uv| uv.values[index(uv_offset)]);
                corners.push((first + point, normal, move_uv(part.material, old_uv)));
            }
            let flat = face_normal([0, 1, 2].map(|i| mesh.points[corners[i].0]));
            let mut done = [0, 1, 2].map(|i| {
                let (point, normal, uv) = corners[i];
                Corner {
                    point,
                    normal: normal.map_or(flat, |n| place.normal(*n)),
                    uv,
                }
            });
            if place.determinant() < 0.0 {
                done.reverse();
            }
            mesh.triangles.push(done);
        }
    }
    Ok(())
}

/// Every triangle has three corners, and every corner has one number per input.
fn triangles(faces: Node) -> Result<Vec<[Vec<usize>; 3]>> {
    let step = stride(faces);
    let split = |numbers: &[usize]| {
        numbers
            .chunks_exact(step)
            .map(<[usize]>::to_vec)
            .collect::<Vec<_>>()
    };
    let fan = |c: &[Vec<usize>]| {
        (2..c.len())
            .map(|i| [c[0].clone(), c[i - 1].clone(), c[i].clone()])
            .collect::<Vec<_>>()
    };
    let kind = faces.tag_name().name();
    if kind == "triangles" || kind == "polylist" {
        let all = split(&corners(faces)?);
        let sizes = match child(faces, "vcount") {
            Some(sizes) => parse::<usize>(text(sizes))?,
            None => vec![3; all.len() / 3],
        };
        if sizes.iter().sum::<usize>() != all.len() {
            return Err("the faces do not match their corner count".into());
        }
        let mut rest = all.as_slice();
        let mut out = Vec::new();
        for size in sizes {
            let (face, after) = rest.split_at(size);
            out.extend(fan(face));
            rest = after;
        }
        return Ok(out);
    }
    if descendant(faces, "ph").is_some() {
        return Err("faces with holes are not supported".into());
    }
    let mut out = Vec::new();
    for list in children(faces, "p") {
        let c = split(&parse::<usize>(text(list))?);
        if kind == "tristrips" {
            // Every second triangle of a strip is written backwards.
            out.extend((2..c.len()).map(|i| {
                let (a, b) = if i % 2 == 0 {
                    (i - 2, i - 1)
                } else {
                    (i - 1, i - 2)
                };
                [c[a].clone(), c[b].clone(), c[i].clone()]
            }));
        } else {
            out.extend(fan(&c));
        }
    }
    Ok(out)
}

fn read_skin(
    skin: Node,
    points: usize,
    bones: &mut [Bone],
    bone_names: &HashMap<&str, usize>,
    model: &Model,
) -> Result<Vec<Vec<(usize, f64)>>> {
    let joints = child(skin, "joints").ok_or("a skin has no bones")?;
    let weights = child(skin, "vertex_weights").ok_or("a skin has no weights")?;
    let source = |node, semantic| {
        let input = input(node, semantic).ok_or_else(|| format!("a skin has no {semantic}"))?;
        link(input, "source")
            .and_then(|id| model.ids.get(id))
            .copied()
            .ok_or("a skin is missing data".to_owned())
    };

    let names = source(joints, "JOINT")?;
    let names = descendant(names, "Name_array").or_else(|| descendant(names, "IDREF_array"));
    let mut used = Vec::new();
    for name in text(names.ok_or("a skin does not name its bones")?).split_ascii_whitespace() {
        used.push(
            *bone_names
                .get(name)
                .ok_or_else(|| format!("bone '{name}' does not exist"))?,
        );
    }
    let binds = source(joints, "INV_BIND_MATRIX")?;
    let binds: Vec<f64> = parse(text(
        descendant(binds, "float_array").ok_or("a skin has no bind matrices")?,
    ))?;
    for (bone, bind) in used.iter().zip(binds.as_chunks::<16>().0) {
        bones[*bone].bind = Matrix::from_rows(bind).and_then(|m| m.inverse());
    }

    let values = source(weights, "WEIGHT")?;
    let values: Vec<f64> = parse(text(
        descendant(values, "float_array").ok_or("a skin has no weights")?,
    ))?;
    let offset = |semantic| {
        input(weights, semantic)
            .and_then(|i| number(i, "offset"))
            .unwrap_or(0)
    };
    let (joint_at, weight_at, step) = (offset("JOINT"), offset("WEIGHT"), stride(weights));
    let counts: Vec<usize> = parse(child(weights, "vcount").map_or("", text))?;
    let pairs: Vec<i64> = parse(child(weights, "v").map_or("", text))?;
    if counts.len() != points || counts.iter().sum::<usize>() * step != pairs.len() {
        return Err("a skin does not match its shape".into());
    }
    let mut pairs = pairs.chunks_exact(step);
    let mut out = Vec::with_capacity(points);
    for count in counts {
        let mut point = Vec::new();
        for pair in pairs.by_ref().take(count) {
            // Bone -1 means "do not move", which is the same as no bone.
            let Ok(joint) = usize::try_from(pair[joint_at]) else {
                continue;
            };
            let weight = usize::try_from(pair[weight_at])
                .ok()
                .and_then(|w| values.get(w));
            let (bone, weight) = used
                .get(joint)
                .zip(weight)
                .ok_or("a skin uses data that does not exist")?;
            if *weight > 0.0 {
                point.push((*bone, *weight));
            }
        }
        out.push(point);
    }
    Ok(out)
}

fn input<'a>(node: Node<'a, 'a>, semantic: &str) -> Option<Node<'a, 'a>> {
    children(node, "input").find(|i| i.attribute("semantic") == Some(semantic))
}

fn vectors(input: Node, model: &Model) -> Result<Vec<Vec3>> {
    let source = link(input, "source")
        .and_then(|id| model.ids.get(id))
        .ok_or("a shape is missing data")?;
    let numbers: Vec<f64> = parse(text(
        descendant(*source, "float_array").ok_or("a shape has no numbers")?,
    ))?;
    let step = descendant(*source, "accessor")
        .and_then(|a| number(a, "stride"))
        .unwrap_or(3);
    if step < 3 {
        return Err("a shape has less than three numbers per point".into());
    }
    Ok(numbers
        .chunks_exact(step)
        .map(|c| [c[0], c[1], c[2]])
        .collect())
}
