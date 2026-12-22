//! Enabling ANSI virtual terminal escape sequence processing across platforms.

/// RAII guard that keeps virtual terminal ANSI escape processing enabled while alive.
pub struct VirtualTerminal {
    #[cfg(windows)]
    restore: Option<(std::os::windows::io::RawHandle, u32)>,
}

/// Whether the user asked for plain output by setting `NO_COLOR` to anything but empty.
pub fn no_color() -> bool {
    no_color_value(std::env::var_os("NO_COLOR"))
}

/// Enables ANSI virtual terminal escape sequence processing on `stderr`.
///
/// Returns `Some(VirtualTerminal)` if escape sequences can be used (which restores
/// the previous console mode when dropped), or `None` if `stderr` is redirected
/// or the console mode could not be updated.
#[cfg(windows)]
#[must_use = "dropping the result at once switches escape sequences off again"]
pub fn enable_virtual_terminal() -> Option<VirtualTerminal> {
    use std::io;
    use std::os::windows::io::AsRawHandle;

    enable_vt(io::stderr().as_raw_handle())
}

/// Enables ANSI virtual terminal escape sequence processing on `stderr`.
///
/// On non-Windows platforms, terminals support ANSI escape sequences natively,
/// so this always returns `Some`.
#[cfg(not(windows))]
#[must_use = "dropping the result at once switches escape sequences off again"]
pub fn enable_virtual_terminal() -> Option<VirtualTerminal> {
    Some(VirtualTerminal {})
}

#[cfg(windows)]
fn enable_vt(handle: std::os::windows::io::RawHandle) -> Option<VirtualTerminal> {
    use windows_sys::Win32::System::Console::{
        ENABLE_VIRTUAL_TERMINAL_PROCESSING, GetConsoleMode, SetConsoleMode,
    };

    let mut mode = 0;

    // SAFETY: `mode` is a live local the function may write a `u32` into.
    // The handle is only looked up by Windows, which fails cleanly for any
    // value that isn't an open console handle.
    if unsafe { GetConsoleMode(handle, &mut mode) } == 0 {
        return None;
    }

    if mode & ENABLE_VIRTUAL_TERMINAL_PROCESSING != 0 {
        return Some(VirtualTerminal { restore: None });
    }

    // SAFETY: same handle, this call only reads its arguments.
    if unsafe { SetConsoleMode(handle, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING) } == 0 {
        return None;
    }

    Some(VirtualTerminal {
        restore: Some((handle, mode)),
    })
}

#[cfg(windows)]
impl Drop for VirtualTerminal {
    fn drop(&mut self) {
        use windows_sys::Win32::System::Console::SetConsoleMode;

        if let Some((handle, mode)) = self.restore {
            // SAFETY: `handle` is the `stderr` console handle validated in `enable_vt`
            // (which remains open for the life of the process), and `mode` is the exact
            // mode flags returned by `GetConsoleMode`.
            unsafe { SetConsoleMode(handle, mode) };
        }
    }
}

fn no_color_value(value: Option<std::ffi::OsString>) -> bool {
    value.is_some_and(|val| !val.is_empty())
}

/// How many columns wide the terminal behind `stderr` is, or `None` if
/// `stderr` isn't a terminal or the terminal doesn't say.
pub fn terminal_width() -> Option<usize> {
    width_of(&std::io::stderr())
}

#[cfg(windows)]
fn width_of(stream: &impl std::os::windows::io::AsRawHandle) -> Option<usize> {
    use windows_sys::Win32::System::Console::{
        CONSOLE_SCREEN_BUFFER_INFO, GetConsoleScreenBufferInfo,
    };

    let mut info = CONSOLE_SCREEN_BUFFER_INFO::default();

    // SAFETY: `info` is a live local that `GetConsoleScreenBufferInfo` writes a
    // `CONSOLE_SCREEN_BUFFER_INFO` into. Windows validates the handle and returns 0
    // if it is not an open console screen buffer handle.
    if unsafe { GetConsoleScreenBufferInfo(stream.as_raw_handle(), &mut info) } == 0 {
        return None;
    }

    // The visible window
    let window = info.srWindow;
    let columns = i32::from(window.Right) - i32::from(window.Left) + 1;
    usize::try_from(columns).ok().filter(|&columns| columns > 0)
}

#[cfg(unix)]
fn width_of(stream: &impl std::os::fd::AsRawFd) -> Option<usize> {
    let mut size = libc::winsize {
        ws_row: 0,
        ws_col: 0,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };

    // SAFETY: `size` is a live local that `TIOCGWINSZ` writes a `libc::winsize` into.
    // The kernel validates the file descriptor and returns -1 (setting `errno`) if
    // it is not an open terminal.
    if unsafe { libc::ioctl(stream.as_raw_fd(), libc::TIOCGWINSZ, &mut size) } != 0 {
        return None;
    }

    Some(usize::from(size.ws_col)).filter(|&columns| columns > 0)
}

#[cfg(not(any(windows, unix)))]
fn width_of<T>(_stream: &T) -> Option<usize> {
    None
}

#[cfg(test)]
mod tests;
