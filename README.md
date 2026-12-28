<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo/svg/zizz-logo-dark-transparent.svg">
    <img alt="zizz" src="assets/logo/svg/zizz-logo-light-transparent.svg" width="260">
  </picture>
</p>

<div align="center">

[![CI](https://github.com/SciaRook/zizz/actions/workflows/ci.yml/badge.svg)](https://github.com/SciaRook/zizz/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/github/license/SciaRook/zizz)](LICENSE) [![Platforms](https://img.shields.io/badge/platform-linux%20%7C%20macos%20%7C%20windows-lightgrey)](https://github.com/SciaRook/zizz/actions/workflows/ci.yml) [![Status](https://img.shields.io/badge/status-early%20development-orange)](#status) [![crates.io](https://img.shields.io/crates/v/zizz)](https://crates.io/crates/zizz) [![docs.rs](https://img.shields.io/docsrs/zizz)](https://docs.rs/zizz) [![Downloads](https://img.shields.io/crates/d/zizz)](https://crates.io/crates/zizz)

</div>

A sleep command you can watch.

`zizz` is a CLI tool meant to work like `sleep`. You can configure a countdown in different formats and choose from a variety of animations. It has its own interface and is not a drop-in replacement for GNU `sleep`.

## Install

```sh
cargo install zizz
```

## Usage

```sh
zizz 90                 # 90 seconds
zizz 1h30m              # or 1.5h
zizz 14:30              # until the next 14:30
zizz 2026-12-24T08:00   # until a date and time
zizz --style bar 5m     # a progress bar
zizz --style spinner 5m # a spinner
zizz --style dots 5m    # a row of dots
zizz --style pie 5m     # one character filling up
zizz --style bounce 5m  # a bouncing ball
zizz -q 5m              # draw nothing. similar behaviour to sleep
zizz -n 14:30           # print how long zizz would wait for, without sleeping
```

zizz draws all its outputs on stderr, and only when stderr is a terminal. stdout stays free and pipes and logs stay clean.

Use `zizz --help` to list all available options.

## Configuration

zizz reads an optional `config.toml` from:
- Windows: `%APPDATA%\zizz\config.toml`
- Linux and macOS: `$XDG_CONFIG_HOME/zizz/config.toml`, or `~/.config/zizz/config.toml`

Every key is optional and takes the same values as the flag with the same name:

```toml
style = "bar"     # countdown, bar, spinner, dots
format = "clock"  # human, clock, seconds
color = "auto"    # auto, always, never
charset = "auto"  # auto, unicode, ascii
quiet = false
```

The same settings can come from environment variables, with the same values as the flags (case insensitive):

| Variable | Values |
|---|---|
| `ZIZZ_STYLE`         | `countdown`, `bar`, `spinner`, `dots`       |
| `ZIZZ_FORMAT`                     | `human`, `clock`, `seconds`                                    |
| `ZIZZ_COLOR`                                  | `auto`, `always`, `never`                                                               |
| `ZIZZ_CHARSET`                                  | `auto`, `unicode`, `ascii`                                    |
| `ZIZZ_QUIET`                                              | `1`, `true`, `yes`, `0`, `false`, `no`                                    |
| `ZIZZ_CONFIG`                                                          | Path to a config file to use instead of the default one.                                    |

An empty variable counts as not set.

When a setting comes from more than one place, the first one takes priority:
1. Flags (`--no-quiet` undoes quiet from all other places)
2. Environment variables
3. The config file
4. The defaults shown in `zizz --help`

A mistake in a variable or the config file stops zizz with exit code 2, and so does a `ZIZZ_CONFIG` file that doesn't exist.

## Exit codes

| Code | Meaning |
|---|---|
| 0     | Waiting finished        |
| 1      | Waiting cannot happen: The time has passed or is too far into the future                        |
| 2       | The input, a ZIZZ_* variable or the config file can't be parsed                                                                                                |
| 101        | zizz crashed (a bug, please report it)                                                                                                                         |
| 130        | Interrupted: Ctrl-C , or SIGTERM or SIGHUP on Unix                                                                                                                         |


## Status

Early development.

## Planned

- [x] Countdown formats, a progress bar and a spinner
- [ ] Themes and custom animations
- [x] Silent and pipe-safe when stderr is not a terminal
- [x] Linux, macOS, Windows cmd, PowerShell and Windows Terminal support, with an ASCII fallback included
- [x] Configuration via a config file, env vars, and flags
- [x] Terminal restored on Ctrl+C, SIGTERM or panic
- [x] Distribution on crates.io
- [ ] Prebuilt binaries and packages (Scoop, Winget, Homebrew, AUR, Nix, deb, rpm)

## License

MIT