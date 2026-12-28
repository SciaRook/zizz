//! Measures how late zizz wakes after its deadline, next to a plain `thread::sleep`.
//!
//! Run with `cargo run --release --example precision`.

use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};
use zizz::{Silent, sleep_until_or_stop};

const RUNS: usize = 40;
const WAITS: [Duration; 3] = [
    Duration::from_millis(237),
    Duration::from_millis(500),
    Duration::from_millis(1013),
];

fn main() {
    let (_sender, stop) = mpsc::channel();
    let mut zizz = Vec::new();
    let mut plain = Vec::new();

    for run in 0..RUNS {
        let wait = WAITS[run % WAITS.len()];

        let deadline = Instant::now() + wait;
        sleep_until_or_stop(deadline, Duration::from_millis(50), &mut Silent, &stop);
        zizz.push(Instant::now().duration_since(deadline));

        let deadline = Instant::now() + wait;
        thread::sleep(deadline.saturating_duration_since(Instant::now()));
        plain.push(Instant::now().duration_since(deadline));
    }

    report("zizz", zizz);
    report("thread::sleep", plain);
}

fn report(name: &str, mut late: Vec<Duration>) {
    late.sort();
    let at = |fraction: f64| late[((late.len() - 1) as f64 * fraction) as usize];
    println!(
        "{name:<14} late by: median {:?}, p90 {:?}, max {:?}",
        at(0.5),
        at(0.9),
        at(1.0),
    );
}
