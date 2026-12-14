//! Кокон висит на ветке, вздрагивает и раскрывается; бабочка выбирается,
//! расправляет крылья и улетает, а в конце загорается рой светлячков.

use std::f32::consts::{PI, TAU};

use super::flower::{Petal, petal_paint};
use crate::render::*;

pub const DURATION: f32 = 10.0;

/// Кокон раскрывается и бабочка взлетает, секунды.
const OPEN: f32 = 3.6;
const TAKEOFF: f32 = 6.4;

fn branch(s: f32) -> V3 {
    v3(-3.2 + 4.8 * s, 1.55 + 0.15 * (s * PI).sin() - 0.2 * s, 0.35 - 0.5 * s)
}

pub fn draw(grid: &mut Grid, t: f32) {
    // Камера смотрит на кокон: ветка вверху кадра, бабочка в центре.
    let cam = Camera { spin: -0.3 + 0.03 * t, tilt: -0.15, view_y: 0.95, dist: 6.0, focal: 260.0 };
    let alpha = fade(t, DURATION);
    grid.stars(&cam, t, 120, alpha);

    // Ветка с листьями.
    grid.surface(
        &cam,
        (160, 12),
        alpha,
        |u, v| tube(&branch, 0.06 * (1.25 - 0.5 * u), u, v),
        |u, v| scaled([0.45, 0.28, 0.15], 0.8 + 0.2 * (u * 90.0 + 2.0 * (v * TAU).sin()).sin()),
    );
    for (s, azimuth) in [(0.2, 2.2), (0.9, 1.9)] {
        let leaf = Petal { base: branch(s), azimuth, tilt: 1.3, curl: 0.6, length: 0.45, width: 0.22, cup: 0.3 };
        grid.surface(
            &cam,
            (30, 14),
            alpha,
            |u, v| leaf.point(u, 2.0 * v - 1.0),
            petal_paint([0.12, 0.42, 0.14], [0.4, 0.8, 0.3]),
        );
    }

    // Кокон качается на нитке, а перед раскрытием дрожит — бабочка рвётся наружу.
    let anchor = branch(0.62) - UP * 0.05;
    let struggle = smooth((t - 2.0) / 1.0) * (1.0 - smooth((t - OPEN) / 0.3));
    let swing = 0.12 * (1.8 * t).sin() + 0.07 * (23.0 * t).sin() * struggle;
    let hang = (-UP).rot_z(swing).rot_x(0.6 * swing); // направление вниз от точки подвеса
    let top = anchor + hang * 0.12;
    for k in 0..4 {
        grid.mark(&cam, anchor + hang * (k as f32 * 0.03), b'|', [0.8, 0.8, 0.7], alpha);
    }
    draw_cocoon(grid, &cam, t, top, hang, alpha);

    draw_flight(grid, &cam, t, top, hang, alpha);
    fireflies(grid, &cam, t, alpha);
}

/// Кокон-капелька с шёлковыми прожилками и золотыми точками. Раскрывшись,
/// две половинки расходятся на петле у верхушки и тают.
fn draw_cocoon(grid: &mut Grid, cam: &Camera, t: f32, top: V3, hang: V3, alpha: f32) {
    let (a, b) = basis(hang);
    let center = top + hang * 0.47;
    let point = |u: f32, v: f32| {
        let q = ellipsoid(v3(0.22, 0.47, 0.22), u, v);
        let taper = 0.55 + 0.45 * u.sqrt(); // книзу заострён
        center + a * (q.x * taper) - hang * q.y + b * (q.z * taper)
    };
    let paint = |u: f32, v: f32| -> Rgb {
        if (0.72..0.78).contains(&u) && (v * TAU * 8.0).sin() > 0.6 {
            return [1.6, 1.2, 0.3];
        }
        let silk = (u * 30.0 + v * 6.0).sin();
        mix([0.45, 0.68, 0.35], [0.75, 0.9, 0.6], 0.5 + 0.5 * silk)
    };
    let open = smooth((t - OPEN) / 0.6);
    let shell_alpha = alpha * (1.0 - smooth((t - OPEN - 1.0) / 1.5));
    for half in 0..2 {
        let sign = if half == 0 { -1.0 } else { 1.0 };
        grid.surface(
            cam,
            (40, 30),
            shell_alpha,
            |u, v| {
                let p = point(u, (half as f32 + v) * 0.5);
                top + (p - top).rot_axis(a, sign * 1.1 * open)
            },
            |u, v| paint(u, (half as f32 + v) * 0.5),
        );
    }
}

/// Бабочка: появляется из кокона, сохнет, взмахивая крыльями, и улетает по петле.
fn draw_flight(grid: &mut Grid, cam: &Camera, t: f32, top: V3, hang: V3, alpha: f32) {
    let emerge = smooth((t - OPEN - 0.2) / 0.9);
    if emerge <= 0.0 {
        return;
    }
    let hang_pos = top + hang * (0.35 + 0.55 * emerge);
    let wings = 0.25 + 0.75 * smooth((t - 4.4) / 1.4); // крылья расправляются
    let dry = smooth((t - 5.3) / 0.4) * (1.0 - smooth((t - TAKEOFF) / 0.3));
    let rest_flap = 1.45 - 0.55 * dry * (0.5 + 0.5 * ((t - 5.3) * 4.5).sin());

    let tau = (t - TAKEOFF).max(0.0);
    let fly = smooth((t - TAKEOFF) / 0.6);
    // Улетает вправо, порхая вверх-вниз и чуть к зрителю: так крылья видны сбоку,
    // а не ребром.
    let path = |tau: f32| {
        hang_pos
            + v3(
                0.38 * tau + 0.15 * (1.7 * tau).sin(),
                0.12 * tau + 0.22 * (2.6 * tau).sin(),
                -0.45 * (1.1 * tau).sin(),
            )
    };
    let vel = path(tau + 0.02) - path(tau);
    let flight_yaw = (-vel.z).atan2(vel.x);
    let flight_pitch = 0.5 * vel.y.atan2((vel.x * vel.x + vel.z * vel.z).sqrt());
    // В полёте крылья не опускаются ниже ~30°, чтобы их было видно и сбоку.
    let flight_flap = 0.55 + 0.8 * (0.5 + 0.5 * (tau * 14.0).sin());

    draw_butterfly(
        grid,
        cam,
        lerp3(hang_pos, path(tau), fly),
        lerp(PI, flight_yaw, fly),
        lerp(PI / 2.0, flight_pitch, fly),
        lerp(rest_flap, flight_flap, fly),
        wings,
        alpha * emerge,
    );
}

/// Точка крыла. В системе бабочки x — к голове, y — вверх, z — вбок.
/// `flap` — угол взмаха: 0 — крылья раскрыты, PI/2 — сложены над спиной.
fn wing_point(fore: bool, side: f32, scale: f32, flap: f32, u: f32, v: f32) -> V3 {
    let (center, half, len) = if fore { (0.5, 0.55, 0.95) } else { (-0.55, 0.55, 0.7) };
    let a = center + (2.0 * v - 1.0) * half; // угол от направления «вбок», плюс — к голове
    let r = u * len * scale * (0.55 + 0.45 * (PI * v).sin().max(0.0).powf(0.35));
    let x = r * a.sin() + if fore { 0.05 } else { -0.05 } * scale;
    let w = r * a.cos();
    v3(x, w * flap.sin(), side * w * flap.cos())
}

fn wing_paint(fore: bool, u: f32, v: f32) -> Rgb {
    if u > 0.88 {
        if (0.9..0.97).contains(&u) && (v * PI * 9.0).sin() > 0.55 {
            return [1.3, 1.3, 1.3]; // белые точки по кромке
        }
        return [0.3, 0.12, 0.4];
    }
    if fore {
        return mix([0.05, 0.35, 0.9], [0.35, 0.9, 1.0], u);
    }
    // Глазок на заднем крыле.
    let d = ((u - 0.62) * 2.0).hypot(v - 0.5);
    if d < 0.1 {
        [0.15, 0.05, 0.15]
    } else if d < 0.17 {
        [1.0, 0.7, 0.2]
    } else {
        mix([0.55, 0.2, 0.85], [1.0, 0.45, 0.75], u)
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_butterfly(grid: &mut Grid, cam: &Camera, pos: V3, yaw: f32, pitch: f32, flap: f32, wings: f32, alpha: f32) {
    const SIZE: f32 = 0.9;
    let tf = |q: V3| pos + (q * SIZE).rot_z(pitch).rot_y(yaw);

    grid.surface(cam, (30, 16), alpha, |u, v| tf(ellipsoid(v3(0.3, 0.06, 0.06), u, v)), |_, _| [0.45, 0.32, 0.25]);
    grid.surface(
        cam,
        (12, 16),
        alpha,
        |u, v| tf(v3(0.33, 0.0, 0.0) + ellipsoid(v3(0.07, 0.07, 0.07), u, v)),
        |_, _| [0.45, 0.32, 0.25],
    );
    for side in [1.0f32, -1.0] {
        for k in 1..=6 {
            let s = k as f32;
            grid.mark(cam, tf(v3(0.36 + 0.05 * s, 0.03 * s, side * 0.025 * s)), b'.', [0.8, 0.7, 0.5], alpha);
        }
        for fore in [true, false] {
            grid.surface(
                cam,
                (30, 30),
                alpha,
                |u, v| tf(wing_point(fore, side, wings, flap, u, v)),
                |u, v| scaled(wing_paint(fore, u, v), 1.35),
            );
        }
    }
}

/// Светлячки появляются по одному, плавают и мигают каждый в своём ритме.
fn fireflies(grid: &mut Grid, cam: &Camera, t: f32, alpha: f32) {
    for k in 0..90u32 {
        let r = |j: u32| rand01(700 + k * 9 + j);
        let appear = smooth((t - 6.6 - 1.5 * r(8)) / 0.5);
        if appear <= 0.0 {
            continue;
        }
        let p = v3(0.0, 0.7, 0.0)
            + v3(
                1.9 * (t * (0.3 + 0.4 * r(0)) + r(1) * TAU).sin(),
                0.8 * (t * (0.25 + 0.4 * r(2)) + r(3) * TAU).sin(),
                1.1 * (t * (0.2 + 0.3 * r(4)) + r(5) * TAU).sin(),
            );
        let blink = (0.5 + 0.5 * (t * (2.0 + 3.0 * r(6)) + r(7) * TAU).sin()).powi(2);
        let ch = if blink > 0.6 { b'*' } else if blink > 0.25 { b'+' } else { b'.' };
        grid.mark(cam, p, ch, mix([0.6, 0.9, 0.2], [1.0, 1.0, 0.6], blink), alpha * appear * (0.25 + 0.75 * blink));
    }
}
