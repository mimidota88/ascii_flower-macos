//! Окно для Windows, прямо на Windows API.
//!
//! Кадры рисуются по таймеру: таймер срабатывает и тогда, когда окно тащат
//! за заголовок или меняют его размер (в это время Windows крутит свой цикл
//! сообщений, и обычный цикл программы стоит).

use std::cell::RefCell;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_ESCAPE, VK_F11, VK_RETURN, VK_SPACE};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::render::{HEIGHT, WIDTH};
use crate::show::{Show, fit};

struct State {
    show: Show,
    /// Где было окно до полного экрана, чтобы потом вернуть его на место.
    windowed: Option<(isize, WINDOWPLACEMENT)>,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// Окошко с сообщением (консоли у программы нет).
pub fn message(text: &str) {
    let (text, caption) = (wide(text), wide("Анимация"));
    unsafe { MessageBoxW(null_mut(), text.as_ptr(), caption.as_ptr(), MB_ICONINFORMATION) };
}

/// Выводит готовый кадр в окно, растягивая с сохранением пропорций.
/// Поля по краям закрашиваются чёрным.
fn present(hwnd: HWND, hdc: HDC) {
    STATE.with_borrow(|state| {
        let Some(state) = state else { return };
        let mut rc: RECT = unsafe { zeroed() };
        unsafe { GetClientRect(hwnd, &mut rc) };
        let (cw, ch) = (rc.right - rc.left, rc.bottom - rc.top);
        if cw <= 0 || ch <= 0 {
            return;
        }
        let (x0, y0, dw, dh) = fit(cw as u32, ch as u32);
        let (x0, y0, dw, dh) = (x0 as i32, y0 as i32, dw as i32, dh as i32);

        let mut info: BITMAPINFO = unsafe { zeroed() };
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = WIDTH as i32;
        info.bmiHeader.biHeight = -(HEIGHT as i32); // строки сверху вниз
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        info.bmiHeader.biCompression = BI_RGB as _;

        unsafe {
            let black = GetStockObject(BLACK_BRUSH) as HBRUSH;
            for bar in [
                RECT { left: 0, top: 0, right: cw, bottom: y0 },
                RECT { left: 0, top: y0 + dh, right: cw, bottom: ch },
                RECT { left: 0, top: y0, right: x0, bottom: y0 + dh },
                RECT { left: x0 + dw, top: y0, right: cw, bottom: y0 + dh },
            ] {
                if bar.right > bar.left && bar.bottom > bar.top {
                    FillRect(hdc, &bar, black);
                }
            }
            // HALFTONE сглаживает буквы при растягивании на дробный масштаб.
            SetStretchBltMode(hdc, HALFTONE as _);
            SetBrushOrgEx(hdc, 0, 0, null_mut());
            StretchDIBits(
                hdc,
                x0,
                y0,
                dw,
                dh,
                0,
                0,
                WIDTH as i32,
                HEIGHT as i32,
                state.show.buf.as_ptr().cast(),
                &info,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
        }
    });
}

fn redraw(hwnd: HWND) {
    unsafe {
        let hdc = GetDC(hwnd);
        present(hwnd, hdc);
        ReleaseDC(hwnd, hdc);
    }
}

fn with_show(f: impl FnOnce(&mut Show)) {
    STATE.with_borrow_mut(|state| {
        if let Some(state) = state {
            f(&mut state.show);
        }
    });
}

/// Полный экран без рамки и обратно.
fn toggle_fullscreen(hwnd: HWND) {
    // Состояние достаём заранее: SetWindowPos ниже сам шлёт окну сообщения.
    let saved = STATE.with_borrow_mut(|state| state.as_mut().and_then(|state| state.windowed.take()));
    unsafe {
        match saved {
            None => {
                let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
                let mut placement: WINDOWPLACEMENT = zeroed();
                placement.length = size_of::<WINDOWPLACEMENT>() as u32;
                GetWindowPlacement(hwnd, &mut placement);
                let mut monitor: MONITORINFO = zeroed();
                monitor.cbSize = size_of::<MONITORINFO>() as u32;
                GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut monitor);
                STATE.with_borrow_mut(|state| {
                    if let Some(state) = state {
                        state.windowed = Some((style, placement));
                    }
                });
                SetWindowLongPtrW(hwnd, GWL_STYLE, style & !(WS_OVERLAPPEDWINDOW as isize));
                let r = monitor.rcMonitor;
                SetWindowPos(
                    hwnd,
                    HWND_TOP,
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_NOOWNERZORDER | SWP_FRAMECHANGED,
                );
            }
            Some((style, placement)) => {
                SetWindowLongPtrW(hwnd, GWL_STYLE, style);
                SetWindowPlacement(hwnd, &placement);
                SetWindowPos(
                    hwnd,
                    null_mut(),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOOWNERZORDER | SWP_FRAMECHANGED,
                );
            }
        }
    }
}

const FRAME_TIMER: usize = 1;

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER if wparam == FRAME_TIMER => {
            with_show(Show::frame);
            redraw(hwnd);
            0
        }
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = unsafe { zeroed() };
            let hdc = unsafe { BeginPaint(hwnd, &mut ps) };
            present(hwnd, hdc);
            unsafe { EndPaint(hwnd, &ps) };
            0
        }
        // Фон не стираем: кадр и так закрывает всё окно, а стирание даёт мерцание.
        WM_ERASEBKGND => 1,
        WM_SIZE => {
            redraw(hwnd);
            0
        }
        WM_KEYDOWN => {
            match wparam as u16 {
                VK_ESCAPE => unsafe {
                    DestroyWindow(hwnd);
                },
                VK_SPACE => with_show(Show::restart),
                // F11 или просто F (код клавиши не зависит от раскладки).
                VK_F11 | 0x46 => toggle_fullscreen(hwnd),
                _ => {}
            }
            0
        }
        // Alt+Enter. Остальные Alt-сочетания (например Alt+F4) отдаём Windows.
        WM_SYSKEYDOWN if wparam as u16 == VK_RETURN => {
            toggle_fullscreen(hwnd);
            0
        }
        // Иначе на Alt+Enter Windows ещё и пискнет.
        WM_SYSCHAR if wparam == '\r' as usize => 0,
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

pub fn run(show: Show) {
    STATE.with_borrow_mut(|state| *state = Some(State { show, windowed: None }));

    unsafe {
        let instance = GetModuleHandleW(null());
        let class_name = wide("AsciiSceneWindow");
        let mut class: WNDCLASSEXW = zeroed();
        class.cbSize = size_of::<WNDCLASSEXW>() as u32;
        class.style = CS_HREDRAW | CS_VREDRAW;
        class.lpfnWndProc = Some(window_proc);
        class.hInstance = instance;
        class.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
        class.hIcon = LoadIconW(null_mut(), IDI_APPLICATION);
        class.lpszClassName = class_name.as_ptr();
        RegisterClassExW(&class);

        // Размер окна подбираем так, чтобы внутри поместилось ровно 1024×768.
        let mut frame = RECT { left: 0, top: 0, right: WIDTH as i32, bottom: HEIGHT as i32 };
        AdjustWindowRect(&mut frame, WS_OVERLAPPEDWINDOW, 0);
        let (w, h) = (frame.right - frame.left, frame.bottom - frame.top);
        let x = ((GetSystemMetrics(SM_CXSCREEN) - w) / 2).max(0);
        let y = ((GetSystemMetrics(SM_CYSCREEN) - h) / 2).max(0);

        let title = wide(crate::TITLE);
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW,
            x,
            y,
            w,
            h,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if hwnd.is_null() {
            message("Не получилось открыть окно.");
            return;
        }
        ShowWindow(hwnd, SW_SHOW);
        // ~60 кадров в секунду (Windows округлит до своего шага таймера).
        SetTimer(hwnd, FRAME_TIMER, 15, None);

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
