//! Общая часть показа, одинаковая для всех систем: какая сцена, сколько
//! прошло времени, круги и готовый кадр в пикселях.

use std::time::Instant;

use crate::render::{Grid, HEIGHT, WIDTH};
use crate::scenes::Scene;

pub struct Show {
    scene: Scene,
    /// Случайный режим: после каждого круга — новая случайная сцена.
    random: bool,
    start: Instant,
    grid: Grid,
    /// Готовый кадр WIDTH×HEIGHT, пиксель = 0x00RRGGBB.
    pub buf: Vec<u32>,
}

impl Show {
    pub fn new(scene: Scene, random: bool) -> Show {
        Show { scene, random, start: Instant::now(), grid: Grid::new(), buf: vec![0; WIDTH * HEIGHT] }
    }

    /// Начать текущую сцену заново.
    pub fn restart(&mut self) {
        self.start = Instant::now();
    }

    /// Считает следующий кадр в `buf`. Когда круг закончился, начинает заново
    /// (в случайном режиме — с другой сценой).
    pub fn frame(&mut self) {
        let mut t = self.start.elapsed().as_secs_f32();
        if t >= self.scene.duration() {
            if self.random {
                self.scene = Scene::random_except(self.scene);
            }
            self.start = Instant::now();
            t = 0.0;
        }
        self.grid.clear();
        self.scene.draw(&mut self.grid, t);
        self.grid.progress(t, self.scene.duration());
        self.grid.to_pixels(&mut self.buf);
    }
}

/// Где и какого размера рисовать кадр в окне `w`×`h`, сохраняя пропорции:
/// (x, y, ширина, высота).
pub fn fit(w: u32, h: u32) -> (u32, u32, u32, u32) {
    let scale = (w as f32 / WIDTH as f32).min(h as f32 / HEIGHT as f32);
    let (dw, dh) = (((WIDTH as f32 * scale) as u32).min(w), ((HEIGHT as f32 * scale) as u32).min(h));
    ((w - dw) / 2, (h - dh) / 2, dw, dh)
}
