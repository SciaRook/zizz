use super::animation::{bar, battery, bounce, row, spinner_frame, stage, wave};
use super::*;
use std::cell::Cell;

#[derive(Default)]
struct Recorder {
    total: Option<Duration>,
    ticks: Vec<Duration>,
    finished: bool,
}

impl Output for Recorder {
    fn start(&mut self, total: Duration) {
        self.total = Some(total);
    }
    fn tick(&mut self, remaining: Duration) {
        self.ticks.push(remaining);
    }

    fn finish(&mut self) {
        self.finished = true;
    }
}

fn run_sleep(wait: Duration) -> (Recorder, Duration) {
    let start = Instant::now();
    let mut recorder = Recorder::default();
    sleep_until(start + wait, Duration::from_millis(50), &mut recorder);
    (recorder, start.elapsed())
}

fn drawn(countdown: &Countdown<Vec<u8>>) -> &str {
    std::str::from_utf8(&countdown.out).unwrap()
}

#[test]
fn sleep_until_passed_deadline_finishes_without_ticks() {
    let (recorder, _) = run_sleep(Duration::ZERO);
    assert!(recorder.ticks.is_empty());
    assert!(recorder.finished);
}

#[test]
fn sleep_until_ticks_with_time_left_then_finishes() {
    let wait = Duration::from_millis(100);
    let (recorder, _) = run_sleep(wait);

    assert!(!recorder.ticks.is_empty());
    assert!(recorder.ticks.iter().all(|&rem| rem <= wait));
    assert!(recorder.finished);
}

#[test]
fn sleep_until_counts_down_for_full_duration() {
    let wait = Duration::from_millis(200);
    let (recorder, elapsed) = run_sleep(wait);

    assert!(elapsed >= wait);
    assert!(
        recorder.ticks.len() >= 2,
        "expected multiple ticks, got {:?}",
        recorder.ticks
    );
    assert!(recorder.ticks.windows(2).all(|pair| pair[0] > pair[1]));
    assert!(recorder.finished);
}

#[test]
fn largest_duration_deadline_fits_in_instant() {
    let largest = Duration::from_nanos(u64::MAX);
    assert!(Instant::now().checked_add(largest).is_some());
}

#[test]
fn countdown_text_cases() {
    let cases = [
        (Duration::from_millis(4200), "5s left"), // rounds up
        (Duration::from_secs(3), "3s left"),      // whole second
        (Duration::from_nanos(1), "1s left"),     // min shows 1s
        (
            Duration::from_secs(60) + Duration::from_nanos(1),
            "61s left",
        ), // fractional rollover
        (Duration::from_secs(90), "90s left"),
        (Duration::from_secs(3661), "3661s left"),
        (Duration::from_secs(90_061), "90061s left"),
    ];

    for (duration, expected) in cases {
        assert_eq!(
            countdown_text(duration, TimeFormat::Seconds),
            expected,
            "input: {duration:?}"
        );
    }
}

#[test]
fn countdown_draws_pads_and_erases() {
    let mut countdown = Countdown::new(Vec::new(), Mode::Spaces);

    countdown.tick(Duration::from_secs(10));
    assert_eq!(drawn(&countdown), "\r10s left");

    countdown.tick(Duration::from_millis(9500));
    assert_eq!(drawn(&countdown), "\r10s left");

    countdown.tick(Duration::from_secs(9));
    assert_eq!(drawn(&countdown), "\r10s left\r9s left ");

    countdown.finish();
    assert_eq!(drawn(&countdown), "\r10s left\r9s left \r       \r");

    // Check that calling finish a second time does nothing
    countdown.finish();
    assert_eq!(drawn(&countdown), "\r10s left\r9s left \r       \r");
}

#[test]
fn ansi_countdown_erases_with_escape() {
    let mut countdown = Countdown::new(Vec::new(), Mode::Ansi);

    countdown.tick(Duration::from_secs(10));
    assert_eq!(drawn(&countdown), "\r10s left\x1b[K");

    countdown.tick(Duration::from_millis(9500));
    assert_eq!(drawn(&countdown), "\r10s left\x1b[K");

    countdown.tick(Duration::from_secs(9));
    assert_eq!(drawn(&countdown), "\r10s left\x1b[K\r9s left\x1b[K");

    countdown.finish();
    assert_eq!(drawn(&countdown), "\r10s left\x1b[K\r9s left\x1b[K\r\x1b[K");

    // Check that calling finish a second time does nothing
    countdown.finish();
    assert_eq!(drawn(&countdown), "\r10s left\x1b[K\r9s left\x1b[K\r\x1b[K");
}

#[test]
fn ansi_countdown_hides_the_cursor_until_finish() {
    let mut countdown = Countdown::new(Vec::new(), Mode::Ansi);

    countdown.start(Duration::from_secs(4));
    countdown.tick(Duration::from_secs(3));
    countdown.finish();

    assert_eq!(
        drawn(&countdown),
        "\x1b[?25l\r3s left\x1b[K\r\x1b[K\x1b[?25h"
    );
}

#[test]
fn deadline_already_passed_still_shows_the_cursor() {
    let mut countdown = Countdown::new(Vec::new(), Mode::Ansi);

    countdown.start(Duration::ZERO);
    countdown.finish();

    assert_eq!(drawn(&countdown), "\x1b[?25l\x1b[?25h");
}

#[test]
fn without_start_the_cursor_is_left_alone() {
    let mut countdown = Countdown::new(Vec::new(), Mode::Ansi);

    countdown.tick(Duration::from_secs(3));
    countdown.finish();

    assert_eq!(drawn(&countdown), "\r3s left\x1b[K\r\x1b[K");
}

#[test]
fn countdown_without_ticks_draws_nothing() {
    let mut countdown = Countdown::new(Vec::new(), Mode::Spaces);

    countdown.finish();
    assert_eq!(drawn(&countdown), "");
}

#[test]
fn styled_countdown_is_bold_and_dim() {
    let mut countdown = Countdown::new(Vec::new(), Mode::Styled);

    countdown.tick(Duration::from_secs(10));
    countdown.finish();

    assert_eq!(
        drawn(&countdown),
        "\r\u{1b}[1m10s\u{1b}[22m\u{1b}[2m left\u{1b}[22m\u{1b}[K\r\u{1b}[K"
    );
}

#[test]
fn until_next_frame_cases() {
    let ms = Duration::from_millis;

    let cases = [
        (ms(120), ms(50), ms(20)),
        (ms(100), ms(50), ms(50)),
        (ms(30), ms(50), ms(30)),
        (ms(9_001), ms(50), ms(1)),
        (ms(120), Duration::ZERO, ms(120)),
    ];

    for (remaining, frame, expected) in cases {
        assert_eq!(
            until_next_frame(remaining, frame),
            expected,
            "remaining: {remaining:?}, frame: {frame:?}"
        );
    }
}

#[test]
fn start_gets_the_entire_wait() {
    let wait = Duration::from_millis(100);
    let (recorder, _) = run_sleep(wait);
    assert!(recorder.total.is_some_and(|total| total <= wait));
}

#[test]
fn bar_cases() {
    let s = Duration::from_secs;
    let ms = Duration::from_millis;

    let cases = [
        (s(0), s(10), 4, "    "),
        (s(5), s(10), 4, "██  "),
        (s(10), s(10), 4, "████"),
        (ms(312), s(10), 4, "    "),
        (ms(313), s(10), 4, "▏   "),
        (ms(3_750), s(10), 4, "█▌  "),
        (s(11), s(10), 4, "████"),
        (s(0), s(0), 4, "████"),
    ];

    for (elapsed, total, width, expected) in cases {
        assert_eq!(
            bar(elapsed, total, width),
            expected,
            "{elapsed:?} of {total:?}"
        )
    }
}

#[test]
fn ascii_bar_cases() {
    let s = Duration::from_secs;
    let ms = Duration::from_millis;

    let cases = [
        (s(0), s(4), 4, "...."),
        (ms(999), s(4), 4, "...."),
        (s(1), s(4), 4, "#..."),
        (ms(3_999), s(4), 4, "###."),
        (s(4), s(4), 4, "####"),
        (s(5), s(4), 4, "####"),
        (s(0), s(0), 4, "####"),
    ];

    for (elapsed, total, width, expected) in cases {
        assert_eq!(
            row(elapsed, total, width, '#', '.'),
            expected,
            "{elapsed:?} of {total:?}"
        );
    }
}

#[test]
fn ansi_countdown_with_bar_draws_bar_then_text() {
    let mut countdown = Countdown::new(Vec::new(), Mode::Ansi).with_bar(4);

    countdown.start(Duration::from_secs(4));
    countdown.tick(Duration::from_secs(3));

    assert_eq!(drawn(&countdown), "\x1b[?25l\r█    3s left\x1b[K");
}

#[test]
fn spaces_countdown_with_bar_draws_bar_then_text() {
    let mut countdown = Countdown::new(Vec::new(), Mode::Spaces).with_bar(4);

    countdown.start(Duration::from_secs(4));
    countdown.tick(Duration::from_secs(3));
    countdown.finish();

    assert_eq!(drawn(&countdown), "\r█    3s left\r            \r");
}

#[test]
fn ascii_countdown_draws_ascii_bar_and_spinner() {
    let mut bar = Countdown::new(Vec::new(), Mode::Ansi)
        .with_bar(4)
        .with_charset(Charset::Ascii);
    bar.start(Duration::from_secs(4));
    bar.tick(Duration::from_secs(3));
    assert_eq!(drawn(&bar), "\x1b[?25l\r#... 3s left\x1b[K");

    let mut spinner = Countdown::new(Vec::new(), Mode::Ansi)
        .with_spinner()
        .with_charset(Charset::Ascii);
    spinner.start(Duration::from_secs(4));
    spinner.tick(Duration::from_secs(4));
    spinner.tick(Duration::from_millis(3_920));
    assert_eq!(
        drawn(&spinner),
        "\x1b[?25l\r| 4s left\x1b[K\r/ 4s left\x1b[K"
    );
}

#[test]
fn fit_bar_cases() {
    let s = Duration::from_secs;

    let cases = [
        // Wide terminals clamp to MAX_BAR_WIDTH
        (300, s(42), Some(MAX_BAR_WIDTH)),
        (80, s(42), Some(MAX_BAR_WIDTH)),
        (80, s(3_600), Some(MAX_BAR_WIDTH)),
        // Terminals narrower than MAX_BAR_WIDTH + reserved fit available space
        (30, s(42), Some(20)),
        (30, s(3_600), Some(18)),
        (12, s(4), Some(3)),
        (10, s(4), Some(1)),
        // Too narrow for even 1 cell returns None
        (9, s(4), None),
        (0, s(4), None),
    ];

    for (columns, total, expected) in cases {
        assert_eq!(
            fit_bar(columns, total, TimeFormat::Seconds),
            expected,
            "{columns} columns, {total:?}"
        );
    }

    assert_eq!(fit_bar(30, s(3_600), TimeFormat::Human), Some(13));
}

#[test]
fn countdown_fits_the_bar_to_the_columns() {
    let mut countdown = Countdown::new(Vec::new(), Mode::Ansi)
        .with_bar(20)
        .fit_to(12);

    countdown.start(Duration::from_secs(4));
    countdown.tick(Duration::from_secs(3));

    assert_eq!(drawn(&countdown), "\x1b[?25l\r▊   3s left\x1b[K");
}

#[test]
fn too_narrow_for_a_bar_draws_only_text() {
    let mut countdown = Countdown::new(Vec::new(), Mode::Ansi)
        .with_bar(20)
        .fit_to(9);

    countdown.start(Duration::from_secs(4));
    countdown.tick(Duration::from_secs(3));

    assert_eq!(drawn(&countdown), "\x1b[?25l\r3s left\x1b[K");
}

#[test]
fn spinner_frame_cases() {
    let ms = Duration::from_millis;
    let frames = ['a', 'b', 'c'];

    let cases = [
        (ms(0), 'a'),
        (ms(79), 'a'),
        (ms(80), 'b'),
        (ms(160), 'c'),
        (ms(240), 'a'),
        (ms(1_000), 'a'),
    ];

    for (elapsed, expected) in cases {
        assert_eq!(spinner_frame(elapsed, &frames), expected, "{elapsed:?}");
    }
}

#[test]
fn countdown_with_spinner_turns_with_time() {
    let mut countdown = Countdown::new(Vec::new(), Mode::Ansi).with_spinner();

    countdown.start(Duration::from_secs(4));
    countdown.tick(Duration::from_secs(4));
    countdown.tick(Duration::from_millis(3_950));
    countdown.tick(Duration::from_millis(3_920));

    assert_eq!(
        drawn(&countdown),
        "\x1b[?25l\r⠋ 4s left\x1b[K\r⠙ 4s left\x1b[K"
    );
}

#[test]
fn countdown_without_start_takes_the_total_from_the_first_tick() {
    let mut countdown = Countdown::new(Vec::new(), Mode::Ansi).with_bar(4);

    countdown.tick(Duration::from_secs(4));
    countdown.tick(Duration::from_secs(3));

    assert_eq!(
        drawn(&countdown),
        "\r     4s left\x1b[K\r█    3s left\x1b[K"
    );
}

#[test]
fn human_and_clock_test_cases() {
    let s = Duration::from_secs;

    let cases = [
        (s(45), "45s left", "0:45 left"),
        (s(60), "1m 00s left", "1:00 left"),
        (s(90), "1m 30s left", "1:30 left"),
        (Duration::from_millis(119_001), "2m 00s left", "2:00 left"),
        (s(3_599), "59m 59s left", "59:59 left"),
        (s(3_725), "1h 02m 05s left", "1:02:05 left"),
        (s(90_061), "25h 01m 01s left", "25:01:01 left"),
    ];

    for (remaining, human, clock) in cases {
        assert_eq!(countdown_text(remaining, TimeFormat::Human), human);
        assert_eq!(countdown_text(remaining, TimeFormat::Clock), clock);
    }
}

#[test]
fn text_never_gets_wider_as_time_runs_out() {
    for format in [TimeFormat::Human, TimeFormat::Clock, TimeFormat::Seconds] {
        let mut previous = countdown_text(Duration::ZERO, format).chars().count();

        for seconds in 1..=100_000 {
            let width = countdown_text(Duration::from_secs(seconds), format)
                .chars()
                .count();
            assert!(
                width >= previous,
                "{format:?}: {seconds}s is narrower than {}s",
                seconds - 1
            );
            previous = width;
        }
    }
}

#[test]
fn styled_human_text_bolds_the_whole_time() {
    let mut countdown = Countdown::new(Vec::new(), Mode::Styled);

    countdown.tick(Duration::from_secs(90));

    assert_eq!(
        drawn(&countdown),
        "\r\u{1b}[1m1m 30s\u{1b}[22m\u{1b}[2m left\u{1b}[22m\u{1b}[K"
    );
}

#[test]
fn countdown_with_format_writes_that_format() {
    let mut countdown = Countdown::new(Vec::new(), Mode::Ansi).with_format(TimeFormat::Clock);

    countdown.tick(Duration::from_secs(90));

    assert_eq!(drawn(&countdown), "\r1:30 left\x1b[K");
}

#[test]
fn stop_message_ends_the_sleep_early() {
    let (sender, stop) = mpsc::channel();
    sender.send(()).unwrap();
    let mut recorder = Recorder::default();

    let wake = sleep_until_or_stop(
        Instant::now() + Duration::from_secs(10),
        Duration::from_millis(50),
        &mut recorder,
        &stop,
    );

    assert_eq!(wake, Wake::Stopped);
    assert!(recorder.finished);
}

#[test]
fn no_sender_left_still_sleeps_frame_by_frame() {
    let (sender, stop) = mpsc::channel::<()>();
    drop(sender);
    let mut recorder = Recorder::default();
    let wait = Duration::from_millis(200);
    let start = Instant::now();

    let wake = sleep_until_or_stop(
        start + wait,
        Duration::from_millis(50),
        &mut recorder,
        &stop,
    );

    assert_eq!(wake, Wake::Deadline);
    assert!(start.elapsed() >= wait);
    assert!(recorder.ticks.len() < 20, "{} ticks", recorder.ticks.len());
}

thread_local! {
    static WIDTH: Cell<Option<usize>> = const { Cell::new(None) };
}

fn fake_width() -> Option<usize> {
    WIDTH.get()
}

#[test]
fn narrower_terminal_clears_the_rows_the_last_frame_wrapped_into() {
    let mut countdown = Countdown::new(Vec::new(), Mode::Ansi).track_width(fake_width);

    WIDTH.set(Some(20));
    countdown.tick(Duration::from_secs(10));
    WIDTH.set(Some(4));
    countdown.tick(Duration::from_secs(9));
    countdown.tick(Duration::from_secs(8));
    countdown.finish();

    assert_eq!(
        drawn(&countdown),
        "\r10s left\x1b[K\x1b[1A\r9s left\x1b[J\x1b[1A\r8s left\x1b[J\x1b[1A\r\x1b[J"
    );
}

#[test]
fn bar_refits_when_the_terminal_grows() {
    let mut countdown = Countdown::new(Vec::new(), Mode::Ansi)
        .with_bar(20)
        .track_width(fake_width);

    WIDTH.set(Some(8));
    countdown.tick(Duration::from_secs(4));
    WIDTH.set(Some(14));
    countdown.tick(Duration::from_secs(2));

    assert_eq!(drawn(&countdown), "\r4s left\x1b[K\r██▌   2s left\x1b[K");
}

#[test]
fn zero_width_is_ignored() {
    let mut countdown = Countdown::new(Vec::new(), Mode::Ansi).track_width(fake_width);

    WIDTH.set(Some(0));
    countdown.tick(Duration::from_secs(10));
    countdown.tick(Duration::from_secs(9));

    assert_eq!(drawn(&countdown), "\r10s left\x1b[K\r9s left\x1b[K");
}

#[test]
fn deadline_inside_the_spin_window_is_waited_out() {
    let (_sender, stop) = mpsc::channel();
    let mut recorder = Recorder::default();
    let deadline = Instant::now() + Duration::from_millis(2);

    let wake = sleep_until_or_stop(deadline, Duration::from_millis(50), &mut recorder, &stop);

    assert_eq!(wake, Wake::Deadline);
    assert!(Instant::now() >= deadline);
    assert!(recorder.ticks.len() <= 1, "{} ticks", recorder.ticks.len());
}

#[test]
fn count_down_ends_when_time_left_jumps_to_zero() {
    let (_sender, stop) = mpsc::channel();
    let mut recorder = Recorder::default();
    let hour = Duration::from_secs(3_600);
    let mut answers = [hour, hour, Duration::ZERO].into_iter();

    let wake = count_down(
        || answers.next().unwrap_or_default(),
        Duration::from_millis(50),
        &mut recorder,
        &stop,
    );

    assert_eq!(wake, Wake::Deadline);
    assert_eq!(recorder.total, Some(hour));
    assert_eq!(recorder.ticks, [hour]);
    assert!(recorder.finished);
}

#[test]
fn dots_fill_up() {
    let mut dots = Countdown::new(Vec::new(), Mode::Ansi)
        .with_animation(Animation::Dots)
        .fit_to(13);
    dots.start(Duration::from_secs(4));
    dots.tick(Duration::from_secs(2));
    assert_eq!(drawn(&dots), "\x1b[?25l\r●●○○ 2s left\x1b[K");

    let mut ascii = Countdown::new(Vec::new(), Mode::Ansi)
        .with_animation(Animation::Dots)
        .with_charset(Charset::Ascii)
        .fit_to(13);
    ascii.start(Duration::from_secs(4));
    ascii.tick(Duration::from_secs(2));
    assert_eq!(drawn(&ascii), "\x1b[?25l\r**.. 2s left\x1b[K");
}

#[test]
fn with_animation_bar_matches_with_bar() {
    let mut a = Countdown::new(Vec::new(), Mode::Ansi).with_animation(Animation::Bar);
    let mut b = Countdown::new(Vec::new(), Mode::Ansi).with_bar(20);
    for countdown in [&mut a, &mut b] {
        countdown.start(Duration::from_secs(4));
        countdown.tick(Duration::from_secs(3));
    }
    assert_eq!(drawn(&a), drawn(&b));
}

#[test]
fn stage_cases() {
    let s = Duration::from_secs;
    let stages = ['a', 'b', 'c', 'd'];

    let cases = [
        (s(0), 'a'),
        (s(24), 'a'),
        (s(25), 'b'),
        (s(50), 'c'),
        (s(99), 'd'),
        (s(100), 'd'),
    ];

    for (elapsed, expected) in cases {
        assert_eq!(stage(elapsed, s(100), &stages), expected, "{elapsed:?}");
    }
}

#[test]
fn bounce_goes_there_and_back() {
    let ms = Duration::from_millis;

    let cases = [
        (ms(0), "[o  ]"),
        (ms(80), "[ o ]"),
        (ms(160), "[  o]"),
        (ms(240), "[ o ]"),
        (ms(320), "[o  ]"),
        (ms(400), "[ o ]"),
    ];

    for (elapsed, expected) in cases {
        assert_eq!(bounce(elapsed, 5, 'o'), expected, "{elapsed:?}");
    }
    assert_eq!(bounce(ms(500), 3, 'o'), "[o]");
    assert_eq!(bounce(ms(500), 2, 'o'), "o");
}

#[test]
fn pie_and_bounce_countdowns() {
    let mut pie = Countdown::new(Vec::new(), Mode::Ansi).with_animation(Animation::Pie);
    pie.start(Duration::from_secs(4));
    pie.tick(Duration::from_secs(2));
    assert_eq!(drawn(&pie), "\x1b[?25l\r◑ 2s left\x1b[K");

    let mut ascii_pie = Countdown::new(Vec::new(), Mode::Ansi)
        .with_animation(Animation::Pie)
        .with_charset(Charset::Ascii);
    ascii_pie.start(Duration::from_secs(4));
    ascii_pie.tick(Duration::from_secs(2));
    assert_eq!(drawn(&ascii_pie), "\x1b[?25l\r[:] 2s left\x1b[K");

    let mut bounce = Countdown::new(Vec::new(), Mode::Ansi)
        .with_animation(Animation::Bounce)
        .fit_to(14);
    bounce.start(Duration::from_secs(4));
    bounce.tick(Duration::from_secs(4));
    assert_eq!(drawn(&bounce), "\x1b[?25l\r[●  ] 4s left\x1b[K");
}

#[test]
fn battery_drains_and_charges() {
    let total = Duration::from_secs(4);
    let cases = [
        (0, true, "[##########]"),
        (1, true, "[########--]"),
        (4, true, "[----------]"),
        (0, false, "[----------]"),
        (1, false, "[##--------]"),
        (4, false, "[##########]"),
    ];
    for (secs, drain, expected) in cases {
        let elapsed = Duration::from_secs(secs);
        assert_eq!(
            battery(elapsed, total, drain, '#', '-'),
            expected,
            "{secs}s, drain {drain}"
        );
    }
}

#[test]
fn wave_moves_right_and_fills_up() {
    let total = Duration::from_secs(4);
    let shape = ['a', 'b', 'c'];
    let cases = [
        (0, "......"),
        (2000, "cab..."),
        (2080, "bca..."),
        (4000, "bcabca"),
    ];
    for (ms, expected) in cases {
        let elapsed = Duration::from_millis(ms);
        assert_eq!(wave(elapsed, total, 6, &shape, '.'), expected, "{ms} ms");
    }
}

#[test]
fn battery_charge_and_wave_countdowns() {
    let mut battery = Countdown::new(Vec::new(), Mode::Ansi).with_animation(Animation::Battery);
    battery.start(Duration::from_secs(4));
    battery.tick(Duration::from_secs(2));
    assert_eq!(drawn(&battery), "\x1b[?25l\r[▮▮▮▮▮▯▯▯▯▯] 2s left\x1b[K");

    let mut charge = Countdown::new(Vec::new(), Mode::Ansi)
        .with_animation(Animation::Charge)
        .with_charset(Charset::Ascii);
    charge.start(Duration::from_secs(4));
    charge.tick(Duration::from_secs(3));
    assert_eq!(drawn(&charge), "\x1b[?25l\r[##--------] 3s left\x1b[K");

    let mut wave = Countdown::new(Vec::new(), Mode::Ansi)
        .with_animation(Animation::Wave)
        .fit_to(14);
    wave.start(Duration::from_secs(4));
    wave.tick(Duration::from_secs(2));
    assert_eq!(drawn(&wave), "\x1b[?25l\r▄▅    2s left\x1b[K");
}
