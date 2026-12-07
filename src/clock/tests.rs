use super::*;

fn brussels(text: &str) -> ZonedDateTime {
    format!("{text}[Europe/Brussels]").parse().unwrap()
}

fn time(text: &str) -> civil::Time {
    text.parse().unwrap()
}

#[test]
fn wait_from_10_until_14_30_7_dec_2026() {
    let now = brussels("2026-12-07T10:00");
    assert_eq!(
        until_clock_time(&now, time("14:30")).unwrap(),
        Duration::from_secs(4 * 3600 + 30 * 60)
    )
}

#[test]
fn wait_from_15_until_14_30_7_dec_2026() {
    let now = brussels("2026-12-07T15:00");
    assert_eq!(
        until_clock_time(&now, time("14:30")).unwrap(),
        Duration::from_secs(23 * 3600 + 30 * 60)
    )
}

#[test]
fn wait_from_14_30_until_14_30_7_dec_2026() {
    let now = brussels("2026-12-07T14:30");
    assert_eq!(
        until_clock_time(&now, time("14:30")).unwrap(),
        Duration::from_secs(24 * 3600)
    )
}

#[test]
fn wait_from_15_until_14_30_dst_forward_adjustment() {
    let now = brussels("2026-03-28T15:00");
    assert_eq!(
        until_clock_time(&now, time("14:30")).unwrap(),
        Duration::from_secs(22 * 3600 + 30 * 60)
    )
}

#[test]
fn wait_from_15_until_14_30_dst_backward_adjustment() {
    let now = brussels("2026-10-24T15:00");
    assert_eq!(
        until_clock_time(&now, time("14:30")).unwrap(),
        Duration::from_secs(24 * 3600 + 30 * 60)
    )
}

#[test]
fn clock_times_that_parse() {
    for input in [
        ["14:30", "14:30"],
        ["9:05", "09:05"],
        ["00:00", "00:00"],
        ["23:59", "23:59"],
        ["14:30:00", "14:30:00"],
        ["14:13:15", "14:13:15"],
        ["9:05:59", "09:05:59"],
        ["23:59:59", "23:59:59"],
    ] {
        assert_eq!(
            parse_clock_time(input[0]),
            Some(time(input[1])),
            "input: {input:?}"
        );
    }
}

#[test]
fn clock_times_that_do_not_parse() {
    for input in [
        "24:00",
        "14:60",
        "14:5",
        "1430",
        "014:50",
        "23:200",
        "14:005",
        ":",
        "+10:00",
        "+1:30",
        "1:+3",
        "-0:30",
        "14:30:60",
        "14:30:100",
        "14::15",
        "14:30:+15",
        "14:30:-15",
        "14:30:5",
        "14:30:005",
        "14:30:",
        "14:30:15:00",
        "",
        "\u{0665}:30",
    ] {
        assert_eq!(parse_clock_time(input), None, "input: {input:?}");
    }
}

#[test]
fn fold_from_before_both_passes() {
    let now = brussels("2026-10-25T01:50+02:00");
    assert_eq!(
        until_clock_time(&now, time("02:30")).unwrap(),
        Duration::from_secs(40 * 60)
    );
}

#[test]
fn fold_from_first_pass_after_target_time() {
    let now = brussels("2026-10-25T02:45+02:00");
    assert_eq!(
        until_clock_time(&now, time("02:30")).unwrap(),
        Duration::from_secs(45 * 60)
    );
}

#[test]
fn fold_from_second_pass_before_target_time() {
    let now = brussels("2026-10-25T02:15+01:00");
    assert_eq!(
        until_clock_time(&now, time("02:30")).unwrap(),
        Duration::from_secs(15 * 60)
    );
}

#[test]
fn fold_from_after_both_passes() {
    let now = brussels("2026-10-25T02:45+01:00");
    assert_eq!(
        until_clock_time(&now, time("02:30")).unwrap(),
        Duration::from_secs(23 * 3600 + 45 * 60)
    );
}

#[test]
fn fold_from_precisely_first_pass() {
    let now = brussels("2026-10-25T02:30+02:00");
    assert_eq!(
        until_clock_time(&now, time("02:30")).unwrap(),
        Duration::from_secs(3600)
    );
}

#[test]
fn gap_before_jump_wakes_at_03_30() {
    let now = brussels("2026-03-29T01:50+01:00");
    assert_eq!(
        until_clock_time(&now, time("02:30")).unwrap(),
        Duration::from_secs(40 * 60)
    );
}

// Because Lord Howe Island wants to be sooooo special zizz has to test this edge case too
#[test]
fn fold_30_min_lord_howe_timezone() {
    let now = "2027-04-04T01:50+11:00[Australia/Lord_Howe]"
        .parse()
        .unwrap();
    assert_eq!(
        until_clock_time(&now, time("01:45")).unwrap(),
        Duration::from_secs(25 * 60)
    );
}

#[test]
fn date_times_that_parse() {
    for input in [
        ("2026-12-24T08:00", civil::date(2026, 12, 24).at(8, 0, 0, 0)),
        ("2026-12-24T8:00", civil::date(2026, 12, 24).at(8, 0, 0, 0)),
        (
            "2026-12-24T08:30",
            civil::date(2026, 12, 24).at(8, 30, 0, 0),
        ),
        (
            "2026-12-24T08:30:15",
            civil::date(2026, 12, 24).at(8, 30, 15, 0),
        ),
        ("2028-02-29T08:00", civil::date(2028, 2, 29).at(8, 0, 0, 0)),
    ] {
        assert_eq!(parse_date_time(input.0), Some(input.1), "input: {input:?}");
    }
}

#[test]
fn date_times_that_do_not_parse() {
    for input in [
        "2026-12-2408:00",
        "2026-12-24 08:00",
        "2026-12-24t08:00",
        "2026-12-24TT08:00",
        "20262-12-24T08:00",
        "226-12-24T08:00",
        "26-12-24T08:00",
        "6-12-24T08:00",
        "0-12-24T08:00",
        "2026-1-24T08:00",
        "2026-13-24T08:00",
        "2026-00-24T08:00",
        "2026-12-4T08:00",
        "2026-12-32T08:00",
        "2026-12-00T08:00",
        "+2026-12-24T08:00",
        "2026-+12-24T08:00",
        "2026-12-+24T08:00",
        "2026-12s24T08:00",
        "2026-02-29T08:00",
        "2026-12-24T",
        "2026-12-24T24:00",
        "2026-12-24T08:00+01:00",
        "2026-12-24T08:00Z",
        "2026-12-24T25:00",
        "2026-12-24T08:60",
        "2026-12-24T-08:00",
        "2026-12-24T+08:00",
        "02026-12-24T08:00",
        "2026-012-24T08:00",
        "2026-12-024T08:00",
    ] {
        assert_eq!(parse_date_time(input), None, "input: {input:?}");
    }
}

#[test]
fn until_future_date_time() {
    let now = brussels("2026-12-07T10:00");
    assert_eq!(
        until_date_time(&now, civil::date(2026, 12, 24).at(8, 0, 0, 0)).unwrap(),
        Some(Duration::from_secs((16 * 24 + 22) * 3600))
    );
}

#[test]
fn until_past_date_time() {
    let now = brussels("2026-12-07T10:00");
    assert_eq!(
        until_date_time(&now, civil::date(2026, 12, 7).at(9, 0, 0, 0)).unwrap(),
        None
    );
}

#[test]
fn until_now_date_time() {
    let now = brussels("2026-12-07T10:00");
    assert_eq!(
        until_date_time(&now, civil::date(2026, 12, 7).at(10, 0, 0, 0)).unwrap(),
        None
    );
}
