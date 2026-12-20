//! Which program owns a window: its exe file name and its title.
//!
//! Used to pick a per-game word list. Built so that nothing touches the
//! game: the exe name comes from the system process list (a ToolHelp
//! snapshot), not from opening the game's process, so no handle to the game
//! is ever requested (kernel anti-cheat logs and blocks those). The title is
//! the caption Windows already keeps for the window.

/// A window's owner, as plain names.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Identity {
    /// File name of the process image, as Windows lists it (`cs2.exe`).
    pub exe: String,
    /// Window title.
    pub title: String,
}

#[cfg(windows)]
mod win {
    use super::Identity;
    use windows::Win32::Foundation::{CloseHandle, HWND};
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
    };
    use windows::Win32::UI::WindowsAndMessaging::{GetWindowTextW, GetWindowThreadProcessId};

    /// The owner of `hwnd` (a raw window handle), or `None` for no window.
    pub fn of_window(hwnd: isize) -> Option<Identity> {
        if hwnd == 0 {
            return None;
        }
        let h = HWND(hwnd as *mut _);
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
        if pid == 0 {
            return None;
        }
        let mut buf = [0u16; 512];
        let n = unsafe { GetWindowTextW(h, &mut buf) };
        let title = String::from_utf16_lossy(&buf[..n.max(0) as usize]);
        Some(Identity { exe: exe_of_pid(pid).unwrap_or_default(), title })
    }

    /// The exe file name of a process, from the system process list.
    pub fn exe_of_pid(pid: u32) -> Option<String> {
        let snap = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }.ok()?;
        let mut entry = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut found = None;
        let mut more = unsafe { Process32FirstW(snap, &mut entry) }.is_ok();
        while more {
            if entry.th32ProcessID == pid {
                let len = entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(entry.szExeFile.len());
                found = Some(String::from_utf16_lossy(&entry.szExeFile[..len]));
                break;
            }
            more = unsafe { Process32NextW(snap, &mut entry) }.is_ok();
        }
        unsafe {
            let _ = CloseHandle(snap);
        }
        found
    }
}

#[cfg(windows)]
pub use win::{exe_of_pid, of_window};

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn finds_its_own_exe_name() {
        let exe = exe_of_pid(std::process::id()).expect("own process is listed");
        let own = std::env::current_exe().unwrap();
        assert!(exe.eq_ignore_ascii_case(own.file_name().unwrap().to_str().unwrap()), "{exe}");
    }

    #[test]
    fn no_window_gives_nothing() {
        assert_eq!(of_window(0), None);
        assert_eq!(exe_of_pid(u32::MAX), None);
    }
}