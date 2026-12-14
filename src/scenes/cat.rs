//! Котик спит клубочком на крошечной вращающейся планетке с домиком и деревцем,
//! потом просыпается и сладко потягивается.

use std::f32::consts::{PI, TAU};

use crate::render::*;

pub const DURATION: f32 = 10.0;

/// Радиус планетки.
const R: f32 = 1.0;
/// Во сколько раз котик крупнее своих «базовых» размеров ниже.
const CAT_SIZE: f32 = 1.35;
/// Когда котик просыпается и когда потягивается, секунды.
const WAKE: f32 = 5.2;
const STRETCH: f32 = 6.3;

const FUR: Rgb = [1.0, 0.58, 0.2];
const STRIPE: Rgb = [0.72, 0.33, 0.1];
const CREAM: Rgb = [1.0, 0.88, 0.7];
const WARM_LIGHT: Rgb = [2.2, 1.7, 0.6];

pub fn draw(grid: &mut Grid, t: f32) {
    // Камера близко к котику: планетка — круглая «земля» внизу кадра.
    let cam = Camera { spin: 0.0, tilt: -0.25, view_y: 1.25, dist: 7.0, focal: 290.0 };
    let alpha = fade(t, DURATION);
    let turn = 0.4 * t; // планетка медленно вращается

    grid.stars(&cam, t, 160, alpha);
    draw_planet(grid, &cam, turn, alpha);
    draw_house(grid, &cam, t, turn, alpha);
    draw_tree(grid, &cam, turn, alpha);
    draw_cat(grid, &cam, t, alpha);
}

fn draw_planet(grid: &mut Grid, cam: &Camera, turn: f32, alpha: f32) {
    grid.surface(
        cam,
        (100, 260),
        alpha,
        |u, v| ellipsoid(v3(R, R, R), u, v).rot_y(turn),
        |u, v| {
            // Редкие цветочки в траве.
            if (u * 90.0).sin() * (v * 190.0).sin() > 0.96 {
                return if (u * 13.0 + v * 7.0).sin() > 0.0 { [1.0, 0.85, 0.3] } else { [1.0, 0.55, 0.75] };
            }
            let patches = (v * TAU * 5.0 + 3.0 * (u * 9.0).sin()).sin() * (u * PI * 7.0).sin();
            mix([0.12, 0.4, 0.16], [0.28, 0.6, 0.25], 0.5 + 0.5 * patches)
        },
    );
}

/// Переводит точку предмета, стоящего на планетке в направлении `dir`,
/// в мировые координаты. У предмета x и z — вдоль земли, y — вверх.
fn on_planet(dir: V3, turn: f32, p: V3) -> V3 {
    let (a, b) = basis(dir);
    (dir * (R + p.y) + a * p.x + b * p.z).rot_y(turn)
}

fn draw_house(grid: &mut Grid, cam: &Camera, t: f32, turn: f32, alpha: f32) {
    let dir = v3(0.8, 0.6, 0.0).norm();
    let at = |p: V3| on_planet(dir, turn, p);
    let (w, d, h, ridge) = (0.18, 0.15, 0.26, 0.42);
    let wall: Rgb = [0.95, 0.85, 0.7];
    let up = v3(0.0, h + 0.03, 0.0);

    // Стены: перед — с окошком и дверью, бок — с окошком.
    let walls = [
        (v3(-w, -0.03, -d), v3(2.0 * w, 0.0, 0.0)),
        (v3(-w, -0.03, d), v3(2.0 * w, 0.0, 0.0)),
        (v3(-w, -0.03, -d), v3(0.0, 0.0, 2.0 * d)),
        (v3(w, -0.03, -d), v3(0.0, 0.0, 2.0 * d)),
    ];
    for (k, (origin, along)) in walls.into_iter().enumerate() {
        grid.surface(
            cam,
            (24, 20),
            alpha,
            |u, v| at(origin + along * u + up * v),
            |u, v| {
                let window = (0.55..0.85).contains(&u) && (0.4..0.75).contains(&v);
                match k {
                    0 if window => WARM_LIGHT,
                    0 if (0.15..0.38).contains(&u) && v < 0.62 => [0.45, 0.25, 0.12],
                    2 if (0.3..0.7).contains(&u) && (0.4..0.75).contains(&v) => WARM_LIGHT,
                    _ => wall,
                }
            },
        );
    }

    // Треугольные фронтоны под крышей.
    for x in [-w, w] {
        grid.surface(
            cam,
            (12, 16),
            alpha,
            |u, v| at(tri(v3(x, ridge, 0.0), v3(x, h, -d), v3(x, h, d), u, v)),
            |_, _| wall,
        );
    }

    // Два ската красной черепичной крыши.
    for z in [-1.0f32, 1.0] {
        let eave = v3(-w - 0.04, h - 0.02, z * (d + 0.05));
        let along = v3(2.0 * w + 0.08, 0.0, 0.0);
        let slope = v3(0.0, ridge - h + 0.02, -z * (d + 0.05));
        grid.surface(
            cam,
            (26, 16),
            alpha,
            |u, v| at(eave + along * u + slope * v),
            |_, v| if (v * 30.0).sin() > 0.6 { [0.6, 0.15, 0.12] } else { [0.9, 0.28, 0.2] },
        );
    }

    // Из трубы идёт дымок колечками.
    for k in 0..5 {
        let age = (t * 0.35 + k as f32 / 5.0).fract();
        let p = at(v3(0.1, ridge + 0.05 + 0.5 * age, 0.05 * (age * 6.0).sin()));
        let ch = if age < 0.5 { b'o' } else { b'.' };
        grid.mark(cam, p, ch, [0.8, 0.8, 0.85], alpha * (1.0 - age));
    }
}

fn draw_tree(grid: &mut Grid, cam: &Camera, turn: f32, alpha: f32) {
    let dir = v3(-0.75, 0.5, 0.45).norm();
    let at = |p: V3| on_planet(dir, turn, p);
    let trunk = |s: f32| at(v3(0.0, -0.02 + 0.28 * s, 0.0));
    grid.surface(cam, (14, 10), alpha, |u, v| tube(&trunk, 0.04, u, v), |_, _| [0.5, 0.3, 0.15]);

    for (center, r) in [(v3(0.0, 0.4, 0.0), 0.17), (v3(0.09, 0.31, 0.06), 0.13), (v3(-0.08, 0.32, -0.06), 0.13)] {
        grid.surface(
            cam,
            (24, 44),
            alpha,
            |u, v| at(center + ellipsoid(v3(r, r, r), u, v)),
            |u, v| {
                if (u * 40.0).sin() * (v * 70.0).sin() > 0.93 {
                    [1.0, 0.25, 0.2] // яблочки
                } else {
                    mix([0.15, 0.5, 0.2], [0.35, 0.8, 0.3], u)
                }
            },
        );
    }
}

/// Раскраска головы по направлению `d` от её центра (котик смотрит вдоль +x).
fn face(d: V3, awake: bool) -> Rgb {
    for side in [1.0f32, -1.0] {
        let eye = v3(0.8, 0.28, 0.42 * side).norm();
        let near = d.dot(eye);
        if awake {
            if d.dot(v3(0.8, 0.36, 0.42 * side).norm()) > 0.994 {
                return [1.6, 1.6, 1.6]; // блик в глазу
            }
            if near > 0.955 {
                return [0.1, 0.15, 0.05];
            }
            if d.dot(v3(0.62, -0.08, 0.7 * side).norm()) > 0.975 {
                return [1.0, 0.55, 0.6]; // румяные щёчки
            }
        } else if near > 0.95 && (d.y - eye.y + 0.03).abs() < 0.035 {
            return [0.3, 0.14, 0.05]; // закрытые глазки-чёрточки
        }
    }
    if d.dot(v3(1.0, 0.05, 0.0).norm()) > 0.993 {
        return [1.0, 0.45, 0.55]; // носик
    }
    if d.x > 0.7 && d.y < 0.05 {
        return CREAM; // мордочка
    }
    if d.y > 0.55 && (d.z * 30.0).sin() > 0.5 {
        return STRIPE;
    }
    FUR
}

fn draw_cat(grid: &mut Grid, cam: &Camera, t: f32, alpha: f32) {
    let wake = smooth((t - WAKE) / 1.0);
    let stretch = smooth((t - STRETCH) / 0.8) * (1.0 - smooth((t - STRETCH - 1.6) / 0.8));
    let breath = 1.0 + 0.045 * (t * 2.6).sin() * (1.0 - wake);
    // Во сне котик повёрнут к зрителю в три четверти, проснувшись — почти анфас.
    let yaw = PI / 2.0 - 0.7 + 0.55 * smooth((t - WAKE) / 1.5);
    // При потягивании передом вниз, попой вверх.
    let pitch = -0.22 * stretch;
    let cat = |p: V3| (p * CAT_SIZE).rot_z(pitch).rot_y(yaw) + UP * R;

    // Туловище — пушистый «батон» в полоску.
    let body_c = v3(-0.03 * wake, 0.2 * breath, 0.0);
    let body_r = v3(0.42 + 0.12 * stretch, 0.2 * breath, 0.33 - 0.06 * wake);
    grid.surface(
        cam,
        (40, 90),
        alpha,
        |u, v| cat(body_c + ellipsoid(body_r, u, v)),
        |u, v| {
            let d = ellipsoid(v3(1.0, 1.0, 1.0), u, v);
            if u < 0.3 {
                CREAM
            } else if (d.x * 14.0).sin() > 0.45 {
                STRIPE
            } else {
                FUR
            }
        },
    );

    // Голова: во сне лежит на лапках, склонившись набок, потом поднимается.
    let head_c = lerp3(v3(0.3, 0.17, 0.2), v3(0.4 + 0.15 * stretch, 0.48 - 0.16 * stretch, 0.0), wake);
    let head_roll = 0.45 * (1.0 - wake);
    let head_turn = -0.5 * (1.0 - wake);
    let head = |q: V3| cat(head_c + q.rot_x(head_roll).rot_y(head_turn));
    let hr = v3(0.2, 0.18, 0.21);
    let awake = wake > 0.5;
    grid.surface(
        cam,
        (40, 80),
        alpha,
        |u, v| head(ellipsoid(hr, u, v)),
        |u, v| face(ellipsoid(v3(1.0, 1.0, 1.0), u, v), awake),
    );

    // Ушки-конусы: во сне прижаты, проснувшись — торчком.
    for side in [1.0f32, -1.0] {
        let dir = v3(0.05 - 0.25 * (1.0 - wake), 0.85, 0.5 * side).norm();
        let base = v3(dir.x * hr.x, dir.y * hr.y, dir.z * hr.z) * 0.92;
        let axis = dir * 0.16;
        let (a, b) = basis(axis);
        grid.surface(
            cam,
            (12, 24),
            alpha,
            |u, v| {
                let (s, c) = (v * TAU).sin_cos();
                head(base + axis * u + (a * c + b * s) * (0.075 * (1.0 - u)))
            },
            |u, v| {
                let (s, c) = (v * TAU).sin_cos();
                if (a * c + b * s).x > 0.3 && u < 0.7 {
                    [1.0, 0.6, 0.65] // розовое внутри
                } else if u > 0.75 {
                    STRIPE
                } else {
                    FUR
                }
            },
        );
    }

    // Передние лапки: во сне под головой, при потягивании вытянуты вперёд.
    for side in [1.0f32, -1.0] {
        let paw = lerp3(
            v3(0.3, 0.05, 0.08 + 0.1 * side),
            v3(0.32 + 0.3 * stretch, 0.05, 0.11 * side),
            wake,
        );
        grid.surface(
            cam,
            (16, 28),
            alpha,
            |u, v| cat(paw + ellipsoid(v3(0.1, 0.055, 0.07), u, v)),
            |_, _| CREAM,
        );
    }

    // Хвост: во сне обвивает котика, потом поднимается и покачивается.
    let sleep_tail = |s: f32| {
        let a = PI - s * 2.6;
        v3(0.47 * a.cos(), 0.07 + 0.03 * s, 0.38 * a.sin())
    };
    let awake_tail = |s: f32| {
        v3(-0.42 - 0.1 * s + 0.12 * s * s * s, 0.12 + 0.55 * s, 0.1 * s * (t * 2.2 + s * 3.0).sin())
    };
    let tail = |s: f32| cat(lerp3(sleep_tail(s), awake_tail(s), wake));
    grid.surface(
        cam,
        (50, 14),
        alpha,
        |u, v| tube(&tail, 0.06 * (1.0 - 0.35 * u), u, v),
        |u, _| if u > 0.85 || (u * 22.0).sin() > 0.5 { STRIPE } else { FUR },
    );

    // Пока котик спит, над ним всплывают «z» и «Z».
    let above_head = head(v3(0.0, 0.1, 0.0));
    for k in 0..6 {
        let born = 0.4 + k as f32 * 0.8;
        let age = t - born;
        if born > WAKE - 0.4 || !(0.0..2.2).contains(&age) {
            continue;
        }
        let p = above_head + v3(0.15 + 0.25 * age, 0.2 + 0.45 * age, -0.05 * age);
        let ch = if age < 0.8 { b'z' } else { b'Z' };
        grid.mark(cam, p, ch, [0.75, 0.85, 1.0], alpha * (1.0 - (age / 2.2).powi(2)));
    }
}
