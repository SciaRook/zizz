use std::process::Command;
use std::time::{Duration, Instant};

/// Runs the zizz binary and returns (exit_code, stdout, stderr)
fn run(args: &[&str]) -> (Option<i32>, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_zizz"))
        .args(args)
        .output()
        .unwrap();

    (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

#[test]
fn piped_stderr_gets_no_countdown() {
    let (code, stdout, stderr) = run(&["0.2s"]);
    assert_eq!(code, Some(0));
    assert_eq!(stdout, "");
    assert_eq!(stderr, "");
}

#[test]
fn cli_exact_outputs_and_exit_codes() {
    let cases = [
        // Dry runs
        (&["--dry-run", "5m"][..], 0, "would sleep for 300s\n", ""),
        (
            &["--dry-run", "14:30"],
            0,
            "would sleep until 14:30:00\n",
            "",
        ),
        (
            &["--version"],
            0,
            concat!("zizz ", env!("CARGO_PKG_VERSION"), "\n"),
            "",
        ),
        // Runtime failures (exit code 1)
        (
            &["2026-01-01T08:00"],
            1,
            "",
            "zizz: 2026-01-01T08:00:00 has already passed\n",
        ),
        (
            &["9999-12-31T23:59"],
            1,
            "",
            "zizz: 9999-12-31T23:59:00 is too far in the future\n",
        ),
        // Validation errors (exit code 2)
        (
            &["5x"],
            2,
            "",
            "zizz: invalid duration \"5x\": unknown unit \"x\", expected s, m, h or d\n",
        ),
        (
            &["25:00"],
            2,
            "",
            "zizz: invalid clock time \"25:00\", expected H:MM or H:MM:SS\n",
        ),
        (
            &["2026-13-24T08:00"],
            2,
            "",
            "zizz: invalid date and time \"2026-13-24T08:00\", expected YYYY-MM-DDTH:MM or YYYY-MM-DDTH:MM:SS\n",
        ),
        (
            &["2026-12-24t08:00"],
            2,
            "",
            "zizz: invalid date and time \"2026-12-24t08:00\", expected YYYY-MM-DDTH:MM or YYYY-MM-DDTH:MM:SS\n",
        ),
    ];

    for (args, expected_code, expected_out, expected_err) in cases {
        let (code, stdout, stderr) = run(args);
        assert_eq!(code, Some(expected_code), "args: {args:?}");
        assert_eq!(stdout, expected_out, "args: {args:?}");
        assert_eq!(stderr, expected_err, "args: {args:?}");
    }
}

#[test]
fn cli_clap_messages() {
    let (code, stdout, _) = run(&["--help"]);
    assert_eq!(code, Some(0));
    assert!(stdout.contains("Usage: zizz [OPTIONS] <WAIT>"), "{stdout}");
    assert!(stdout.contains("-n, --dry-run"), "{stdout}");

    let (code, _, stderr) = run(&[]);
    assert_eq!(code, Some(2));
    assert!(
        stderr.starts_with("error: the following required arguments were not provided:"),
        "{stderr}"
    );
}

#[test]
fn running_0_dot_2_s_sleeps() {
    let start = Instant::now();
    let (code, _, _) = run(&["0.2s"]);
    assert!(start.elapsed() >= Duration::from_millis(200));
    assert_eq!(code, Some(0));
}
