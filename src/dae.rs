//! The .dae file: finds which texture every part uses, and rewrites the text to use one picture.
//! Only the UVs and materials change. The shape, bones and everything else stay as they are.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::Range;

use percent_encoding::percent_decode_str;
use roxmltree::{Document, Node};

use crate::atlas::{UvRange, Wrap};

pub type Result<T> = std::result::Result<T, String>;
pub type Ids<'a> = HashMap<&'a str, Node<'a, 'a>>;

#[derive(Clone, PartialEq, Debug)]
pub enum Paint {
    Texture { path: String, wrap: [Wrap; 2] },
    Color([f64; 4]),
}

pub struct Material<'a> {
    id: &'a str,
    pub paint: Paint,
    pub range: UvRange,
}

/// One block of faces with one material.
pub struct Part<'a> {
    pub faces: Node<'a, 'a>,
    pub material: usize,
    pub uv: Option<Uv<'a>>,
}

pub struct Uv<'a> {
    pub input: Node<'a, 'a>,
    source_id: &'a str,
    pub values: Vec<[f64; 2]>,
    used: HashSet<usize>,
}

pub struct Model<'a> {
    pub doc: &'a Document<'a>,
    pub ids: Ids<'a>,
    pub parts: Vec<Part<'a>>,
    pub materials: Vec<Material<'a>>,
}

impl<'a> Model<'a> {
    pub fn read(doc: &'a Document<'a>) -> Result<Self> {
        let ids: Ids = doc
            .descendants()
            .filter_map(|n| Some((n.attribute("id")?, n)))
            .collect();
        let bindings = bindings(doc, &ids)?;
        let mut materials: Vec<Material> = Vec::new();
        let mut parts: Vec<Part> = Vec::new();

        for faces in doc.descendants().filter(|n| is_faces(*n)) {
            let geometry = faces
                .ancestors()
                .find(|n| is(*n, "geometry"))
                .and_then(|g| g.attribute("id"));
            let key = geometry.zip(faces.attribute("material"));
            let Some(&id) = key.and_then(|key| bindings.get(&key)) else {
                continue;
            };
            let material = match materials.iter().position(|m| m.id == id) {
                Some(known) => known,
                None => {
                    materials.push(Material {
                        id,
                        paint: paint(id, &ids)?,
                        range: UvRange::ONE,
                    });
                    materials.len() - 1
                }
            };
            let uv = read_uv(faces, &ids)?;
            if uv.is_none() && matches!(materials[material].paint, Paint::Texture { .. }) {
                return Err(format!(
                    "material '{id}' has a texture, but a part using it has no UV map"
                ));
            }
            parts.push(Part {
                faces,
                material,
                uv,
            });
        }
        if parts.is_empty() {
            return Err("no parts with a material found in this model".into());
        }
        for (n, material) in materials.iter_mut().enumerate() {
            let uvs = parts
                .iter()
                .filter(|p| p.material == n)
                .filter_map(|p| p.uv.as_ref());
            material.range =
                UvRange::covering(uvs.flat_map(|uv| uv.used.iter().map(|i| uv.values[*i])));
        }
        Ok(Self {
            doc,
            ids,
            parts,
            materials,
        })
    }

    /// The new file. `move_uv` gets a material number and a UV, and returns the UV in the picture.
    pub fn rewrite(
        &self,
        picture: &str,
        move_uv: impl Fn(usize, [f64; 2]) -> [f64; 2],
    ) -> Result<String> {
        let mut edits: Vec<(Range<usize>, String)> = Vec::new();
        let mut new_sources: BTreeMap<usize, String> = BTreeMap::new();
        let mut made = HashSet::new();

        for (n, part) in self.parts.iter().enumerate() {
            let mesh = part.faces.parent_element().ok_or("faces outside a mesh")?;
            let vertices = child(mesh, "vertices").ok_or("a part has no vertices")?;
            let sources = new_sources.entry(vertices.range().start).or_default();
            match &part.uv {
                Some(uv) => {
                    // Parts with different materials can share a UV map, so each pair gets its own copy.
                    let id = format!("{}_atlas{}", uv.source_id, part.material);
                    edits.push((
                        attribute_value(uv.input, "source")?,
                        format!("#{}", escape(&id)),
                    ));
                    if made.insert(id.clone()) {
                        sources.push_str(&source(
                            &id,
                            uv.values.iter().map(|v| move_uv(part.material, *v)),
                        ));
                    }
                }
                None => {
                    // A plain color: every corner points at the middle of its tile.
                    let id = format!("atlas_color_{n}");
                    let largest = corners(part.faces)?
                        .into_iter()
                        .step_by(stride(part.faces))
                        .max();
                    let middle = move_uv(part.material, [0.5; 2]);
                    sources.push_str(&source(
                        &id,
                        std::iter::repeat_n(middle, 1 + largest.unwrap_or(0)),
                    ));
                    let last = children(part.faces, "input")
                        .last()
                        .ok_or("a part has no inputs")?
                        .range()
                        .end;
                    let input = format!(
                        "<input semantic=\"TEXCOORD\" source=\"#{id}\" offset=\"0\" set=\"0\"/>"
                    );
                    edits.push((last..last, input));
                }
            }
        }
        edits.extend(new_sources.into_iter().map(|(at, text)| (at..at, text)));

        for node in self
            .doc
            .descendants()
            .filter(|n| is(*n, "instance_material"))
        {
            let symbol = escape(node.attribute("symbol").unwrap_or_default());
            let uv = "<bind_vertex_input semantic=\"UVMap\" input_semantic=\"TEXCOORD\" input_set=\"0\"/>";
            let text = format!(
                "<instance_material symbol=\"{symbol}\" target=\"#baked_material\">{uv}</instance_material>"
            );
            edits.push((node.range(), text));
        }
        let root = self.doc.root_element();
        for library in ["library_images", "library_materials", "library_effects"] {
            edits.extend(children(root, library).map(|node| (node.range(), String::new())));
        }
        let start = child(root, "library_geometries")
            .ok_or("no shapes in this file")?
            .range()
            .start;
        edits.push((start..start, libraries(picture)));
        Ok(apply(self.doc.input_text(), edits))
    }
}

/// COLLADA 1.4 and 1.5 use different namespaces, so compare the bare name.
pub fn is(node: Node, name: &str) -> bool {
    node.is_element() && node.tag_name().name() == name
}

fn is_faces(node: Node) -> bool {
    ["triangles", "polylist", "polygons", "tristrips", "trifans"]
        .iter()
        .any(|name| is(node, name))
}

pub fn children<'a>(node: Node<'a, 'a>, name: &str) -> impl Iterator<Item = Node<'a, 'a>> {
    node.children().filter(move |c| is(*c, name))
}

pub fn child<'a>(node: Node<'a, 'a>, name: &str) -> Option<Node<'a, 'a>> {
    children(node, name).next()
}

pub fn descendant<'a>(node: Node<'a, 'a>, name: &str) -> Option<Node<'a, 'a>> {
    node.descendants().find(|c| is(*c, name))
}

pub fn text<'a>(node: Node<'a, 'a>) -> &'a str {
    node.text().unwrap_or_default().trim()
}

/// The id in an attribute like url="#id".
pub fn link<'a>(node: Node<'a, 'a>, attribute: &str) -> Option<&'a str> {
    node.attribute(attribute)?.strip_prefix('#')
}

/// Which material every (geometry, symbol) pair uses.
fn bindings<'a>(
    doc: &'a Document<'a>,
    ids: &Ids<'a>,
) -> Result<HashMap<(&'a str, &'a str), &'a str>> {
    let mut found = HashMap::new();
    for bind in doc.descendants().filter(|n| is(*n, "instance_material")) {
        let instance = bind.ancestors().find_map(|n| link(n, "url"));
        let geometry = instance.and_then(|id| geometry_of(id, ids));
        let (Some(geometry), Some(symbol), Some(material)) =
            (geometry, bind.attribute("symbol"), link(bind, "target"))
        else {
            continue;
        };
        if found
            .insert((geometry, symbol), material)
            .is_some_and(|old| old != material)
        {
            return Err(format!(
                "'{geometry}' is used twice with different materials, which is not supported"
            ));
        }
    }
    Ok(found)
}

/// Follows bones and shape keys down to the shape they move.
pub fn geometry_of<'a>(mut id: &'a str, ids: &Ids<'a>) -> Option<&'a str> {
    const DEEPEST: usize = 8;
    for _ in 0..DEEPEST {
        let node = *ids.get(id)?;
        if is(node, "geometry") {
            return Some(id);
        }
        id = node.children().find_map(|c| link(c, "source"))?;
    }
    None
}

fn read_uv<'a>(faces: Node<'a, 'a>, ids: &Ids<'a>) -> Result<Option<Uv<'a>>> {
    let input = children(faces, "input")
        .filter(|c| c.attribute("semantic") == Some("TEXCOORD"))
        .min_by_key(|c| number(*c, "set").unwrap_or(0));
    let Some(input) = input else { return Ok(None) };

    let source_id = link(input, "source").ok_or("a UV map has no source")?;
    let source = *ids.get(source_id).ok_or("a UV map is missing its data")?;
    let numbers: Vec<f64> = parse(text(
        descendant(source, "float_array").ok_or("a UV map has no numbers")?,
    ))?;
    let step = descendant(source, "accessor")
        .and_then(|a| number(a, "stride"))
        .unwrap_or(2);
    if step < 2 {
        return Err("a UV map has only one number per point".into());
    }
    let values: Vec<[f64; 2]> = numbers.chunks_exact(step).map(|c| [c[0], c[1]]).collect();

    let offset = number(input, "offset").unwrap_or(0);
    let used: HashSet<usize> = corners(faces)?
        .into_iter()
        .skip(offset)
        .step_by(stride(faces))
        .collect();
    if used.iter().any(|i| *i >= values.len()) {
        return Err("a UV map is shorter than the model says".into());
    }
    Ok(Some(Uv {
        input,
        source_id,
        values,
        used,
    }))
}

pub fn number(node: Node, attribute: &str) -> Option<usize> {
    node.attribute(attribute)?.parse().ok()
}

/// How many numbers describe one corner of a face.
pub fn stride(faces: Node) -> usize {
    let offsets = faces
        .children()
        .filter(|c| is(*c, "input"))
        .filter_map(|c| c.attribute("offset")?.parse::<usize>().ok());
    1 + offsets.max().unwrap_or(0)
}

pub fn corners(faces: Node) -> Result<Vec<usize>> {
    let mut all = Vec::new();
    for list in faces.descendants().filter(|c| is(*c, "p") || is(*c, "h")) {
        all.extend(parse::<usize>(list.text().unwrap_or_default())?);
    }
    Ok(all)
}

pub fn parse<T: std::str::FromStr>(text: &str) -> Result<Vec<T>> {
    text.split_ascii_whitespace()
        .map(|n| {
            n.parse()
                .map_err(|_| format!("'{n}' is not a valid number"))
        })
        .collect()
}

fn paint(material: &str, ids: &Ids) -> Result<Paint> {
    let incomplete = || format!("material '{material}' is incomplete");
    let instance = ids
        .get(material)
        .and_then(|m| descendant(*m, "instance_effect"))
        .ok_or_else(incomplete)?;
    let effect = *link(instance, "url")
        .and_then(|id| ids.get(id))
        .ok_or_else(incomplete)?;
    let diffuse = descendant(effect, "diffuse");

    if let Some(name) = diffuse
        .and_then(|d| child(d, "texture"))
        .and_then(|t| t.attribute("texture"))
    {
        let param = |sid: &str| {
            effect
                .descendants()
                .find(|n| is(*n, "newparam") && n.attribute("sid") == Some(sid))
        };
        let sampler = param(name);
        let image = sampler
            .and_then(|s| sampler_image(s, param))
            .unwrap_or(name);
        let file = ids
            .get(image)
            .and_then(|i| descendant(*i, "init_from"))
            .ok_or_else(incomplete)?;
        let path = file_path(text(descendant(file, "ref").unwrap_or(file)));
        let wrap =
            ["wrap_s", "wrap_t"].map(|w| match sampler.and_then(|s| descendant(s, w)).map(text) {
                Some("MIRROR") => Wrap::Mirror,
                Some("CLAMP" | "BORDER") => Wrap::Clamp,
                _ => Wrap::Repeat,
            });
        return Ok(Paint::Texture { path, wrap });
    }
    let color = diffuse
        .and_then(|d| child(d, "color"))
        .map(|c| parse::<f64>(text(c)))
        .transpose()?;
    Ok(Paint::Color(match color.as_deref() {
        Some([r, g, b, a, ..]) => [*r, *g, *b, *a],
        Some([r, g, b]) => [*r, *g, *b, 1.0],
        _ => [1.0; 4],
    }))
}

/// COLLADA 1.5 names the image in the sampler, 1.4 goes through a surface.
fn sampler_image<'a>(
    sampler: Node<'a, 'a>,
    param: impl Fn(&str) -> Option<Node<'a, 'a>>,
) -> Option<&'a str> {
    if let Some(image) = descendant(sampler, "instance_image") {
        return link(image, "url");
    }
    let surface = param(text(descendant(sampler, "source")?))?;
    descendant(surface, "init_from").map(text)
}

fn file_path(raw: &str) -> String {
    let path = raw
        .strip_prefix("file:///")
        .or_else(|| raw.strip_prefix("file://"))
        .unwrap_or(raw);
    percent_decode_str(path).decode_utf8_lossy().into_owned()
}

fn source(id: &str, uvs: impl ExactSizeIterator<Item = [f64; 2]>) -> String {
    let (id, count) = (escape(id), uvs.len());
    let numbers: Vec<String> = uvs.map(|[u, v]| format!("{u:.6} {v:.6}")).collect();
    let (numbers, total) = (numbers.join(" "), count * 2);
    format!(
        r##"<source id="{id}"><float_array id="{id}_array" count="{total}">{numbers}</float_array>
<technique_common><accessor source="#{id}_array" count="{count}" stride="2"><param name="S" type="float"/><param name="T" type="float"/></accessor></technique_common></source>
"##
    )
}

fn libraries(picture: &str) -> String {
    let picture = escape(picture);
    format!(
        r##"<library_images><image id="baked_image"><init_from>{picture}</init_from></image></library_images>
<library_effects><effect id="baked_effect"><profile_COMMON>
<newparam sid="baked_surface"><surface type="2D"><init_from>baked_image</init_from></surface></newparam>
<newparam sid="baked_sampler"><sampler2D><source>baked_surface</source></sampler2D></newparam>
<technique sid="common"><lambert><diffuse><texture texture="baked_sampler" texcoord="UVMap"/></diffuse></lambert></technique>
</profile_COMMON></effect></library_effects>
<library_materials><material id="baked_material" name="baked"><instance_effect url="#baked_effect"/></material></library_materials>
"##
    )
}

fn attribute_value(node: Node, name: &str) -> Result<Range<usize>> {
    let attribute = node
        .attributes()
        .find(|a| a.name() == name)
        .ok_or_else(|| format!("missing '{name}'"))?;
    Ok(attribute.range_value())
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('"', "&quot;")
}

fn apply(text: &str, mut edits: Vec<(Range<usize>, String)>) -> String {
    edits.sort_by_key(|(range, _)| (range.start, range.end));
    let mut out = String::with_capacity(text.len() * 2);
    let mut at = 0;
    for (range, new) in edits {
        out.push_str(&text[at..range.start]);
        out.push_str(&new);
        at = range.end;
    }
    out.push_str(&text[at..]);
    out
}
