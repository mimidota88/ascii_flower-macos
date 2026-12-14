//! Цветок вырастает, распускается, медленно вращается, а потом лепестки разлетаются.

use std::f32::consts::{PI, TAU};

use crate::render::*;

pub const DURATION: f32 = 9.0;

const GROUND_Y: f32 = -1.6;
const STEM_LEN: f32 = 2.2;

// Сюжет, секунды.
const GROW_TIME: f32 = 1.6;
const BLOOM_START: f32 = 1.6;
const BLOOM_TIME: f32 = 3.0;
const SCATTER_START: f32 = 6.2;
const SCATTER_TIME: f32 = 2.3;

/// Лепесток (и лист) как изогнутая поверхность.
#[derive(Clone, Copy)]
pub struct Petal {
    pub base: V3,
    /// Направление лепестка вокруг стебля.
    pub azimuth: f32,
    /// Угол от вертикали у основания: 0 — вверх, PI/2 — в сторону.
    pub tilt: f32,
    /// Насколько лепесток загибается наружу к кончику (на единицу длины).
    pub curl: f32,
    pub length: f32,
    pub width: f32,
    /// Прогиб поперёк: края приподняты, как у ложечки.
    pub cup: f32,
}

impl Petal {
    fn outward(&self) -> V3 {
        v3(self.azimuth.cos(), 0.0, self.azimuth.sin())
    }

    /// u — от основания к кончику (0..1), v — поперёк (-1..1).
    pub fn point(&self, u: f32, v: f32) -> V3 {
        let out = self.outward();
        let side = v3(-self.azimuth.sin(), 0.0, self.azimuth.cos());
        let s = u * self.length;
        let a = self.tilt + self.curl * s;
        // Средняя линия лепестка: направление плавно меняется по длине,
        // поэтому её можно проинтегрировать точно.
        let (along_out, along_up) = if self.curl.abs() < 1e-3 {
            (s * self.tilt.sin(), s * self.tilt.cos())
        } else {
            (
                (self.tilt.cos() - a.cos()) / self.curl,
                (a.sin() - self.tilt.sin()) / self.curl,
            )
        };
        let inward = out * -a.cos() + UP * a.sin();
        let profile = (PI * u.max(0.0).powf(0.7)).sin().max(0.0).powf(0.6);
        let half_w = 0.5 * self.width * profile;
        self.base
            + out * along_out
            + UP * along_up
            + side * (v * half_w)
            + inward * (self.cup * v * v * half_w)
    }
}

/// Раскраска лепестка или листа: от основания к кончику, с тёмной жилкой посередине.
pub fn petal_paint(base: Rgb, tip: Rgb) -> impl Fn(f32, f32) -> Rgb {
    move |u, v| {
        let v = 2.0 * v - 1.0;
        let vein = 1.0 - 0.3 * (-(v * v) * 40.0).exp() * (1.0 - u);
        scaled(mix(base, tip, u.powf(0.8)), vein)
    }
}

/// Полёт оторвавшегося лепестка: кувыркается вокруг своей оси,
/// уменьшается и уносится по спирали вверх и в сторону.
struct Flight {
    pivot: V3,
    axis: V3,
    spin: f32,
    shrink: f32,
    shift: V3,
}

impl Flight {
    fn new(petal: &Petal, seed: u32, s: f32, cam: &Camera) -> Self {
        let r = |k: u32| rand01(seed * 8 + k);
        let out = petal.outward();
        let side = UP.cross(out);
        let shift = out * ((1.1 + 0.8 * r(5)) * s)
            + side * ((1.3 + 0.8 * r(6)) * s)
            + UP * ((1.5 + 0.8 * r(7)) * s - 1.0 * s * s);
        // Лепестки не должны лететь на зрителя (иначе раздуваются на весь экран):
        // убираем движение вдоль взгляда камеры и слегка уводим их вглубь.
        let forward = cam.forward();
        Self {
            pivot: petal.point(0.5, 0.0),
            axis: v3(r(1) - 0.5, r(2) - 0.5, r(3) - 0.5).norm(),
            spin: s * (3.0 + 4.0 * r(4)),
            shrink: 1.0 - 0.45 * s,
            shift: shift - forward * (shift.dot(forward) - 0.8 * s),
        }
    }

    fn apply(&self, p: V3) -> V3 {
        self.pivot + (p - self.pivot).rot_axis(self.axis, self.spin) * self.shrink + self.shift
    }
}

fn stem_point(s: f32) -> V3 {
    v3(0.15 * (PI * s).sin(), GROUND_Y + s * STEM_LEN, 0.08 * (0.7 * PI * s).sin())
}

pub fn draw(grid: &mut Grid, t: f32) {
    let cam = Camera { spin: 0.5 * t, tilt: -0.75, view_y: -0.05, dist: 7.5, focal: 200.0 };
    let fade_all = 1.0 - smooth((t - (DURATION - 0.5)) / 0.5);
    let grow = smooth(t / GROW_TIME);
    let bloom = smooth((t - BLOOM_START) / BLOOM_TIME);
    let scatter = ((t - SCATTER_START) / SCATTER_TIME).clamp(0.0, 1.0);
    // Всё, кроме лепестков, гаснет, пока лепестки разлетаются.
    let rest = fade_all * (1.0 - smooth((t - SCATTER_START - 0.6) / 1.6));

    // Земля: круг травы под цветком.
    grid.surface(
        &cam,
        (26, 72),
        rest,
        |u, v| {
            let (s, c) = (v * TAU).sin_cos();
            v3(0.9 * u * c, GROUND_Y, 0.9 * u * s)
        },
        |u, v| {
            let tuft = 0.5 + 0.5 * (v * TAU * 9.0 + u * 23.0).sin();
            scaled(mix([0.10, 0.30, 0.10], [0.25, 0.18, 0.08], u), 0.35 + 0.2 * tuft)
        },
    );

    // Стебель растёт из земли.
    grid.surface(
        &cam,
        (100, 12),
        rest,
        |u, v| {
            let (s, c) = (v * TAU).sin_cos();
            stem_point(u * grow) + v3(c, 0.0, s) * 0.05
        },
        |_, _| [0.25, 0.65, 0.25],
    );

    // Листья появляются, когда стебель дорастает до них.
    for (at, azimuth) in [(0.3, 0.5), (0.5, PI + 1.0)] {
        let lg = smooth((grow - at) / 0.35);
        let leaf = Petal {
            base: stem_point(at),
            azimuth,
            tilt: 1.15,
            curl: 0.7,
            length: 0.85 * lg,
            width: 0.4 * lg,
            cup: 0.4,
        };
        if lg > 0.02 {
            grid.surface(
                &cam,
                (36, 16),
                rest,
                |u, v| leaf.point(u, 2.0 * v - 1.0),
                petal_paint([0.10, 0.40, 0.12], [0.45, 0.85, 0.30]),
            );
        }
    }

    // Головка цветка сидит на верхушке стебля и растёт вместе с ним.
    let head = stem_point(grow) + UP * 0.02;
    let sc = 0.35 + 0.65 * grow;
    let ring = |k: usize, n: usize, offset: f32| k as f32 * TAU / n as f32 + offset;

    // Чашелистики: сначала обнимают бутон, потом отгибаются вниз.
    for k in 0..5 {
        let sepal = Petal {
            base: head - UP * (0.05 * sc),
            azimuth: ring(k, 5, 0.6),
            tilt: lerp(0.6, 2.0, bloom),
            curl: 0.4 / sc,
            length: 0.35 * sc,
            width: 0.22 * sc,
            cup: 0.3,
        };
        grid.surface(
            &cam,
            (18, 10),
            rest,
            |u, v| sepal.point(u, 2.0 * v - 1.0),
            petal_paint([0.15, 0.45, 0.15], [0.30, 0.70, 0.25]),
        );
    }

    // Серединка: выпуклый диск с узором из семечек.
    let rc = lerp(0.12, 0.3, bloom) * sc;
    grid.surface(
        &cam,
        (18, 64),
        rest,
        |u, v| {
            let (s, c) = (v * TAU).sin_cos();
            head + UP * (0.05 * sc) + v3(c * u * rc, 0.55 * rc * (1.0 - u * u), s * u * rc)
        },
        |u, v| {
            let seeds = 0.75 + 0.25 * (v * TAU * 21.0 + u * 40.0).sin();
            scaled(mix([0.45, 0.20, 0.02], [1.0, 0.78, 0.15], u), seeds)
        },
    );

    // Внешние (8) и внутренние (5) лепестки: раскрываются, потом разлетаются.
    for k in 0..13 {
        let inner = k >= 8;
        let petal = if inner {
            Petal {
                base: head + v3(0.0, 0.03 * sc, 0.0),
                azimuth: ring(k - 8, 5, 0.3 + PI / 5.0),
                tilt: lerp(0.08, 0.95, bloom),
                curl: lerp(-0.5, 0.3, bloom) / sc,
                length: lerp(0.6, 0.8, bloom) * sc,
                width: lerp(0.4, 0.55, bloom) * sc,
                cup: lerp(1.1, 0.6, bloom),
            }
        } else {
            Petal {
                base: head,
                azimuth: ring(k, 8, 0.0),
                tilt: lerp(0.15, 1.15, bloom),
                curl: lerp(-0.35, 0.35, bloom) / sc,
                length: lerp(0.8, 1.25, bloom) * sc,
                width: lerp(0.55, 0.8, bloom) * sc,
                cup: lerp(1.0, 0.35, bloom),
            }
        };
        let petal = Petal { base: petal.base + petal.outward() * (0.08 * sc), ..petal };

        let seed = k as u32;
        let s = ((scatter - 0.35 * rand01(seed)) / 0.65).clamp(0.0, 1.0);
        let flight = Flight::new(&petal, seed, s, &cam);
        let paint = if inner {
            petal_paint([1.0, 0.78, 0.88], [1.0, 0.45, 0.68])
        } else {
            petal_paint([0.55, 0.04, 0.30], [1.0, 0.45, 0.72])
        };
        let density = if inner { (40, 24) } else { (56, 32) };
        grid.surface(
            &cam,
            density,
            fade_all * (1.0 - s * s),
            |u, v| flight.apply(petal.point(u, 2.0 * v - 1.0)),
            paint,
        );
    }

    // Пыльца вылетает из серединки, когда лепестки отрываются.
    for k in 0..90u32 {
        let r = |j: u32| rand01(1000 + k * 4 + j);
        let s = ((t - SCATTER_START - 0.8 * r(0)) / 1.6).clamp(0.0, 1.0);
        if s <= 0.0 || s >= 1.0 {
            continue;
        }
        let a = r(1) * TAU;
        let dir = v3(a.cos() * r(2), 0.6 + 0.8 * r(3), a.sin() * r(2));
        let p = head + dir * (2.2 * s) - UP * (1.2 * s * s);
        grid.glow(&cam, p, 0.6 + 0.4 * r(2), [1.0, 0.85, 0.3], fade_all * (1.0 - s));
    }
}
