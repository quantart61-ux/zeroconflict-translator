//! Prints whether direct typing would refuse the visible window of a process
//! (`elevation::input_blocked`). Reads only window handles: the process is
//! never opened. Usage: `cargo run --example uipi_check -- <pid>`
#[cfg(windows)]
fn main() {
    use windows::Win32::Foundation::{HWND, LPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindowThreadProcessId, IsWindowVisible};
    use windows::core::BOOL;

    let pid: u32 = std::env::args().nth(1).and_then(|a| a.parse().ok()).expect("usage: uipi_check <pid>");
    static mut FOUND: (u32, isize) = (0, 0);
    unsafe extern "system" fn each(h: HWND, _: LPARAM) -> BOOL {
        let mut p = 0;
        unsafe {
            GetWindowThreadProcessId(h, Some(&mut p));
            if p == FOUND.0 && IsWindowVisible(h).as_bool() {
                FOUND.1 = h.0 as isize;
                return BOOL(0);
            }
        }
        BOOL(1)
    }
    let hwnd = unsafe {
        FOUND = (pid, 0);
        let _ = EnumWindows(Some(each), LPARAM(0));
        HWND(FOUND.1 as *mut _)
    };
    if hwnd.is_invalid() {
        println!("no visible window for pid {pid}");
        return;
    }
    println!("pid {pid}: input_blocked = {}", win_input::elevation::input_blocked(hwnd));
}

#[cfg(not(windows))]
fn main() {}
