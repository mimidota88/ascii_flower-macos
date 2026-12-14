//! Маленький 3D-движок для ASCII-сцен: векторы, камера и символьный кадр с z-буфером.
//!
//! Предметы задаются поверхностями `shape(u, v)`. Движок густо расставляет на
//! них точки, проецирует их в перспективе, оставляет в каждой клетке ближайшую
//! и по освещению выбирает символ и яркость цвета.

use std::f32::consts::{PI, TAU};
use std::ops::{Add, Mul, Neg, Sub};

use font8x8::legacy::BASIC_LEGACY;

// ---------- Окно: сетка символов 8x8 пикселей ----------
pub const CELL: usize = 8;
pub const COLS: usize = 128;
pub const ROWS: usize = 96;
pub const WIDTH: usize = COLS * CELL;
pub const HEIGHT: usize = ROWS * CELL;
/// Символы от тёмного к яркому.
const RAMP: &[u8] = b".,-~:;=!*#$@";
/// Две нижние строки — под полоску загрузки.
const SCENE_ROWS: i32 = ROWS as i32 - 3;
/// Направление на свет (сверху-слева-спереди), уже нормированное.
const LIGHT: V3 = v3(-0.4767, 0.6674, -0.5721);

// ---------- Векторы ----------
#[derive(Clone, Copy)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

pub const fn v3(x: f32, y: f32, z: f32) -> V3 {
    V3 { x, y, z }
}

pub const UP: V3 = v3(0.0, 1.0, 0.0);

impl Add for V3 {
    type Output = V3;
    fn add(self, o: V3) -> V3 {
        v3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}

impl Sub for V3 {
    type Output = V3;
    fn sub(self, o: V3) -> V3 {
        v3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}

impl Mul<f32> for V3 {
    type Output = V3;
    fn mul(self, k: f32) -> V3 {
        v3(self.x * k, self.y * k, self.z * k)
    }
}

impl Neg for V3 {
    type Output = V3;
    fn neg(self) -> V3 {
        v3(-self.x, -self.y, -self.z)
    }
}

impl V3 {
    pub fn dot(self, o: V3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    pub fn cross(self, o: V3) -> V3 {
        v3(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }

    pub fn norm(self) -> V3 {
        let len = self.dot(self).sqrt();
        if len > 1e-6 { self * (1.0 / len) } else { UP }
    }

    pub fn rot_x(self, a: f32) -> V3 {
        let (s, c) = a.sin_cos();
        v3(self.x, self.y * c - self.z * s, self.y * s + self.z * c)
    }

    pub fn rot_y(self, a: f32) -> V3 {
        let (s, c) = a.sin_cos();
        v3(self.x * c + self.z * s, self.y, -self.x * s + self.z * c)
    }

    pub fn rot_z(self, a: f32) -> V3 {
        let (s, c) = a.sin_cos();
        v3(self.x * c - self.y * s, self.x * s + self.y * c, self.z)
    }

    /// Поворот вокруг единичной оси `k` (формула Родрига).
    pub fn rot_axis(self, k: V3, a: f32) -> V3 {
        let (s, c) = a.sin_cos();
        self * c + k.cross(self) * s + k * (k.dot(self) * (1.0 - c))
    }
}

// ---------- Числа и цвета ----------
pub type Rgb = [f32; 3];

pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}

pub fn scaled(c: Rgb, k: f32) -> Rgb {
    c.map(|x| x * k)
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn lerp3(a: V3, b: V3, t: f32) -> V3 {
    a + (b - a) * t
}

/// Плавный переход 0 → 1 (с обрезкой по краям).
pub fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Повторяемое «случайное» число 0..1 по номеру.
pub fn rand01(seed: u32) -> f32 {
    let mut v = seed.wrapping_mul(0x9e37_79b9) ^ 0x5bd1_e995;
    v ^= v >> 16;
    v = v.wrapping_mul(0x7feb_352d);
    v ^= v >> 15;
    v = v.wrapping_mul(0x846c_a68b);
    v ^= v >> 16;
    v as f32 / u32::MAX as f32
}

/// Плавное появление в начале сцены и угасание в конце.
pub fn fade(t: f32, duration: f32) -> f32 {
    smooth(t / 0.7) * (1.0 - smooth((t - (duration - 0.6)) / 0.6))
}

// ---------- Готовые формы ----------
/// Точка эллипсоида с полуосями `r`: u — от нижнего полюса к верхнему, v — по кругу.
pub fn ellipsoid(r: V3, u: f32, v: f32) -> V3 {
    let (st, ct) = (u * PI).sin_cos();
    let (sp, cp) = (v * TAU).sin_cos();
    v3(r.x * st * cp, -r.y * ct, r.z * st * sp)
}

/// Точка треугольника: u = 0 — вершина `a`, u = 1 — сторона `b`–`c`.
pub fn tri(a: V3, b: V3, c: V3, u: f32, v: f32) -> V3 {
    a + (b - a) * u + (c - b) * (u * v)
}

/// Два единичных вектора, перпендикулярных `axis` и друг другу.
pub fn basis(axis: V3) -> (V3, V3) {
    let axis = axis.norm();
    let helper = if axis.y.abs() < 0.9 { UP } else { v3(1.0, 0.0, 0.0) };
    let a = axis.cross(helper).norm();
    (a, axis.cross(a))
}

/// Точка трубки радиуса `radius` вдоль кривой `curve(u)`.
pub fn tube(curve: &impl Fn(f32) -> V3, radius: f32, u: f32, v: f32) -> V3 {
    let tangent = curve((u + 0.01).min(1.0)) - curve((u - 0.01).max(0.0));
    let (a, b) = basis(tangent);
    let (s, c) = (v * TAU).sin_cos();
    curve(u) + (a * c + b * s) * radius
}

// ---------- Камера ----------
pub struct Camera {
    /// Поворот вокруг вертикали.
    pub spin: f32,
    /// Наклон: отрицательный — смотрим сверху.
    pub tilt: f32,
    /// Какая высота сцены оказывается в центре окна.
    pub view_y: f32,
    pub dist: f32,
    pub focal: f32,
}

impl Camera {
    fn turn(&self, v: V3) -> V3 {
        v.rot_y(self.spin).rot_x(self.tilt)
    }

    /// Куда смотрит камера, в координатах мира.
    pub fn forward(&self) -> V3 {
        v3(0.0, 0.0, 1.0).rot_x(-self.tilt).rot_y(-self.spin)
    }

    fn to_view(&self, p: V3) -> V3 {
        self.turn(p - UP * self.view_y) + v3(0.0, 0.0, self.dist)
    }
}

// ---------- Символьный кадр с z-буфером ----------
pub struct Grid {
    /// 1/z ближайшей точки в клетке (0 — пусто).
    depth: Vec<f32>,
    cells: Vec<(u8, Rgb)>,
}

impl Grid {
    pub fn new() -> Self {
        Self { depth: vec![0.0; COLS * ROWS], cells: vec![(0, [0.0; 3]); COLS * ROWS] }
    }

    pub fn clear(&mut self) {
        self.depth.fill(0.0);
        self.cells.fill((0, [0.0; 3]));
    }

    /// Проецирует точку (уже в координатах камеры); возвращает клетку и 1/z,
    /// если точка видна и ближе прежней.
    fn project(&self, cam: &Camera, view: V3) -> Option<(usize, f32)> {
        if view.z < 0.5 {
            return None;
        }
        let ooz = 1.0 / view.z;
        let sx = (COLS as f32 / 2.0 + cam.focal * view.x * ooz).floor() as i32;
        let sy = (SCENE_ROWS as f32 / 2.0 - cam.focal * view.y * ooz).floor() as i32;
        if !(0..COLS as i32).contains(&sx) || !(0..SCENE_ROWS).contains(&sy) {
            return None;
        }
        let i = sy as usize * COLS + sx as usize;
        (ooz > self.depth[i]).then_some((i, ooz))
    }

    fn put(&mut self, i: usize, ooz: f32, lum: f32, color: Rgb, alpha: f32) {
        let level = (lum * alpha).clamp(0.0, 0.999);
        self.depth[i] = ooz;
        self.cells[i] = (
            RAMP[(level * RAMP.len() as f32) as usize],
            scaled(color, (0.25 + 0.95 * lum) * alpha),
        );
    }

    /// Точка поверхности с нормалью `n`: яркость считается по свету.
    fn plot(&mut self, cam: &Camera, p: V3, n: V3, color: Rgb, alpha: f32) {
        let view = cam.to_view(p);
        let Some((i, ooz)) = self.project(cam, view) else { return };
        let to_cam = (-view).norm();
        let mut n = cam.turn(n);
        if n.dot(to_cam) < 0.0 {
            n = -n; // у тонких поверхностей две стороны, светим ту, что к нам
        }
        let diffuse = n.dot(LIGHT).max(0.0);
        let spec = n.dot((LIGHT + to_cam).norm()).max(0.0).powi(24);
        let lum = (0.12 + 0.78 * diffuse + 0.35 * spec).min(1.0);
        self.put(i, ooz, lum, color, alpha);
    }

    /// Светящаяся точка без освещения: символ зависит от яркости `lum`.
    pub fn glow(&mut self, cam: &Camera, p: V3, lum: f32, color: Rgb, alpha: f32) {
        if alpha <= 0.02 {
            return;
        }
        if let Some((i, ooz)) = self.project(cam, cam.to_view(p)) {
            self.put(i, ooz, lum, color, alpha);
        }
    }

    /// Точка, нарисованная заданным символом (буквы «Z», искорки).
    pub fn mark(&mut self, cam: &Camera, p: V3, ch: u8, color: Rgb, alpha: f32) {
        if alpha <= 0.02 {
            return;
        }
        if let Some((i, ooz)) = self.project(cam, cam.to_view(p)) {
            self.depth[i] = ooz;
            self.cells[i] = (ch, scaled(color, alpha));
        }
    }

    /// Мерцающие звёзды далеко позади сцены (неподвижны относительно камеры).
    pub fn stars(&mut self, cam: &Camera, t: f32, count: u32, alpha: f32) {
        if alpha <= 0.02 {
            return;
        }
        for k in 0..count {
            let r = |j: u32| rand01(5000 + k * 5 + j);
            let z = 11.0 + 4.0 * r(2);
            let view = v3((r(0) - 0.5) * 0.68 * z, (r(1) - 0.5) * 0.5 * z, z);
            let twinkle = 0.5 + 0.5 * (t * (1.0 + 2.5 * r(3)) + r(4) * TAU).sin();
            let ch = [b'.', b'.', b'+', b'*'][(r(3) * 4.0) as usize % 4];
            if let Some((i, ooz)) = self.project(cam, view) {
                self.depth[i] = ooz;
                self.cells[i] = (ch, scaled([0.8, 0.85, 1.0], (0.3 + 0.7 * twinkle) * alpha));
            }
        }
    }

    /// Густо расставляет точки на поверхности `shape(u, v)`, u и v от 0 до 1.
    /// Нормаль считается по соседним точкам, поэтому годится любая форма.
    pub fn surface(
        &mut self,
        cam: &Camera,
        (nu, nv): (usize, usize),
        alpha: f32,
        shape: impl Fn(f32, f32) -> V3,
        paint: impl Fn(f32, f32) -> Rgb,
    ) {
        const E: f32 = 1e-3;
        if alpha <= 0.01 {
            return;
        }
        for i in 0..=nu {
            let u = i as f32 / nu as f32;
            for j in 0..=nv {
                let v = j as f32 / nv as f32;
                let du = shape((u + E).min(1.0), v) - shape((u - E).max(0.0), v);
                let dv = shape(u, (v + E).min(1.0)) - shape(u, (v - E).max(0.0));
                // Сначала нормируем отрезки: у мелких деталей они крошечные,
                // и их векторное произведение иначе теряется в погрешности.
                let n = du.norm().cross(dv.norm()).norm();
                self.plot(cam, shape(u, v), n, paint(u, v), alpha);
            }
        }
    }

    fn text(&mut self, col: usize, row: usize, s: &str, color: Rgb) {
        for (k, ch) in s.bytes().enumerate() {
            if col + k < COLS {
                self.cells[row * COLS + col + k] = (ch, color);
            }
        }
    }

    pub fn progress(&mut self, t: f32, total: f32) {
        const START: usize = 4;
        const LEN: usize = COLS - 42;
        let row = ROWS - 2;
        let filled = ((t / total).clamp(0.0, 1.0) * LEN as f32).round() as usize;
        for k in 0..LEN {
            self.cells[row * COLS + START + k] = if k < filled {
                (b'=', mix([0.35, 0.85, 0.35], [1.0, 0.35, 0.7], k as f32 / LEN as f32))
            } else {
                (b'-', [0.25; 3])
            };
        }
        self.text(COLS - 33, row, "SPACE-AGAIN  F-FULL  ESC-EXIT", [0.45; 3]);
    }

    pub fn to_pixels(&self, buf: &mut [u32]) {
        buf.fill(0);
        for (i, &(ch, color)) in self.cells.iter().enumerate() {
            if ch == 0 {
                continue;
            }
            let [r, g, b] = color.map(|x| (x.clamp(0.0, 1.0) * 255.0) as u32);
            let rgb = r << 16 | g << 8 | b;
            let (col, row) = (i % COLS, i / COLS);
            for (gy, bits) in BASIC_LEGACY[ch as usize & 0x7f].iter().enumerate() {
                let line = &mut buf[(row * CELL + gy) * WIDTH + col * CELL..][..CELL];
                for (gx, px) in line.iter_mut().enumerate() {
                    if bits >> gx & 1 == 1 {
                        *px = rgb;
                    }
                }
            }
        }
    }
}
