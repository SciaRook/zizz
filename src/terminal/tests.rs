use super::*;

#[cfg(windows)]
#[test]
fn a_file_is_not_a_console() {
    use std::fs::File;
    use std::os::windows::io::AsRawHandle;

    let file = File::open(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();
    assert!(!enable_vt(file.as_raw_handle()));
}

#[cfg(windows)]
#[test]
fn null_handle_returns_false() {
    assert!(!enable_vt(std::ptr::null_mut()));
}

#[cfg(not(windows))]
#[test]
fn a_non_windows_terminal_returns_virtual_terminal() {
    assert!(enable_virtual_terminal());
}
