//! Win+D without Explorer: minimize every app window, press again to bring the same windows back.
//! Used by reshell (keyboard hook) and rs-shell (when it is the shell).
use std::sync::Mutex;
use windows_sys::{
    core::BOOL,
    Win32::{Foundation::{HWND, LPARAM}, Graphics::Dwm::DwmGetWindowAttribute, UI::WindowsAndMessaging::*},
};

static HIDDEN: Mutex<Vec<isize>> = Mutex::new(Vec::new());

/// Anything open on screen means "minimize": after a window was brought back by hand the old list must not turn the next
/// press into a silent "restore".
///
/// All at once, like Explorer's own Win+D: the desktop takes the focus first, then every window is minimized with
/// ShowWindowAsync and without activation. ShowWindow(SW_MINIMIZE) waited for each app in turn (the windows went down one
/// by one, a hung one held up the rest) and every minimize activated the next window, which repainted just before it went
/// too: the flicker with many browser windows open.
pub fn toggle() {
    let mut hid = HIDDEN.lock().unwrap();
    unsafe {
        let mut v: Vec<isize> = vec![];
        EnumWindows(Some(collect), &mut v as *mut _ as LPARAM); // top of the z-order first
        if !v.is_empty() {
            let desk = FindWindowW(w("Progman").as_ptr(), std::ptr::null());
            if !desk.is_null() {
                SetForegroundWindow(desk);
            }
            v.iter().for_each(|&h| { ShowWindowAsync(h as HWND, SW_SHOWMINNOACTIVE); });
            *hid = v;
        } else {
            hid.retain(|&h| IsWindow(h as HWND) != 0);
            // bottom first, none activated: then the order they come back in is the order they were in
            hid.iter().rev().for_each(|&h| { ShowWindowAsync(h as HWND, SW_SHOWNOACTIVATE); });
            restack(&hid);
            if let Some(&top) = hid.first() {
                SetForegroundWindow(top as HWND);
            }
            hid.clear();
        }
    }
}

/// Puts the restored windows back in their old z-order (`v` top first). The async restores run in each app's own thread,
/// so the order they finish in is not known: wait (briefly) until they are up, then stack them in one go.
unsafe fn restack(v: &[isize]) {
    unsafe {
        for _ in 0..30 {
            if v.iter().all(|&h| IsIconic(h as HWND) == 0) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let mut d = BeginDeferWindowPos(v.len() as i32);
        let mut after = HWND_TOP;
        for &h in v {
            if !d.is_null() {
                d = DeferWindowPos(d, h as HWND, after, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER);
            }
            after = h as HWND;
        }
        if !d.is_null() {
            EndDeferWindowPos(d);
        }
    }
}

fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

unsafe extern "system" fn collect(h: HWND, lp: LPARAM) -> BOOL {
    unsafe {
        let mut cloaked = 0u32; // DWMWA_CLOAKED: UWP ghosts that are "visible" but not on screen
        DwmGetWindowAttribute(h, 14, &mut cloaked as *mut _ as _, 4);
        let tool = GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW != 0; // topbar, desktop, tray hosts
        if IsWindowVisible(h) != 0 && IsIconic(h) == 0 && !tool && cloaked == 0 && GetWindow(h, GW_OWNER).is_null() && GetWindowTextLengthW(h) > 0 && !is_desktop(h) {
            (*(lp as *mut Vec<isize>)).push(h as isize);
        }
        1
    }
}

/// The desktop itself (Explorer's, or the rust-explorer one, which also registers as "Progman") must never be minimized.
fn is_desktop(h: HWND) -> bool {
    let mut cls = [0u16; 32];
    let n = unsafe { GetClassNameW(h, cls.as_mut_ptr(), cls.len() as i32) } as usize;
    is_desktop_class(&String::from_utf16_lossy(&cls[..n]))
}

fn is_desktop_class(c: &str) -> bool {
    matches!(c, "Progman" | "WorkerW")
}

#[cfg(test)]
mod tests {
    #[test]
    fn desktop_classes() {
        assert!(super::is_desktop_class("Progman"));
        assert!(!super::is_desktop_class("Notepad"));
    }
}
