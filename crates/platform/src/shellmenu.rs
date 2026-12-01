//! Windows' own right-click menu for an app or file — the same menu Start and
//! File Explorer show (Run as administrator, Open file location, Pin to Start,
//! Uninstall, Properties…) — plus a direct "run as administrator" launch.
//!
//! Must be called on an STA thread (Azr's UI thread already is).

use std::cell::RefCell;
use windows::core::{Interface, HSTRING, PCSTR, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::UI::Shell::{
    BHID_SFUIObject, IContextMenu, IContextMenu2, IContextMenu3, IShellItem,
    SHCreateItemFromParsingName, CMF_NORMAL, CMIC_MASK_PTINVOKE, CMINVOKECOMMANDINFO,
    CMINVOKECOMMANDINFOEX,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, GetMenuItemCount, PostMessageW, SetForegroundWindow,
    TrackPopupMenuEx, MF_SEPARATOR, MF_STRING, SW_SHOWNORMAL, TPM_RETURNCMD, TPM_RIGHTBUTTON,
    WM_NULL,
};

const CMIC_MASK_UNICODE: u32 = 0x0000_4000;
/// Command ids handed to the shell: FIRST..=LAST. Azr's own items live above.
const FIRST: u32 = 1;
const LAST: u32 = 0x6FFF;
const ID_LOCATION: u32 = 0x7001;

thread_local! {
    /// The menu currently on screen, so owner-drawn submenus ("Open with",
    /// "Send to") can be forwarded to it from the owner window's procedure.
    static ACTIVE: RefCell<Option<IContextMenu>> = const { RefCell::new(None) };
}

/// A real file-system path (as opposed to `shell:AppsFolder\…` or a URL).
pub fn is_file_path(path: &str) -> bool {
    let b = path.as_bytes();
    (b.len() > 2 && b[0].is_ascii_alphabetic() && b[1] == b':' && matches!(b[2], b'\\' | b'/'))
        || path.starts_with("\\\\")
}

fn context_menu(path: &str) -> Option<IContextMenu> {
    unsafe {
        let item: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(path), None).ok()?;
        item.BindToHandler::<_, IContextMenu>(None, &BHID_SFUIObject)
            .ok()
    }
}

enum Verb<'a> {
    Id(u32),
    Name(&'a str),
}

unsafe fn invoke(cm: &IContextMenu, hwnd: HWND, verb: Verb, at: Option<POINT>) -> bool {
    let (name_a, name_w) = match verb {
        Verb::Name(v) => (format!("{v}\0"), HSTRING::from(v)),
        Verb::Id(_) => (String::new(), HSTRING::new()),
    };
    let mut info = CMINVOKECOMMANDINFOEX {
        cbSize: size_of::<CMINVOKECOMMANDINFOEX>() as u32,
        fMask: CMIC_MASK_UNICODE,
        hwnd,
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    match verb {
        // MAKEINTRESOURCE: the offset of the chosen id from FIRST.
        Verb::Id(offset) => {
            info.lpVerb = PCSTR(offset as usize as *const u8);
            info.lpVerbW = PCWSTR(offset as usize as *const u16);
        }
        Verb::Name(_) => {
            info.lpVerb = PCSTR(name_a.as_ptr());
            info.lpVerbW = PCWSTR(name_w.as_ptr());
        }
    }
    if let Some(p) = at {
        info.fMask |= CMIC_MASK_PTINVOKE;
        info.ptInvoke = p;
    }
    unsafe {
        cm.InvokeCommand(&info as *const CMINVOKECOMMANDINFOEX as *const CMINVOKECOMMANDINFO)
            .is_ok()
    }
}

/// Shows the Windows context menu for `path` at screen point `at`, owned by
/// `hwnd`. For plain files an "Open file location" item (`location_label`)
/// is added on top, as Windows Search does. Returns `true` when the user
/// picked a command (the caller can then close its popup), `false` when the
/// menu was dismissed or could not be built.
pub fn show(hwnd: HWND, path: &str, at: POINT, location_label: &str) -> bool {
    let Some(cm) = context_menu(path) else {
        crate::log::line("shellmenu", "No context menu for this item");
        return false;
    };
    unsafe {
        let Ok(menu) = CreatePopupMenu() else {
            return false;
        };
        let file = is_file_path(path);
        if file {
            let _ = AppendMenuW(
                menu,
                MF_STRING,
                ID_LOCATION as usize,
                &HSTRING::from(location_label),
            );
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        }
        let index = GetMenuItemCount(Some(menu)).max(0) as u32;
        if cm
            .QueryContextMenu(menu, index, FIRST, LAST, CMF_NORMAL)
            .is_err()
        {
            let _ = DestroyMenu(menu);
            return false;
        }
        ACTIVE.with(|slot| *slot.borrow_mut() = Some(cm.clone()));
        let _ = SetForegroundWindow(hwnd);
        let chosen = TrackPopupMenuEx(
            menu,
            TPM_RETURNCMD.0 | TPM_RIGHTBUTTON.0,
            at.x,
            at.y,
            hwnd,
            None,
        )
        .0 as u32;
        let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
        ACTIVE.with(|slot| *slot.borrow_mut() = None);
        let ran = match chosen {
            0 => false,
            ID_LOCATION => {
                open_location(path);
                true
            }
            id if (FIRST..=LAST).contains(&id) => {
                if !invoke(&cm, hwnd, Verb::Id(id - FIRST), Some(at)) {
                    crate::log::line("shellmenu", "Windows rejected the menu command");
                }
                true
            }
            _ => false,
        };
        let _ = DestroyMenu(menu);
        ran
    }
}

/// Forward owner-drawn menu messages (WM_INITMENUPOPUP, WM_DRAWITEM,
/// WM_MEASUREITEM, WM_MENUCHAR) while a menu from [`show`] is open.
pub fn handle_menu_msg(msg: u32, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
    let cm = ACTIVE.with(|slot| slot.borrow().clone())?;
    unsafe {
        if let Ok(cm3) = cm.cast::<IContextMenu3>() {
            let mut result = LRESULT(0);
            if cm3
                .HandleMenuMsg2(msg, wp, lp, Some(&mut result as *mut LRESULT))
                .is_ok()
            {
                return Some(result);
            }
        }
        if let Ok(cm2) = cm.cast::<IContextMenu2>() {
            if cm2.HandleMenuMsg(msg, wp, lp).is_ok() {
                return Some(LRESULT(0));
            }
        }
    }
    None
}

/// Opens File Explorer with `path` selected.
pub fn open_location(path: &str) {
    crate::launch::run("explorer.exe", &format!("/select,\"{path}\""));
}

/// Starts `path` elevated (UAC prompt), like Ctrl+Shift+Enter in Start.
/// Uses the item's own "runas" verb first (works for desktop apps listed in
/// `shell:AppsFolder`), then falls back to ShellExecute's "runas".
pub fn run_as_admin(hwnd: HWND, path: &str) {
    let via_menu = context_menu(path).is_some_and(|cm| unsafe {
        let Ok(menu) = CreatePopupMenu() else {
            return false;
        };
        // Verbs can only be invoked once the menu has been populated.
        let ok = cm
            .QueryContextMenu(menu, 0, FIRST, LAST, CMF_NORMAL)
            .is_ok()
            && invoke(&cm, hwnd, Verb::Name("runas"), None);
        let _ = DestroyMenu(menu);
        ok
    });
    if via_menu {
        crate::log::line("shellmenu", "Started as administrator");
    } else {
        crate::launch::open_elevated(path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_file_system_paths_only() {
        assert!(is_file_path(r"C:\Windows\System32\cmd.exe"));
        assert!(is_file_path("D:/AzrTheme/notes.txt"));
        assert!(is_file_path(r"\\server\share\file.docx"));
        assert!(!is_file_path(
            r"shell:AppsFolder\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"
        ));
        assert!(!is_file_path("https://example.com"));
        assert!(!is_file_path("C:"));
    }
}
