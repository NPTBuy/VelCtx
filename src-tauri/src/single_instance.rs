use std::ffi::c_void;
use std::ptr::{null, null_mut};

pub const DEFAULT_MUTEX_NAME: &str = r"Local\VelCtx_SingleInstance_Mutex";

const ERROR_ALREADY_EXISTS: u32 = 183;
const MB_OK: u32 = 0x0000_0000;
const MB_ICONINFORMATION: u32 = 0x0000_0040;

#[link(name = "kernel32")]
extern "system" {
    fn CreateMutexW(
        lp_mutex_attributes: *const c_void,
        b_initial_owner: i32,
        lp_name: *const u16,
    ) -> *mut c_void;
    fn GetLastError() -> u32;
    fn CloseHandle(h_object: *mut c_void) -> i32;
}

#[link(name = "user32")]
extern "system" {
    fn MessageBoxW(
        h_wnd: *mut c_void,
        lp_text: *const u16,
        lp_caption: *const u16,
        u_type: u32,
    ) -> i32;
}

#[derive(Debug, PartialEq, Eq)]
pub enum SingleInstanceError {
    AlreadyRunning,
    SystemError(u32),
}

pub struct SingleInstanceGuard {
    handle: *mut c_void,
}

// Windows mutex handle is owned exclusively by this guard and closed once on Drop.
unsafe impl Send for SingleInstanceGuard {}

impl SingleInstanceGuard {
    pub fn acquire() -> Result<Self, SingleInstanceError> {
        Self::acquire_named(DEFAULT_MUTEX_NAME)
    }

    pub fn acquire_named(name: &str) -> Result<Self, SingleInstanceError> {
        let wide = to_wide_null(name);
        unsafe {
            let handle = CreateMutexW(null(), 0, wide.as_ptr());
            if handle.is_null() {
                return Err(SingleInstanceError::SystemError(GetLastError()));
            }
            if GetLastError() == ERROR_ALREADY_EXISTS {
                CloseHandle(handle);
                return Err(SingleInstanceError::AlreadyRunning);
            }
            Ok(Self { handle })
        }
    }
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                CloseHandle(self.handle);
            }
            self.handle = null_mut();
        }
    }
}

pub fn already_running_message(lang: &str) -> &'static str {
    if lang.eq_ignore_ascii_case("en") {
        "VelCtx is already running."
    } else {
        "VelCtx đang chạy."
    }
}

pub fn show_already_running_dialog() {
    let lang = crate::config::load_app_config().language;
    let text = to_wide_null(already_running_message(&lang));
    let caption = to_wide_null("VelCtx");
    unsafe {
        MessageBoxW(
            null_mut(),
            text.as_ptr(),
            caption.as_ptr(),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}

fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

    #[test]
    fn single_instance_guard_blocks_second_and_reacquires_after_drop() {
        let id = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        let name = format!(r"Local\VelCtx_UnitTest_Mutex_{}_{}", std::process::id(), id);

        let first = SingleInstanceGuard::acquire_named(&name).expect("first acquire should succeed");
        let second = SingleInstanceGuard::acquire_named(&name);
        assert_eq!(second.err(), Some(SingleInstanceError::AlreadyRunning));

        drop(first);

        let third = SingleInstanceGuard::acquire_named(&name)
            .expect("acquire after drop should succeed");
        drop(third);
    }

    #[test]
    fn already_running_message_matches_language() {
        assert_eq!(already_running_message("vi"), "VelCtx đang chạy.");
        assert_eq!(already_running_message("en"), "VelCtx is already running.");
        assert_eq!(already_running_message("other"), "VelCtx đang chạy.");
    }
}
