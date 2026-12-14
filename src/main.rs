// Без консольного окна на Windows: у программы только своё окно с анимацией.
#![windows_subsystem = "windows"]

//! Показывает 3D-ASCII-сцену в своём окне, по кругу. Работает на Windows и macOS.
//!
//! Запуск: `launcher [--scene flower|cat|crystals|butterfly|random]`.
//! Без `--scene` показывается цветок.
//!
//! Клавиши: пробел — сцена заново, F (или F11, Alt+Enter) — весь экран, Esc — выход.

mod render;
mod scenes;
mod show;

#[cfg(any(not(windows), feature = "portable"))]
mod portable;
#[cfg(windows)]
#[cfg_attr(feature = "portable", allow(dead_code))]
mod win;

use scenes::Scene;
use show::Show;

const TITLE: &str = "ASCII-сцена — F весь экран, пробел заново, Esc выход";

/// Какую сцену показать: (сцена, случайный режим, сообщение об ошибке).
fn parse_scene() -> (Scene, bool, Option<String>) {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--scene" {
            let name = args.next().unwrap_or_default().to_lowercase();
            if name == "random" {
                return (Scene::random_except(Scene::Flower), true, None);
            }
            return match Scene::from_name(&name) {
                Some(scene) => (scene, false, None),
                None => (
                    Scene::Flower,
                    false,
                    Some(format!(
                        "Нет сцены «{name}», покажу цветок.\nЕсть: flower, cat, crystals, butterfly, random."
                    )),
                ),
            };
        }
    }
    (Scene::Flower, false, None)
}

fn message(text: &str) {
    #[cfg(windows)]
    win::message(text);
    #[cfg(not(windows))]
    eprintln!("{text}");
}

fn main() {
    let (scene, random, problem) = parse_scene();
    if let Some(problem) = problem {
        message(&problem);
    }
    let show = Show::new(scene, random);

    #[cfg(all(windows, not(feature = "portable")))]
    win::run(show);
    #[cfg(any(not(windows), feature = "portable"))]
    portable::run(show);
}
