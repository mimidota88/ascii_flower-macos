//! Окно для macOS (и Linux) на winit + softbuffer.
//!
//! На Маке окно при перетаскивании за заголовок не блокирует программу,
//! а при изменении размера winit сам просит перерисовку — анимация идёт.

use std::num::NonZeroU32;
use std::rc::Rc;
use std::time::{Duration, Instant};

use softbuffer::{Context, Surface};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, ModifiersState, NamedKey};
use winit::window::{Fullscreen, Window, WindowId};

use crate::render::{HEIGHT, WIDTH};
use crate::show::{Show, fit};

/// Около 60 кадров в секунду.
const FRAME: Duration = Duration::from_micros(16_667);

struct Viewer {
    show: Show,
    window: Option<Rc<Window>>,
    _context: Option<Context<Rc<Window>>>,
    surface: Option<Surface<Rc<Window>, Rc<Window>>>,
    modifiers: ModifiersState,
    next_frame: Instant,
}

impl Viewer {
    fn toggle_fullscreen(&self) {
        if let Some(window) = &self.window {
            let next = match window.fullscreen() {
                Some(_) => None,
                None => Some(Fullscreen::Borderless(None)),
            };
            window.set_fullscreen(next);
        }
    }

    fn key(&mut self, event_loop: &ActiveEventLoop, key: Key) {
        let command = self.modifiers.super_key();
        match key.as_ref() {
            Key::Named(NamedKey::Escape) => event_loop.exit(),
            Key::Named(NamedKey::Space) => self.show.restart(),
            Key::Named(NamedKey::F11) => self.toggle_fullscreen(),
            Key::Named(NamedKey::Enter) if self.modifiers.alt_key() => self.toggle_fullscreen(),
            // Cmd+Q и Cmd+W — как в любой маковской программе.
            Key::Character(c) if command && (c == "q" || c == "w" || c == "й" || c == "ц") => {
                event_loop.exit()
            }
            // Клавиша F (в русской раскладке на ней «А»).
            Key::Character(c) if !command && (c.eq_ignore_ascii_case("f") || c == "а" || c == "А") => {
                self.toggle_fullscreen()
            }
            _ => {}
        }
    }

    /// Растягивает готовый кадр на всё окно (по ближайшему пикселю),
    /// сохраняя пропорции; поля по краям чёрные.
    fn draw(&mut self) {
        let (Some(window), Some(surface)) = (&self.window, &mut self.surface) else { return };
        let size = window.inner_size();
        let (Some(nw), Some(nh)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) else {
            return;
        };
        if surface.resize(nw, nh).is_err() {
            return;
        }
        let Ok(mut buffer) = surface.buffer_mut() else { return };
        let w = size.width as usize;
        let (x0, y0, dw, dh) = fit(size.width, size.height);
        let (x0, y0, dw, dh) = (x0 as usize, y0 as usize, dw as usize, dh as usize);

        buffer.fill(0);
        if dw > 0 && dh > 0 {
            let columns: Vec<usize> = (0..dw).map(|x| x * WIDTH / dw).collect();
            let mut last_row = usize::MAX;
            for y in 0..dh {
                let src_row = y * HEIGHT / dh;
                let start = (y0 + y) * w + x0;
                if src_row == last_row {
                    // Такая же строка, как предыдущая, — просто копируем её.
                    buffer.copy_within(start - w..start - w + dw, start);
                } else {
                    let src = &self.show.buf[src_row * WIDTH..][..WIDTH];
                    for (dst, &sx) in buffer[start..start + dw].iter_mut().zip(&columns) {
                        *dst = src[sx];
                    }
                    last_row = src_row;
                }
            }
        }
        window.pre_present_notify();
        let _ = buffer.present();
    }
}

impl ApplicationHandler for Viewer {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attributes = Window::default_attributes()
            .with_title(crate::TITLE)
            .with_inner_size(LogicalSize::new(WIDTH as f64, HEIGHT as f64));
        let window = match event_loop.create_window(attributes) {
            Ok(window) => Rc::new(window),
            Err(error) => {
                crate::message(&format!("Не получилось открыть окно: {error}"));
                event_loop.exit();
                return;
            }
        };
        let surface = Context::new(window.clone())
            .and_then(|context| Surface::new(&context, window.clone()).map(|surface| (context, surface)));
        match surface {
            Ok((context, surface)) => {
                self._context = Some(context);
                self.surface = Some(surface);
                self.window = Some(window);
            }
            Err(error) => {
                crate::message(&format!("Не получилось подготовить рисование: {error}"));
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::ModifiersChanged(modifiers) => self.modifiers = modifiers.state(),
            WindowEvent::KeyboardInput {
                event: KeyEvent { logical_key, state: ElementState::Pressed, repeat: false, .. },
                ..
            } => self.key(event_loop, logical_key),
            WindowEvent::Resized(_) => {
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => self.draw(),
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let now = Instant::now();
        if now >= self.next_frame {
            self.show.frame();
            if let Some(window) = &self.window {
                window.request_redraw();
            }
            self.next_frame = now + FRAME;
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(self.next_frame));
    }
}

pub fn run(show: Show) {
    let event_loop = match EventLoop::new() {
        Ok(event_loop) => event_loop,
        Err(error) => {
            crate::message(&format!("Не получилось запустить окно: {error}"));
            return;
        }
    };
    let mut viewer = Viewer {
        show,
        window: None,
        _context: None,
        surface: None,
        modifiers: ModifiersState::empty(),
        next_frame: Instant::now(),
    };
    if let Err(error) = event_loop.run_app(&mut viewer) {
        crate::message(&format!("Окно закрылось с ошибкой: {error}"));
    }
}
