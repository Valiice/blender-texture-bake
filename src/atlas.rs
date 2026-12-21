//! Pixels: places every texture in its own tile of one square picture.

use image::{Rgba, RgbaImage, imageops};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wrap {
    Repeat,
    Mirror,
    Clamp,
}

/// The part of a texture a model uses, in whole repeats. A normal texture is min 0, repeats 1.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct UvRange {
    pub min: [f64; 2],
    pub repeats: [f64; 2],
}

impl UvRange {
    pub const ONE: Self = Self {
        min: [0.0; 2],
        repeats: [1.0; 2],
    };

    pub fn covering(uvs: impl IntoIterator<Item = [f64; 2]>) -> Self {
        const ROUNDING: f64 = 1e-3;
        let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
        for uv in uvs {
            for axis in 0..2 {
                lo[axis] = lo[axis].min(uv[axis]);
                hi[axis] = hi[axis].max(uv[axis]);
            }
        }
        if lo[0] > hi[0] {
            return Self::ONE;
        }
        let min = lo.map(|v| (v + ROUNDING).floor());
        let repeats = [0, 1].map(|a| ((hi[a] - ROUNDING).ceil() - min[a]).max(1.0));
        Self { min, repeats }
    }
}

pub struct Tile {
    pub texture: RgbaImage,
    pub wrap: [Wrap; 2],
    pub range: UvRange,
}

/// Where the tiles sit in the picture. Every tile has a border so neighbours cannot bleed in.
pub struct Layout {
    size: u32,
    grid: u32,
    margin: u32,
}

impl Layout {
    pub fn new(size: u32, margin: u32, tiles: usize) -> Result<Self, String> {
        let grid = (tiles as f64).sqrt().ceil().max(1.0) as u32;
        if size / grid <= 2 * margin {
            return Err(format!(
                "{tiles} textures do not fit in {size} pixels, use a bigger --size"
            ));
        }
        Ok(Self { size, grid, margin })
    }

    fn tile_size(&self) -> u32 {
        self.size / self.grid
    }

    fn inner_size(&self) -> u32 {
        self.tile_size() - 2 * self.margin
    }

    /// Top left pixel of a tile, border included.
    fn origin(&self, tile: usize) -> [u32; 2] {
        let tile = tile as u32;
        [
            tile % self.grid * self.tile_size(),
            tile / self.grid * self.tile_size(),
        ]
    }

    /// Moves a UV from the old texture to its tile. V points up, pixels point down.
    pub fn map(&self, tile: usize, range: UvRange, uv: [f64; 2]) -> [f64; 2] {
        let [x, y] = self.origin(tile).map(f64::from);
        let (inner, margin, size) = (
            f64::from(self.inner_size()),
            f64::from(self.margin),
            f64::from(self.size),
        );
        let [u, v] = [0, 1].map(|a| (uv[a] - range.min[a]) / range.repeats[a]);
        [
            (x + margin + u * inner) / size,
            1.0 - (y + margin + (1.0 - v) * inner) / size,
        ]
    }

    pub fn paint(&self, tiles: &[Tile]) -> RgbaImage {
        let mut picture = RgbaImage::new(self.size, self.size);
        for (n, tile) in tiles.iter().enumerate() {
            let [x, y] = self.origin(n).map(i64::from);
            imageops::replace(&mut picture, &self.paint_tile(tile), x, y);
        }
        picture
    }

    fn paint_tile(&self, tile: &Tile) -> RgbaImage {
        let inner = f64::from(self.inner_size());
        let texture = shrink_to_fit(tile, inner);
        let (w, h) = (f64::from(texture.width()), f64::from(texture.height()));
        let UvRange { min, repeats } = tile.range;
        RgbaImage::from_fn(self.tile_size(), self.tile_size(), |px, py| {
            let along = |p: u32| (f64::from(p) + 0.5 - f64::from(self.margin)) / inner;
            let u = min[0] + along(px) * repeats[0];
            let v = min[1] + (1.0 - along(py)) * repeats[1];
            sample(&texture, tile.wrap, u * w - 0.5, (1.0 - v) * h - 0.5)
        })
    }
}

/// Sampling a texture that is bigger than its tile would skip pixels, so scale it down first.
fn shrink_to_fit(tile: &Tile, inner: f64) -> RgbaImage {
    let limit = |repeats: f64| ((inner / repeats).ceil() as u32).max(1);
    let (w, h) = tile.texture.dimensions();
    let (new_w, new_h) = (
        w.min(limit(tile.range.repeats[0])),
        h.min(limit(tile.range.repeats[1])),
    );
    if (new_w, new_h) == (w, h) {
        return tile.texture.clone();
    }
    imageops::resize(&tile.texture, new_w, new_h, imageops::FilterType::Triangle)
}

fn sample(texture: &RgbaImage, wrap: [Wrap; 2], x: f64, y: f64) -> Rgba<u8> {
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let pixel = |dx: i64, dy: i64| {
        let px = wrapped(wrap[0], x0 as i64 + dx, texture.width());
        let py = wrapped(wrap[1], y0 as i64 + dy, texture.height());
        texture.get_pixel(px, py).0.map(f64::from)
    };
    let (a, b, c, d) = (pixel(0, 0), pixel(1, 0), pixel(0, 1), pixel(1, 1));
    Rgba(std::array::from_fn(|i| {
        let top = a[i] * (1.0 - fx) + b[i] * fx;
        let bottom = c[i] * (1.0 - fx) + d[i] * fx;
        (top * (1.0 - fy) + bottom * fy).round() as u8
    }))
}

fn wrapped(wrap: Wrap, position: i64, length: u32) -> u32 {
    let length = i64::from(length);
    let position = match wrap {
        Wrap::Repeat => position.rem_euclid(length),
        Wrap::Clamp => position.clamp(0, length - 1),
        Wrap::Mirror => {
            let p = position.rem_euclid(2 * length);
            if p < length { p } else { 2 * length - 1 - p }
        }
    };
    position as u32
}
