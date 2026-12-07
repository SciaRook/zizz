use super::*;

fn brussels(text: &str) -> ZonedDateTime {
    format!("{text}[Europe/Brussels]").parse().unwrap()
}

fn time(text: &str) -> civil::Time {
    text.parse().unwrap()
}

fn dt(text: &str) -> civil::DateTime {
    text.parse().unwrap()
}

#[test]
fn until_clock_time_cases() {
    let cases = [
        // Basic and day rollover
        (brussels("2026-12-07T10:00"), "14:30", 4 * 3600 + 30 * 60),
        (brussels("2026-12-07T15:00"), "14:30", 23 * 3600 + 30 * 60),
        (brussels("2026-12-07T14:30"), "14:30", 24 * 3600),
        // DST forward and backward adjustments
        (brussels("2026-03-28T15:00"), "14:30", 22 * 3600 + 30 * 60),
        (brussels("2026-10-24T15:00"), "14:30", 24 * 3600 + 30 * 60),
        // DST fold edge cases
        (brussels("2026-10-25T01:50+02:00"), "02:30", 40 * 60), // before both passes
        (brussels("2026-10-25T02:45+02:00"), "02:30", 45 * 60), // first pass after target
        (brussels("2026-10-25T02:15+01:00"), "02:30", 15 * 60), // second pass before target
        (
            brussels("2026-10-25T02:45+01:00"),
            "02:30",
            23 * 3600 + 45 * 60,
        ), // after both passes
        (brussels("2026-10-25T02:30+02:00"), "02:30", 3600),    // precisely first pass
        // DST gap edge case
        (brussels("2026-03-29T01:50+01:00"), "02:30", 40 * 60), // wakes at 03:30
        // Because Lord Howe Island wants to be sooooo special zizz has to test this edge case too
        (
            "2027-04-04T01:50+11:00[Australia/Lord_Howe]"
                .parse()
                .unwrap(),
            "01:45",
            25 * 60,
        ),
    ];

    for (now, target, expected_secs) in cases {
        assert_eq!(
            until_clock_time(&now, time(target)).unwrap(),
            Duration::from_secs(expected_secs),
            "failed for now={now}, target={target}"
        );
    }
}

#[test]
fn clock_times_that_parse() {
    let cases = [
        ("14:30", "14:30"),
        ("9:05", "09:05"),
        ("0:00", "00:00"),
        ("00:00", "00:00"),
        ("0:00:00", "00:00:00"),
        ("23:59", "23:59"),
        ("14:30:00", "14:30:00"),
        ("14:13:15", "14:13:15"),
        ("9:05:59", "09:05:59"),
        ("23:59:59", "23:59:59"),
        (" 14:30 ", "14:30"),
    ];

    for (input, expected) in cases {
        assert_eq!(
            parse_clock_time(input),
            Some(time(expected)),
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
fn date_times_that_parse() {
    let cases = [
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
        (
            " 2026-12-24T8:00 ",
            civil::date(2026, 12, 24).at(8, 0, 0, 0),
        ),
    ];

    for (input, expected) in cases {
        assert_eq!(parse_date_time(input), Some(expected), "input: {input:?}");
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
        "2100-02-29T08:00",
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
fn until_date_time_cases() {
    let now = brussels("2026-12-07T10:00");
    let cases = [
        (
            "2026-12-24T08:00",
            Some(Duration::from_secs((16 * 24 + 22) * 3600)),
        ), // future
        ("2026-12-07T09:00", None), // past
        ("2026-12-07T10:00", None), // now
    ];

    for (target, expected) in cases {
        assert_eq!(
            until_date_time(&now, dt(target)).unwrap(),
            expected,
            "failed for target={target}"
        );
    }

    let gap_now = brussels("2026-03-29T01:50+01:00");
    let gap_cases = [
        // Exact start of skipped hour (02:00 -> resolves to 03:00+02:00, 10 mins from 01:50+01:00)
        ("2026-03-29T02:00", Some(Duration::from_secs(10 * 60))),
        // Middle of skipped hour (02:30 -> resolves to 03:30+02:00, 40 mins from 01:50+01:00)
        ("2026-03-29T02:30", Some(Duration::from_secs(40 * 60))),
        // End of skipped hour (02:59 -> resolves to 03:59+02:00, 69 mins from 01:50+01:00)
        ("2026-03-29T02:59", Some(Duration::from_secs(69 * 60))),
        // Multi=day span crossing the spring-forward transition (47 hours)
        ("2026-03-31T01:50", Some(Duration::from_secs(47 * 3600))),
    ];

    for (target, expected) in gap_cases {
        assert_eq!(
            until_date_time(&gap_now, dt(target)).unwrap(),
            expected,
            "failed for target={target}"
        );
    }

    // 2026-10-25T02:30 resolves to the first occurrence (+02:00), 40 mins from 01:50+02:00
    let fold_now = brussels("2026-10-25T01:50+02:00");
    assert_eq!(
        until_date_time(&fold_now, dt("2026-10-25T02:30")).unwrap(),
        Some(Duration::from_secs(40 * 60))
    );
}
