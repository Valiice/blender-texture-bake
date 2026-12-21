//! Drag a .dae onto the exe: all its textures become one picture, next to a copy of the model.

mod atlas;
mod dae;
mod fbx;
mod matrix;
mod scene;
#[cfg(test)]
mod tests;

use std::ffi::OsString;
use std::fs;
use std::io::{Write, stdin, stdout};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use atlas::{Layout, Tile, Wrap};
use dae::{Material, Model, Paint, Result};
use image::{Rgba, RgbaImage};
use scene::Scene;

const USAGE: &str =
    "Usage: bake-atlas model.dae [more.dae ...] [--out FOLDER] [--size 1024] [--margin 8]";

/// The other textures an FFXIV material wants next to the color, without any detail in them.
const FFXIV_BLANKS: [(&str, Rgba<u8>); 3] = [
    ("normal", Rgba([128, 128, 255, 255])), // flat, blue is how solid it is
    ("mask", Rgba([0, 128, 255, 255])),     // no shine, blue is no shadow
    ("index", Rgba([0, 255, 0, 255])),      // everything on the first row of the color table
];
const BLANK_SIZE: u32 = 64;

struct Options {
    models: Vec<PathBuf>,
    out: Option<PathBuf>,
    size: u32,
    margin: u32,
}

fn main() -> ExitCode {
    let own_window = opened_by_explorer();
    let result = read_options(own_window).and_then(|options| bake_all(&options));
    if let Err(error) = &result {
        eprintln!("{error}");
    }
    if own_window {
        ask("\nPress Enter to close.");
    }
    if result.is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn read_options(own_window: bool) -> Result<Options> {
    let mut options = Options {
        models: Vec::new(),
        out: None,
        size: 1024,
        margin: 8,
    };
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .ok_or_else(|| format!("{} needs a value\n{USAGE}", arg.display()))
        };
        match arg.to_str() {
            Some("--out") => options.out = Some(value()?.into()),
            Some("--size") => options.size = number(&value()?)?,
            Some("--margin") => options.margin = number(&value()?)?,
            Some(flag) if flag.starts_with('-') => return Err(USAGE.into()),
            _ => options.models.push(arg.into()),
        }
    }
    if options.models.is_empty() && own_window {
        let path = ask("Drag a .dae file into this window and press Enter:\n");
        options.models.push(path.trim().trim_matches('"').into());
    }
    if options.models.is_empty() {
        return Err(USAGE.into());
    }
    if !(16..=8192).contains(&options.size) || options.margin > 256 {
        return Err("--size must be 16 to 8192 and --margin 0 to 256".into());
    }
    Ok(options)
}

fn number(value: &OsString) -> Result<u32> {
    value
        .to_str()
        .and_then(|v| v.parse().ok())
        .ok_or_else(|| format!("not a number: {}", value.display()))
}

fn bake_all(options: &Options) -> Result<()> {
    let mut failed = 0;
    for model in &options.models {
        match bake(model, options) {
            Ok(folder) => println!("Done: {}", folder.display()),
            Err(error) => {
                eprintln!("{}: {error}", model.display());
                failed += 1;
            }
        }
    }
    if failed == 0 {
        Ok(())
    } else {
        Err(format!("{failed} of {} failed", options.models.len()))
    }
}

fn bake(path: &Path, options: &Options) -> Result<PathBuf> {
    if !path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("dae"))
    {
        return Err(
            "only .dae files work here, use bake_atlas.py in Blender for other formats".into(),
        );
    }
    let text = fs::read_to_string(path).map_err(|e| format!("cannot read the file: {e}"))?;
    let xml = roxmltree::ParsingOptions {
        allow_dtd: true,
        ..Default::default()
    };
    let doc = roxmltree::Document::parse_with_options(text.trim_start_matches('\u{feff}'), xml)
        .map_err(|e| format!("not a valid .dae file: {e}"))?;
    let model = Model::read(&doc)?;
    let folder = path.parent().unwrap_or(Path::new(""));
    let tiles = load_tiles(&model.materials, folder)?;
    let layout = Layout::new(options.size, options.margin, tiles.len())?;

    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let picture = format!("{stem}_atlas.png");
    let move_uv = |n: usize, uv| layout.map(n, model.materials[n].range, uv);
    let rewritten = model.rewrite(&picture, move_uv)?;
    let scene = Scene::read(&model, move_uv)?;

    let out = options.out.clone().unwrap_or_else(|| folder.join("baked"));
    fs::create_dir_all(&out).map_err(|e| format!("cannot create {}: {e}", out.display()))?;
    save(&layout.paint(&tiles), &out.join(&picture))?;
    for (name, color) in FFXIV_BLANKS {
        save(
            &RgbaImage::from_pixel(BLANK_SIZE, BLANK_SIZE, color),
            &out.join(format!("{stem}_{name}.png")),
        )?;
    }
    let write = |name: String, data: &[u8]| {
        fs::write(out.join(name), data).map_err(|e| format!("cannot save the model: {e}"))
    };
    write(format!("{stem}_baked.dae"), rewritten.as_bytes())?;
    write(
        format!("{stem}_baked.fbx"),
        &fbx::write(&scene, &stem, &picture),
    )?;
    Ok(out)
}

fn save(picture: &RgbaImage, path: &Path) -> Result<()> {
    picture
        .save(path)
        .map_err(|e| format!("cannot save {}: {e}", path.display()))
}

fn load_tiles(materials: &[Material], folder: &Path) -> Result<Vec<Tile>> {
    let missing: Vec<&str> = materials
        .iter()
        .filter_map(|m| match &m.paint {
            Paint::Texture { path, .. } if !folder.join(path).is_file() => Some(path.as_str()),
            _ => None,
        })
        .collect();
    if !missing.is_empty() {
        return Err(format!(
            "missing textures, put them next to the model: {}",
            missing.join(", ")
        ));
    }
    materials.iter().map(|m| load_tile(m, folder)).collect()
}

fn load_tile(material: &Material, folder: &Path) -> Result<Tile> {
    let (texture, wrap) = match &material.paint {
        Paint::Color(color) => (RgbaImage::from_pixel(1, 1, srgb(*color)), [Wrap::Clamp; 2]),
        Paint::Texture { path, wrap } => {
            let picture =
                image::open(folder.join(path)).map_err(|e| format!("cannot open {path}: {e}"))?;
            (picture.to_rgba8(), *wrap)
        }
    };
    Ok(Tile {
        texture,
        wrap,
        range: material.range,
    })
}

/// Blender reads model colors as linear, pictures are sRGB.
fn srgb([r, g, b, a]: [f64; 4]) -> Rgba<u8> {
    let encode = |c: f64| {
        if c <= 0.003_130_8 {
            c * 12.92
        } else {
            1.055 * c.powf(1.0 / 2.4) - 0.055
        }
    };
    let byte = |c: f64| (c * 255.0).round() as u8;
    Rgba([byte(encode(r)), byte(encode(g)), byte(encode(b)), byte(a)])
}

fn ask(question: &str) -> String {
    print!("{question}");
    let _ = stdout().flush();
    let mut answer = String::new();
    let _ = stdin().read_line(&mut answer);
    answer
}

/// True when this program is alone in its window, which then closes as soon as it ends.
fn opened_by_explorer() -> bool {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetConsoleProcessList(list: *mut u32, count: u32) -> u32;
    }
    let mut list = [0u32; 2];
    // SAFETY: the pointer and length describe the same live array.
    unsafe { GetConsoleProcessList(list.as_mut_ptr(), 2) == 1 }
}
