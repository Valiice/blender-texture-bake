//! The little bit of 4x4 matrix math a skeleton needs. Rows first, positions are columns.

pub type Vec3 = [f64; 3];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Matrix(pub [[f64; 4]; 4]);

impl Matrix {
    pub const IDENTITY: Self = Self([
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]);

    /// Sixteen numbers, row by row, as a .dae writes them.
    pub fn from_rows(n: &[f64]) -> Option<Self> {
        let n: &[f64; 16] = n.try_into().ok()?;
        Some(Self(std::array::from_fn(|r| {
            std::array::from_fn(|c| n[r * 4 + c])
        })))
    }

    pub fn translation([x, y, z]: Vec3) -> Self {
        let mut m = Self::IDENTITY;
        (m.0[0][3], m.0[1][3], m.0[2][3]) = (x, y, z);
        m
    }

    pub fn scale(s: Vec3) -> Self {
        let mut m = Self::IDENTITY;
        for (i, s) in s.into_iter().enumerate() {
            m.0[i][i] = s;
        }
        m
    }

    pub fn rotation(axis: Vec3, degrees: f64) -> Self {
        let [x, y, z] = normalized(axis);
        let (s, c) = degrees.to_radians().sin_cos();
        let t = 1.0 - c;
        Self([
            [t * x * x + c, t * x * y - s * z, t * x * z + s * y, 0.0],
            [t * x * y + s * z, t * y * y + c, t * y * z - s * x, 0.0],
            [t * x * z - s * y, t * y * z + s * x, t * z * z + c, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ])
    }

    pub fn times(&self, other: &Self) -> Self {
        Self(std::array::from_fn(|r| {
            std::array::from_fn(|c| (0..4).map(|i| self.0[r][i] * other.0[i][c]).sum())
        }))
    }

    pub fn point(&self, p: Vec3) -> Vec3 {
        std::array::from_fn(|r| (0..3).map(|c| self.0[r][c] * p[c]).sum::<f64>() + self.0[r][3])
    }

    /// Normals need the inverse transpose, or they tilt when the scale is uneven.
    pub fn normal(&self, n: Vec3) -> Vec3 {
        let cofactors = self.cofactors();
        let sign = self.determinant().signum();
        normalized(std::array::from_fn(|r| {
            sign * (0..3).map(|c| cofactors[r][c] * n[c]).sum::<f64>()
        }))
    }

    pub fn determinant(&self) -> f64 {
        (0..3).map(|c| self.0[0][c] * self.cofactors()[0][c]).sum()
    }

    fn cofactors(&self) -> [[f64; 3]; 3] {
        let m = &self.0;
        std::array::from_fn(|r| {
            std::array::from_fn(|c| {
                let (r1, r2, c1, c2) = ((r + 1) % 3, (r + 2) % 3, (c + 1) % 3, (c + 2) % 3);
                m[r1][c1] * m[r2][c2] - m[r1][c2] * m[r2][c1]
            })
        })
    }

    /// None when the matrix flattens everything, so it cannot be undone.
    pub fn inverse(&self) -> Option<Self> {
        let determinant = self.determinant();
        if determinant.abs() < 1e-12 {
            return None;
        }
        let cofactors = self.cofactors();
        let mut out = Self::IDENTITY;
        for r in 0..3 {
            for c in 0..3 {
                out.0[r][c] = cofactors[c][r] / determinant;
            }
        }
        let moved = out.point([self.0[0][3], self.0[1][3], self.0[2][3]]);
        for (r, moved) in moved.into_iter().enumerate() {
            out.0[r][3] = -moved;
        }
        Some(out)
    }

    /// Position, rotation in degrees (X first, then Y, then Z) and scale.
    pub fn decompose(&self) -> [Vec3; 3] {
        let m = &self.0;
        let column = |c: usize| [m[0][c], m[1][c], m[2][c]];
        let mut scale = [0, 1, 2].map(|c| length(column(c)).max(1e-12));
        if self.determinant() < 0.0 {
            scale[0] = -scale[0];
        }
        let r = |row: usize, c: usize| m[row][c] / scale[c];
        let y = (-r(2, 0)).clamp(-1.0, 1.0).asin();
        let (x, z) = if r(2, 0).abs() < 1.0 - 1e-9 {
            (r(2, 1).atan2(r(2, 2)), r(1, 0).atan2(r(0, 0)))
        } else {
            ((-r(1, 2)).atan2(r(1, 1)), 0.0)
        };
        [column(3), [x, y, z].map(f64::to_degrees), scale]
    }
}

pub fn normalized(v: Vec3) -> Vec3 {
    let length = length(v);
    if length < 1e-12 {
        [0.0, 0.0, 1.0]
    } else {
        v.map(|c| c / length)
    }
}

fn length(v: Vec3) -> f64 {
    v.iter().map(|c| c * c).sum::<f64>().sqrt()
}

/// The direction a triangle faces.
pub fn face_normal([a, b, c]: [Vec3; 3]) -> Vec3 {
    let u: Vec3 = std::array::from_fn(|i| b[i] - a[i]);
    let v: Vec3 = std::array::from_fn(|i| c[i] - a[i]);
    normalized([
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ])
}
