//! The few Windows calls the windowing library does not offer: finding our window, checking
//! whether it is minimized, and reading touch contacts straight from pointer messages.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Down,
    Move,
    Up,
}

/// One touch contact change, in physical window pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TouchEvent {
    pub id: u32,
    pub phase: Phase,
    pub x: f32,
    pub y: f32,
}

#[cfg(windows)]
mod win {
    use super::{Phase, TouchEvent};
    use std::ffi::c_void;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicIsize, Ordering};

    type Hwnd = *mut c_void;
    type WndProc = unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize;

    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThreadId() -> u32;
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn EnumThreadWindows(
            thread: u32,
            f: unsafe extern "system" fn(Hwnd, isize) -> i32,
            data: isize,
        ) -> i32;
        fn IsWindowVisible(hwnd: Hwnd) -> i32;
        fn IsIconic(hwnd: Hwnd) -> i32;
        fn SetWindowLongPtrW(hwnd: Hwnd, index: i32, value: isize) -> isize;
        fn CallWindowProcW(
            prev: isize,
            hwnd: Hwnd,
            msg: u32,
            wparam: usize,
            lparam: isize,
        ) -> isize;
        fn GetPointerType(id: u32, kind: *mut u32) -> i32;
        fn ScreenToClient(hwnd: Hwnd, point: *mut Point) -> i32;
        fn SetWindowFeedbackSetting(
            hwnd: Hwnd,
            feedback: i32,
            flags: u32,
            size: u32,
            config: *const c_void,
        ) -> i32;
    }

    const GWLP_WNDPROC: i32 = -4;
    const WM_POINTERUPDATE: u32 = 0x0245;
    const WM_POINTERDOWN: u32 = 0x0246;
    const WM_POINTERUP: u32 = 0x0247;
    const WM_POINTERCAPTURECHANGED: u32 = 0x024C;
    const PT_TOUCH: u32 = 2;
    const PT_PEN: u32 = 3;
    const POINTER_FLAG_INCONTACT: usize = 0x0004;

    static PREV_PROC: AtomicIsize = AtomicIsize::new(0);
    static EVENTS: Mutex<Vec<TouchEvent>> = Mutex::new(Vec::new());

    fn main_window() -> Option<Hwnd> {
        unsafe extern "system" fn first_visible(hwnd: Hwnd, out: isize) -> i32 {
            // SAFETY: `out` points at the `Option` in `main_window`, alive for the call.
            unsafe {
                if IsWindowVisible(hwnd) == 0 {
                    return 1;
                }
                *(out as *mut Option<Hwnd>) = Some(hwnd);
            }
            0
        }
        let mut found: Option<Hwnd> = None;
        // SAFETY: the callback only writes through the pointer it is given.
        unsafe {
            EnumThreadWindows(
                GetCurrentThreadId(),
                first_visible,
                &mut found as *mut _ as isize,
            );
        }
        found
    }

    pub fn minimized() -> bool {
        // SAFETY: a window handle from `main_window` is valid while the game runs.
        main_window().is_some_and(|hwnd| unsafe { IsIconic(hwnd) != 0 })
    }

    unsafe extern "system" fn proc(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize {
        if matches!(
            msg,
            WM_POINTERUPDATE | WM_POINTERDOWN | WM_POINTERUP | WM_POINTERCAPTURECHANGED
        ) {
            let id = (wparam & 0xffff) as u32;
            let mut kind = 0;
            // SAFETY: plain Win32 calls on our own window with valid out pointers.
            let is_touch =
                unsafe { GetPointerType(id, &mut kind) } != 0 && matches!(kind, PT_TOUCH | PT_PEN);
            if is_touch {
                let flags = wparam >> 16;
                let phase = match msg {
                    WM_POINTERDOWN => Some(Phase::Down),
                    WM_POINTERUPDATE if flags & POINTER_FLAG_INCONTACT != 0 => Some(Phase::Move),
                    WM_POINTERUPDATE => None,
                    _ => Some(Phase::Up),
                };
                if let Some(phase) = phase {
                    // A lost capture carries no position.
                    let (x, y) = if msg == WM_POINTERCAPTURECHANGED {
                        (f32::NAN, f32::NAN)
                    } else {
                        let mut p = Point {
                            x: (lparam & 0xffff) as i16 as i32,
                            y: ((lparam >> 16) & 0xffff) as i16 as i32,
                        };
                        // SAFETY: as above.
                        unsafe { ScreenToClient(hwnd, &mut p) };
                        (p.x as f32, p.y as f32)
                    };
                    if let Ok(mut q) = EVENTS.lock()
                        && q.len() < 1024
                    {
                        q.push(TouchEvent { id, phase, x, y });
                    }
                }
                // Handled here, so Windows neither turns the touch into a delayed mouse
                // click nor waits to see whether it becomes a gesture.
                return 0;
            }
        }
        // SAFETY: forwards to the procedure we replaced, with the original arguments.
        unsafe { CallWindowProcW(PREV_PROC.load(Ordering::Relaxed), hwnd, msg, wparam, lparam) }
    }

    pub fn install_touch() -> bool {
        if PREV_PROC.load(Ordering::Relaxed) != 0 {
            return true;
        }
        let Some(hwnd) = main_window() else {
            return false;
        };
        // SAFETY: subclassing our own window from its thread; the old procedure is kept and
        // called for every message we do not handle.
        unsafe {
            let off: i32 = 0;
            // Every kind of touch and pen feedback: contact circles, tap ripples and the
            // press-and-hold ring. The game draws its own.
            for feedback in 1..=11 {
                SetWindowFeedbackSetting(hwnd, feedback, 0, 4, &off as *const i32 as *const c_void);
            }
            let ours: WndProc = proc;
            let prev = SetWindowLongPtrW(hwnd, GWLP_WNDPROC, ours as usize as isize);
            PREV_PROC.store(prev, Ordering::Relaxed);
            prev != 0
        }
    }

    pub fn drain_touches(out: &mut Vec<TouchEvent>) {
        if let Ok(mut q) = EVENTS.lock() {
            out.append(&mut q);
        }
    }
}

#[cfg(windows)]
pub use win::{drain_touches, install_touch, minimized};

#[cfg(not(windows))]
pub fn minimized() -> bool {
    false
}

#[cfg(not(windows))]
pub fn install_touch() -> bool {
    true
}

/// Touch changes since the last call. Elsewhere than Windows the windowing library's own
/// touch list is used.
#[cfg(not(windows))]
pub fn drain_touches(out: &mut Vec<TouchEvent>) {
    use macroquad::input::{TouchPhase, touches};
    let k = macroquad::window::screen_dpi_scale();
    for t in touches() {
        let phase = match t.phase {
            TouchPhase::Started => Phase::Down,
            TouchPhase::Moved | TouchPhase::Stationary => Phase::Move,
            TouchPhase::Ended | TouchPhase::Cancelled => Phase::Up,
        };
        out.push(TouchEvent {
            id: t.id as u32,
            phase,
            x: t.position.x * k,
            y: t.position.y * k,
        });
    }
}
