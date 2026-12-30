//! The window that another copy of this program has open, found by its title.

use crate::win::proc::image_path;
use crate::win::wide;
use std::ffi::c_void;
use std::path::PathBuf;

const SW_RESTORE: i32 = 9;
const WM_CLOSE: u32 = 0x0010;

#[link(name = "user32")]
unsafe extern "system" {
    fn FindWindowExW(parent: *mut c_void, after: *mut c_void, class: *const u16, title: *const u16) -> *mut c_void;
    fn GetWindowThreadProcessId(window: *mut c_void, pid: *mut u32) -> u32;
    fn IsWindowVisible(window: *mut c_void) -> i32;
    fn IsIconic(window: *mut c_void) -> i32;
    fn PostMessageW(window: *mut c_void, message: u32, wparam: usize, lparam: isize) -> i32;
    fn ShowWindow(window: *mut c_void, command: i32) -> i32;
    fn SetForegroundWindow(window: *mut c_void) -> i32;
}

pub struct OpenWindow {
    window: *mut c_void,
    /// The program file it runs from, by the name the file has now.
    pub program: PathBuf,
}

impl OpenWindow {
    /// The visible top-level window of this program with exactly this title. Hidden windows are
    /// skipped: the engine's tray keeps one with the same title. So are other programs: Explorer
    /// names its window after the folder it shows.
    pub fn find(title: &str) -> Option<OpenWindow> {
        let me = std::env::current_exe().ok()?.file_name()?.to_string_lossy().to_lowercase();
        let title = wide(title);
        let mut window = std::ptr::null_mut();
        loop {
            // SAFETY: top-level windows only, after the last one found; a zero-terminated title.
            window = unsafe { FindWindowExW(std::ptr::null_mut(), window, std::ptr::null(), title.as_ptr()) };
            if window.is_null() {
                return None;
            }
            let mut pid = 0;
            // SAFETY: a window handle Windows just gave; the calls only read from it.
            let visible = unsafe { GetWindowThreadProcessId(window, &mut pid) != 0 && IsWindowVisible(window) != 0 };
            if visible
                && let Some(program) = image_path(pid)
                && program.file_name().is_some_and(|name| name.to_string_lossy().to_lowercase().starts_with(&me))
            {
                return Some(OpenWindow { window, program });
            }
        }
    }

    /// Brings it to the front.
    pub fn show(&self) {
        // SAFETY: a window handle Windows gave; on one that is gone these calls only fail.
        unsafe {
            if IsIconic(self.window) != 0 {
                ShowWindow(self.window, SW_RESTORE);
            }
            SetForegroundWindow(self.window);
        }
    }

    /// Asks it to close, as its X does.
    pub fn close(&self) {
        // SAFETY: as in `show`.
        unsafe { PostMessageW(self.window, WM_CLOSE, 0, 0) };
    }
}
