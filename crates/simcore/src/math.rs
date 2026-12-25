//! Portable maths. Only + - * / sqrt, floor and bit casts are used, so native and wasm agree bit for bit.
use serde::{Deserialize, Serialize};

pub const PI: f32 = std::f32::consts::PI;
pub const TAU: f32 = std::f32::consts::TAU;
const PI64: f64 = std::f64::consts::PI;

/// A point on the ground plane.
#[derive(Clone, Copy, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct V2 {
    pub x: f32,
    pub z: f32,
}

pub fn v2(x: f32, z: f32) -> V2 {
    V2 { x, z }
}

impl V2 {
    pub fn dist(self, o: V2) -> f32 {
        self.dist2(o).sqrt()
    }
    pub fn dist2(self, o: V2) -> f32 {
        let (dx, dz) = (self.x - o.x, self.z - o.z);
        dx * dx + dz * dz
    }
    pub fn dot(self, o: V2) -> f32 {
        self.x * o.x + self.z * o.z
    }
    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }
    /// Unit vector, or +z for a zero vector.
    pub fn norm(self) -> V2 {
        let l = self.len();
        if l < 1e-6 {
            v2(0.0, 1.0)
        } else {
            v2(self.x / l, self.z / l)
        }
    }
    pub fn lerp(self, o: V2, t: f32) -> V2 {
        v2(self.x + (o.x - self.x) * t, self.z + (o.z - self.z) * t)
    }
}

impl std::ops::Add for V2 {
    type Output = V2;
    fn add(self, o: V2) -> V2 {
        v2(self.x + o.x, self.z + o.z)
    }
}
impl std::ops::Sub for V2 {
    type Output = V2;
    fn sub(self, o: V2) -> V2 {
        v2(self.x - o.x, self.z - o.z)
    }
}
impl std::ops::Mul<f32> for V2 {
    type Output = V2;
    fn mul(self, k: f32) -> V2 {
        v2(self.x * k, self.z * k)
    }
}

fn sin64(x: f64) -> f64 {
    // Reduce to [-pi/2, pi/2], then a Taylor polynomial (error far below f32 precision).
    let mut a = x - (x / (2.0 * PI64)).floor() * 2.0 * PI64;
    if a > PI64 {
        a -= 2.0 * PI64;
    }
    if a > PI64 / 2.0 {
        a = PI64 - a;
    } else if a < -PI64 / 2.0 {
        a = -PI64 - a;
    }
    let s = a * a;
    a * (1.0
        + s * (-1.0 / 6.0
            + s * (1.0 / 120.0
                + s * (-1.0 / 5040.0
                    + s * (1.0 / 362880.0 + s * (-1.0 / 39916800.0 + s * (1.0 / 6227020800.0)))))))
}

pub fn sin(x: f32) -> f32 {
    sin64(x as f64) as f32
}
pub fn cos(x: f32) -> f32 {
    sin64(x as f64 + PI64 / 2.0) as f32
}

fn atan64(x: f64) -> f64 {
    if x < 0.0 {
        return -atan64(-x);
    }
    if x > 1.0 {
        return PI64 / 2.0 - atan64(1.0 / x);
    }
    // Halve the argument twice: atan(x) = 2 atan(x / (1 + sqrt(1 + x^2)))
    let h = x / (1.0 + (1.0 + x * x).sqrt());
    let q = h / (1.0 + (1.0 + h * h).sqrt());
    let s = q * q;
    let p = q
        * (1.0 - s * (1.0 / 3.0 - s * (1.0 / 5.0 - s * (1.0 / 7.0 - s * (1.0 / 9.0 - s * (1.0 / 11.0 - s / 13.0))))));
    4.0 * p
}

/// atan2(y, x) in (-pi, pi].
pub fn atan2(y: f32, x: f32) -> f32 {
    let (y, x) = (y as f64, x as f64);
    let r = if x == 0.0 && y == 0.0 {
        0.0
    } else if x > 0.0 {
        atan64(y / x)
    } else if x < 0.0 {
        if y >= 0.0 {
            atan64(y / x) + PI64
        } else {
            atan64(y / x) - PI64
        }
    } else if y > 0.0 {
        PI64 / 2.0
    } else {
        -PI64 / 2.0
    };
    r as f32
}

pub fn exp(x: f32) -> f32 {
    let x = (x as f64).clamp(-80.0, 80.0);
    let ln2 = std::f64::consts::LN_2;
    let k = (x / ln2 + 0.5).floor();
    let r = x - k * ln2;
    let mut term = 1.0;
    let mut sum = 1.0;
    let mut i = 1.0;
    while i < 14.0 {
        term *= r / i;
        sum += term;
        i += 1.0;
    }
    (sum * f64::from_bits(((1023 + k as i64) as u64) << 52)) as f32
}

/// Yaw that faces along a direction (forward = (sin yaw, cos yaw)).
pub fn yaw_of(dir: V2) -> f32 {
    atan2(dir.x, dir.z)
}
pub fn forward(yaw: f32) -> V2 {
    v2(sin(yaw), cos(yaw))
}
/// Wrap an angle to (-pi, pi].
pub fn wrap(a: f32) -> f32 {
    let r = a - (a / TAU).floor() * TAU;
    if r > PI {
        r - TAU
    } else {
        r
    }
}

const H: f32 = std::f32::consts::FRAC_1_SQRT_2;
/// (sin, cos) of rot * 45 degrees, exact at right angles.
pub fn rot_sc(rot: u8) -> (f32, f32) {
    match rot % 8 {
        0 => (0.0, 1.0),
        1 => (H, H),
        2 => (1.0, 0.0),
        3 => (H, -H),
        4 => (0.0, -1.0),
        5 => (-H, -H),
        6 => (-1.0, 0.0),
        _ => (-H, H),
    }
}
/// Turn an object-space offset into world axes.
pub fn rotate(rot: u8, p: V2) -> V2 {
    let (s, c) = rot_sc(rot);
    v2(p.x * c + p.z * s, -p.x * s + p.z * c)
}
/// The inverse of `rotate`.
pub fn unrotate(rot: u8, p: V2) -> V2 {
    let (s, c) = rot_sc(rot);
    v2(p.x * c - p.z * s, p.x * s + p.z * c)
}

pub fn clamp01(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matches_std() {
        let mut x = -20.0f32;
        while x < 20.0 {
            assert!((sin(x) - x.sin()).abs() < 2e-6, "sin {x}");
            assert!((cos(x) - x.cos()).abs() < 2e-6, "cos {x}");
            assert!((exp(x * 0.2) / (x * 0.2).exp() - 1.0).abs() < 1e-5, "exp {x}");
            for y in [-3.0f32, -0.5, 0.0, 0.7, 9.0] {
                assert!((atan2(y, x) - y.atan2(x)).abs() < 1e-5, "atan2 {y} {x}");
            }
            x += 0.137;
        }
    }
    #[test]
    fn rotation_roundtrip_and_facing() {
        for r in 0..8 {
            let p = v2(0.3, 1.2);
            assert!(unrotate(r, rotate(r, p)).dist(p) < 1e-5);
            let f = rotate(r, v2(0.0, 1.0));
            assert!(f.dist(forward(r as f32 * PI / 4.0)) < 1e-5);
        }
    }
}
