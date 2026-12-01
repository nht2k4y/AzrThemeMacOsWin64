use windows::Win32::Foundation::HWND;
use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::Com::StructuredStorage::{PropVariantClear, PropVariantToStringAlloc};
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};

pub fn aumid(hwnd: isize) -> Option<String> {
    unsafe {
        let store: IPropertyStore = SHGetPropertyStoreForWindow(HWND(hwnd as *mut _)).ok()?;
        let mut pv = store.GetValue(&PKEY_AppUserModel_ID).ok()?;
        let s = PropVariantToStringAlloc(&pv).ok().and_then(|p| {
            let text = p.to_string().ok();
            CoTaskMemFree(Some(p.0 as *const _));
            text
        });
        let _ = PropVariantClear(&mut pv);
        s.filter(|t| !t.is_empty())
    }
}

pub fn shell_path(aumid: &str) -> String {
    format!("shell:AppsFolder\\{aumid}")
}

/// Chromium-based browsers give each installed web app (PWA) an
/// AppUserModelID containing `_crx_`, e.g. `Chrome._crx_abcdef...`.
/// Normal browser windows don't, so only web apps are split out.
pub fn is_web_app(aumid: &str) -> bool {
    aumid.contains("._crx_")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_only_chromium_web_apps() {
        assert!(is_web_app("Chrome._crx_bgkodfmeijboinjdegggmkbkjfiagaan"));
        assert!(is_web_app("MSEdge._crx_ckgfbhpbhnmbkhgdghpjeifeaaddjhnh"));
        assert!(is_web_app("Chrome._crx_abc.UserData.Profile1"));
        assert!(!is_web_app("Chrome"));
        assert!(!is_web_app("MSEdge"));
        assert!(!is_web_app("Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"));
    }
}
