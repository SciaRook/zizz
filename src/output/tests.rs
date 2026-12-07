use super::*;

#[derive(Default)]
struct Recorder {
    ticks: Vec<Duration>,
    finished: bool,
}

impl Output for Recorder {
    fn tick(&mut self, remaining: Duration) {
        self.ticks.push(remaining);
    }

    fn finish(&mut self) {
        self.finished = true;
    }
}

#[test]
fn sleep_until_deadline_200_ms_tick_50_ms_takes_200_ms() {
    let start = Instant::now();
    let deadline = start + Duration::from_millis(200);
    let mut recorder = Recorder::default();
    sleep_until(deadline, Duration::from_millis(50), &mut recorder);
    let elapsed = start.elapsed();

    assert!(elapsed >= Duration::from_millis(200));
}

#[test]
fn sleep_until_passed_deadline_finishes_without_ticks() {
    let deadline = Instant::now();
    let mut recorder = Recorder::default();
    sleep_until(deadline, Duration::from_millis(50), &mut recorder);

    assert!(recorder.ticks.is_empty());
    assert!(recorder.finished);
}

#[test]
fn sleep_until_ticks_with_time_left_then_finishes() {
    let wait = Duration::from_millis(100);
    let deadline = Instant::now() + wait;
    let mut recorder = Recorder::default();
    sleep_until(deadline, Duration::from_millis(50), &mut recorder);

    assert!(!recorder.ticks.is_empty());
    for remaining in &recorder.ticks {
        assert!(*remaining <= wait);
    }
    assert!(recorder.finished);
}

#[test]
fn largest_duration_deadline_fits_in_instant() {
    let largest = Duration::from_nanos(u64::MAX);
    assert!(Instant::now().checked_add(largest).is_some());
}

#[test]
fn countdown_text_rounds_up() {
    assert_eq!(countdown_text(Duration::from_millis(4200)), "5s left");
}

#[test]
fn countdown_text_whole_second() {
    assert_eq!(countdown_text(Duration::from_secs(3)), "3s left");
}

#[test]
fn countdown_text_min_shows_1_s() {
    assert_eq!(countdown_text(Duration::from_nanos(1)), "1s left");
}

#[test]
fn ticks_count_down_while_sleeping() {
    let mut recorder = Recorder::default();
    let deadline = Instant::now() + Duration::from_millis(200);

    sleep_until(deadline, Duration::from_millis(50), &mut recorder);

    assert!(
        recorder.ticks.len() >= 2,
        "expected multiple ticks, got {:?}",
        recorder.ticks
    );
    assert!(recorder.ticks.windows(2).all(|pair| pair[0] > pair[1]));
    assert!(recorder.finished);
}
