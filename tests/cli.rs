use std::process::{Command, Output};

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
fn running_5_m_exits_with_0() {
    let output = zizz(&["5m"]);
    assert_eq!(output.status.code(), Some(0));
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
