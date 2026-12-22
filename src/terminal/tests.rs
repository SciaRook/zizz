use super::*;

#[test]
fn no_color_values() {
    assert!(!no_color_value(None));
    assert!(!no_color_value(Some("".into())));
    assert!(no_color_value(Some("1".into())));
    assert!(no_color_value(Some("0".into())));
}

#[cfg(windows)]
#[test]
fn a_file_is_not_a_console() {
    use std::fs::File;
    use std::os::windows::io::AsRawHandle;

    let file = File::open("Cargo.toml").unwrap();
    assert!(enable_vt(file.as_raw_handle()).is_none());
}

#[cfg(windows)]
#[test]
fn null_handle_returns_false() {
    assert!(enable_vt(std::ptr::null_mut()).is_none());
}

#[cfg(not(windows))]
#[test]
fn a_non_windows_terminal_returns_virtual_terminal() {
    assert!(enable_virtual_terminal().is_some());
}

#[test]
fn a_file_has_no_width() {
    let file = std::fs::File::open("Cargo.toml").unwrap();
    assert_eq!(width_of(&file), None);
}
