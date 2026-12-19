//! Enabling ANSI virtual terminal escape sequence processing across platforms.

/// Whether the user asked for plain output by setting `NO_COLOR` to anything but empty.
pub fn no_color() -> bool {
    no_color_value(std::env::var_os("NO_COLOR"))
}

/// Enables ANSI virtual terminal escape sequence processing on `stderr`.
///
/// Returns `true` if escape sequences can be used (or on non-Windows platforms
/// where terminals support them natively), and `false` if `stderr` is redirected
/// or the console mode could not be updated.
#[cfg(windows)]
pub fn enable_virtual_terminal() -> bool {
    use std::io;
    use std::os::windows::io::AsRawHandle;

    enable_vt(io::stderr().as_raw_handle())
}

/// Enables ANSI virtual terminal escape sequence processing on `stderr`.
///
/// On non-Windows platforms, terminals support ANSI escape sequences natively,
/// so this always returns `true`.
#[cfg(not(windows))]
pub fn enable_virtual_terminal() -> bool {
    true
}

#[cfg(windows)]
fn enable_vt(handle: std::os::windows::io::RawHandle) -> bool {
    use windows_sys::Win32::System::Console::{
        ENABLE_VIRTUAL_TERMINAL_PROCESSING, GetConsoleMode, SetConsoleMode,
    };

    let mut mode = 0;

    // SAFETY: `mode` is a live local the function may write a `u32` into.
    // The handle is only looked up by Windows, which fails cleanly for any
    // value that isn't an open console handle.
    if unsafe { GetConsoleMode(handle, &mut mode) } == 0 {
        return false;
    }

    if mode & ENABLE_VIRTUAL_TERMINAL_PROCESSING != 0 {
        return true;
    }

    // SAFETY: same handle, this call only reads its arguments.
    unsafe { SetConsoleMode(handle, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING) != 0 }
}

fn no_color_value(value: Option<std::ffi::OsString>) -> bool {
    value.is_some_and(|val| !val.is_empty())
}

#[cfg(test)]
mod tests;
