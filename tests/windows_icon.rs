#![cfg(windows)]

use std::{ffi::OsStr, os::windows::ffi::OsStrExt, ptr};
use windows_sys::Win32::UI::{Shell::ExtractIconExW, WindowsAndMessaging::DestroyIcon};

#[test]
fn windows_can_extract_large_and_small_icons_from_the_packaged_exe() {
    // Inspect the actual app. Its title bar can show a logo even when the EXE has none.
    let path: Vec<u16> = OsStr::new(env!("CARGO_BIN_EXE_orbita-terminal"))
        .encode_wide()
        .chain([0])
        .collect();
    let (mut large, mut small) = (ptr::null_mut(), ptr::null_mut());
    unsafe {
        ExtractIconExW(path.as_ptr(), 0, &mut large, &mut small, 1);
        for icon in [large, small] {
            if !icon.is_null() {
                DestroyIcon(icon);
            }
        }
    }
    assert!(!large.is_null(), "missing large Windows icon");
    assert!(!small.is_null(), "missing small Windows icon");
}
