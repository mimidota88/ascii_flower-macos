//! Огненный и ледяной кристаллы кружат друг вокруг друга, сближаются
//! и со вспышкой сливаются в бьющееся сердечко.

use std::f32::consts::{PI, TAU};

use crate::render::*;

pub const DURATION: f32 = 9.8;

/// Когда кристаллы встречаются, секунды.
const MERGE: f32 = 5.2;

/// Цвета кристалла: у пояса и на кончиках.
struct Palette {
    ring: Rgb,
    tip: Rgb,
}

// Цвета ярче единицы: кристаллы светятся сами, даже на теневой стороне.
const FIRE: Palette = Palette { ring: [1.5, 0.45, 0.08], tip: [1.5, 1.25, 0.45] };
const ICE: Palette = Palette { ring: [0.35, 0.8, 1.5], tip: [1.25, 1.45, 1.5] };

pub fn draw(grid: &mut Grid, t: f32) {
    let cam = Camera { spin: 0.0, tilt: -0.38, view_y: 0.05, dist: 7.0, focal: 190.0 };
    let alpha = fade(t, DURATION);
    grid.stars(&cam, t, 160, alpha);

    let shrink = 1.0 - smooth((t - MERGE) / 0.6);
    for (side, palette) in [(0.0, &FIRE), (1.0, &ICE)] {
        let wobble = 0.25 * (t * 1.3 + side * 2.0).sin();
        crystal(grid, &cam, crystal_pos(t, side), 2.2 * t + side, wobble, 1.15 * shrink, palette, alpha);
    }
    trails(grid, &cam, t, alpha);
    burst(grid, &cam, t, alpha);
    heart(grid, &cam, t, alpha);
}

/// Где кристалл в момент `t`: `side` 0 — огонь, 1 — лёд.
/// Кружат всё быстрее, а радиус орбиты сжимается до нуля.
fn crystal_pos(t: f32, side: f32) -> V3 {
    let t = t.min(MERGE + 0.6);
    let radius = 1.9 * (1.0 - smooth((t - 0.3) / (MERGE + 0.2)));
    let angle = 1.1 * t + 0.16 * t * t + side * PI;
    v3(radius * angle.cos(), 0.2 * (t * 1.7 + side * 2.0).sin(), radius * angle.sin())
}

/// Шестигранный кристалл с острыми концами: 12 плоских граней,
/// поэтому при вращении грани по очереди вспыхивают на свету.
#[allow(clippy::too_many_arguments)]
fn crystal(grid: &mut Grid, cam: &Camera, center: V3, spin: f32, wobble: f32, scale: f32, palette: &Palette, alpha: f32) {
    if scale < 0.02 {
        return;
    }
    let tf = |p: V3| center + p.rot_y(spin).rot_x(wobble) * scale;
    let ring = |k: usize| {
        let a = k as f32 * TAU / 6.0;
        v3(0.32 * a.cos(), 0.0, 0.32 * a.sin())
    };
    for k in 0..6 {
        let (p, q) = (ring(k), ring(k + 1));
        for apex in [v3(0.0, 0.75, 0.0), v3(0.0, -0.55, 0.0)] {
            grid.surface(
                cam,
                (26, 14),
                alpha,
                |u, v| tf(tri(apex, p, q, u, v)),
                |u, _| mix(palette.tip, palette.ring, u),
            );
        }
    }
}

/// За огненным кристаллом вьются искры, за ледяным сыплются снежинки.
fn trails(grid: &mut Grid, cam: &Camera, t: f32, alpha: f32) {
    for k in 0..48u32 {
        let r = |j: u32| rand01(300 + k * 4 + j);
        let age = (t * 0.9 + r(0)).fract() * 1.1;
        let born = t - age;
        if born > MERGE {
            continue;
        }
        let fire = k % 2 == 0;
        let jitter = v3(r(1) - 0.5, r(2) - 0.5, r(3) - 0.5) * (0.35 * age);
        let life = 1.0 - age / 1.1;
        if fire {
            let p = crystal_pos(born, 0.0) + jitter + UP * (0.6 * age);
            let ch = if life > 0.66 { b'*' } else if life > 0.33 { b'+' } else { b'.' };
            grid.mark(cam, p, ch, mix([1.0, 0.3, 0.05], [1.0, 0.9, 0.4], life), alpha * life);
        } else {
            let p = crystal_pos(born, 1.0) + jitter - UP * (0.35 * age);
            grid.mark(cam, p, b'*', [0.7, 0.9, 1.0], alpha * life);
        }
    }
}

/// Вспышка в момент слияния: искры огня и льда разлетаются во все стороны.
fn burst(grid: &mut Grid, cam: &Camera, t: f32, alpha: f32) {
    let s = (t - MERGE - 0.2) / 1.3;
    if !(0.0..1.0).contains(&s) {
        return;
    }
    for k in 0..140u32 {
        let r = |j: u32| rand01(900 + k * 4 + j);
        let dir = v3(r(0) - 0.5, r(1) - 0.5, r(2) - 0.5).norm();
        let p = dir * (s.sqrt() * (1.2 + 1.3 * r(3)));
        let base = if k % 2 == 0 { FIRE.tip } else { ICE.tip };
        grid.glow(cam, p, 1.0 - 0.6 * s, mix(base, [1.0, 0.6, 0.8], s), alpha * (1.0 - s));
    }
}

/// Контур сердечка (классическая формула), высота около 1.7.
fn heart_outline(th: f32) -> (f32, f32) {
    let s = th.sin();
    let x = 16.0 * s * s * s;
    let y = 13.0 * th.cos() - 5.0 * (2.0 * th).cos() - 2.0 * (3.0 * th).cos() - (4.0 * th).cos();
    (x / 17.0, y / 17.0)
}

/// Объёмное сердечко: «надутый» контур, слева тёплое, справа холодное.
fn heart(grid: &mut Grid, cam: &Camera, t: f32, alpha: f32) {
    let grow = smooth((t - MERGE - 0.3) / 0.9);
    if grow <= 0.0 {
        return;
    }
    let pop = 1.0 + 0.3 * (grow * PI).sin(); // слегка «выпрыгивает»
    let beat = (t * 6.5).sin().max(0.0).powi(6) * smooth((t - MERGE - 1.3) / 0.5);
    let size = 1.15 * grow * pop * (1.0 + 0.08 * beat);
    // Сердечко покачивается, но почти всё время смотрит на зрителя.
    let spin = 0.6 * (1.1 * (t - MERGE)).sin();
    let center = v3(0.0, 0.05, 0.0);

    for side in [1.0f32, -1.0] {
        grid.surface(
            cam,
            (36, 150),
            alpha,
            |u, v| {
                let (x, y) = heart_outline(v * TAU);
                let cy = -0.1;
                let depth = 0.42 * (1.0 - u * u).max(0.0).sqrt();
                center + v3(x * u, cy + (y - cy) * u, side * depth).rot_y(spin) * size
            },
            |u, v| {
                let warm_cool = 0.5 + 0.5 * (v * TAU).sin() * u;
                let rim = mix([1.0, 0.35, 0.3], [0.75, 0.35, 1.0], warm_cool);
                mix([1.0, 0.75, 0.85], rim, u.powf(0.7))
            },
        );
    }

    // Вокруг сердечка мерцают искорки.
    for k in 0..36u32 {
        let r = |j: u32| rand01(1500 + k * 5 + j);
        let a = r(0) * TAU + t * (0.5 + r(1));
        let radius = 1.3 + 0.4 * r(2);
        let p = center + v3(a.cos() * radius, (r(3) - 0.5) * 1.6, a.sin() * radius);
        let twinkle = 0.5 + 0.5 * (t * 3.0 + r(4) * TAU).sin();
        let ch = if twinkle > 0.5 { b'*' } else { b'+' };
        grid.mark(cam, p, ch, mix([1.0, 0.5, 0.75], [1.0, 1.0, 1.0], twinkle), alpha * grow * twinkle);
    }
}
