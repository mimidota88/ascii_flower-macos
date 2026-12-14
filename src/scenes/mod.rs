//! Сцены лаунчера. Каждая рисует свой кадр по времени `t` от начала, в секундах.

mod butterfly;
mod cat;
mod crystals;
mod flower;

use std::time::{SystemTime, UNIX_EPOCH};

use crate::render::Grid;

#[derive(Clone, Copy)]
pub enum Scene {
    Flower,
    Cat,
    Crystals,
    Butterfly,
}

impl Scene {
    pub const ALL: [Scene; 4] = [Scene::Flower, Scene::Cat, Scene::Crystals, Scene::Butterfly];

    /// Сцена по имени из параметра `--scene`.
    pub fn from_name(name: &str) -> Option<Scene> {
        Self::ALL.into_iter().find(|scene| scene.name() == name)
    }

    pub fn name(self) -> &'static str {
        match self {
            Scene::Flower => "flower",
            Scene::Cat => "cat",
            Scene::Crystals => "crystals",
            Scene::Butterfly => "butterfly",
        }
    }

    /// Случайная сцена, но не `previous`, чтобы по кругу не повторялась одна и та же.
    pub fn random_except(previous: Scene) -> Scene {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.subsec_nanos());
        let others: Vec<Scene> =
            Self::ALL.into_iter().filter(|scene| scene.name() != previous.name()).collect();
        others[nanos as usize % others.len()]
    }

    pub fn duration(self) -> f32 {
        match self {
            Scene::Flower => flower::DURATION,
            Scene::Cat => cat::DURATION,
            Scene::Crystals => crystals::DURATION,
            Scene::Butterfly => butterfly::DURATION,
        }
    }

    pub fn draw(self, grid: &mut Grid, t: f32) {
        match self {
            Scene::Flower => flower::draw(grid, t),
            Scene::Cat => cat::draw(grid, t),
            Scene::Crystals => crystals::draw(grid, t),
            Scene::Butterfly => butterfly::draw(grid, t),
        }
    }
}
