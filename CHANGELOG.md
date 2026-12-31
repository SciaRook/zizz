# Changelog

All notable changes to zizz are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- A config file, `config.toml`, for the same settings as the flags. See the README for where it goes.
- Environment variables `ZIZZ_STYLE`, `ZIZZ_FORMAT`, `ZIZZ_COLOR`, `ZIZZ_CHARSET`, `ZIZZ_QUIET`, priority is set between the flags and the config file. `ZIZZ_CONFIG` points at another config file.
- `--no-quiet`, to draw even when `ZIZZ_QUIET` or the config file says quiet.
- `--style dots` draws a row of dots that fill up.
- `--style pie`: one character that fills up in steps.
- `--style bounce`: a ball bouncing between brackets.
- `--style battery` and `--style charge`: a battery of 10 segments that drains or charges up
- `--style wave`: a bar whose filled part ripples
- Library API:
  - `Animation` and `Countdown::with_animation` pick what is drawn in front of the time left. `Animation` is `#[non_exhaustive]`, this is so new styles can be added later without causing a breaking change.

## [0.2.1] - 2026-12-28

### Added
- Library API:
  - `sleep_until_or_stop` and `Wake`. This function is a sleep that a message on a channel can end early.
  - `Countdown::track_width` follows terminal resizes.
  - `count_down`. This is a sleep that asks a function how long is left before every frame.

### Changed
- Ctrl-C (and SIGTERM or SIGHUP on Unix) erases the countdown line, restores the console, and exits with code 130.
- The cursor is hidden while the countdown, bar or spinner is drawn.
- If zizz crashes mid-countdown, it erases the line and shows the cursor before printing an error.
- zizz wakes closer to the deadline by spinning for the last 3 ms instead of sleeping.

### Fixed
- Resizing the terminal while zizz draws no longer leaves broken lines. The bar refits to the new width.
- zizz ran using clock times or date-time targets wake at the right time after the computer was suspended or the system clock was changed.
- Library API:
  - `VirtualTerminal` can be named from outside the crate, as `zizz::VirtualTerminal`. In 0.2.0, `enable_virtual_terminal` returned it but it wasn't exported.

## [0.2.0] - 2026-12-23

### Added
- `--style bar`: draws a progress bar that fills smoothly and fits the terminal window space.
- `--style spinner`: draws a spinner next to the timer.
- `--format human|clock|seconds`: changes how the timer is formatted.
- `--color auto|always|never`: determines whether the timer text is coloured in bold and dim styles on terminals that support it. `NO_COLOR` turns this off.
- `--charset auto|unicode|ascii`: draws an ASCII or Unicode bar and spinner, can be set for fonts with / without block or braille characters. `auto` guesses from the terminal environment.
- `-q`, `--quiet`: sleep without drawing anything.

### Changed
- The time left reads `1m 30s left` instead of `90s left`.
- Seconds change on time: frames are counted back from the end of the wait.
- The countdown line is erased with an escape sequence where the terminal supports it. On Windows, zizz switches this on for the console and switches it back when done.
- Nothing is drawn when `TERM=dumb`.
- Library API:
  - `Countdown::new` takes a `Mode` as its second argument.
  - `Output` has a `start` method, with a default body.
  - New: `Mode`, `Charset`, `TimeFormat`, `VirtualTerminal`, the `Countdown` builder methods, `enable_virtual_terminal`, `no_color`, and `terminal_width`.

## [0.1.0] - 2026-12-08

### Added
- Sleep for a duration (`90`, `5m`, `1h30m`, `1.5h`), until a clock time (`14:30`), or until a date-time (`2026-12-24T08:00`).
- Output a countdown on stderr when it's a terminal, print nothing when it isn't.
- `-n`, `--dry-run` flags print how long zizz will wait for without actually waiting.

[Unreleased]: https://github.com/SciaRook/zizz/compare/v0.2.1...HEAD
[0.2.1]: https://github.com/SciaRook/zizz/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/SciaRook/zizz/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/SciaRook/zizz/releases/tag/v0.1.0