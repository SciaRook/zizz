use std::process::{Command, Output};
use std::time::{Duration, Instant};

/// Runs the zizz binary that cargo built for this test run
fn zizz(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_zizz"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn invalid_duration_exits_with_2() {
    let output = zizz(&["5x"]);
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn no_arguments_exits_with_2() {
    let output = zizz(&[]);
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn running_0_dot_2_s_sleeps() {
    let start = Instant::now();
    let output = zizz(&["0.2s"]);
    let elapsed = start.elapsed();
    assert!(elapsed >= Duration::from_millis(200));
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn dry_running_5_m_exits_with_0() {
    let output = zizz(&["--dry-run", "5m"]);
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn dry_running_5_m_prints_sleep_description() {
    let output = zizz(&["--dry-run", "5m"]);
    let stdout_str = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout_str, "would sleep for 300s\n");
}

#[test]
fn running_5_x_writes_unknown_unit_error_message() {
    let output = zizz(&["5x"]);
    let stderr_str = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        stderr_str,
        "zizz: invalid duration \"5x\": unknown unit \"x\", expected s, m, h or d\n"
    );
}

#[test]
fn dry_running_14_colon_30_prints_until_description() {
    let output = zizz(&["--dry-run", "14:30"]);
    let stdout_str = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout_str, "would sleep until 14:30:00\n");
}

#[test]
fn running_25_colon_00_writes_invalid_clock_time_error_message() {
    let output = zizz(&["25:00"]);
    let stderr_str = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        stderr_str,
        "zizz: invalid clock time \"25:00\", expected H:MM or H:MM:SS\n"
    );
}

#[test]
fn running_passed_date_time_exits_with_1() {
    let output = zizz(&["2026-01-01T08:00"]);
    let stderr_str = String::from_utf8_lossy(&output.stderr);
    assert_eq!(stderr_str, "zizz: 2026-01-01T08:00:00 has already passed\n");
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn running_date_time_too_far_into_the_future_prints_error() {
    let output = zizz(&["9999-12-31T23:59"]);
    let stderr_str = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        stderr_str,
        "zizz: 9999-12-31T23:59:00 is too far in the future\n"
    );
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn running_version_prints_version_text() {
    let output = zizz(&["--version"]);
    let stdout_str = String::from_utf8_lossy(&output.stdout);
    assert_eq!(
        stdout_str,
        concat!("zizz ", env!("CARGO_PKG_VERSION"), "\n")
    );
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn running_help_contains_help_text() {
    let output = zizz(&["--help"]);
    let stdout_str = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout_str.contains("Usage: zizz [OPTIONS] <WAIT>"),
        "{stdout_str}"
    );
    assert!(stdout_str.contains("-n, --dry-run"), "{stdout_str}");
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn running_zizz_with_no_args_writes_error() {
    let output = zizz(&[]);
    let stderr_str = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr_str.starts_with("error: the following required arguments were not provided:"),
        "{stderr_str}"
    );
}
