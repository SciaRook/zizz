# zizz
[![CI](https://github.com/TheOriginalBob0705/zizz/actions/workflows/ci.yml/badge.svg)](https://github.com/TheOriginalBob0705/zizz/actions/workflows/ci.yml)

A sleep command you can watch.

`zizz` is a CLI tool meant to work like `sleep`. You can configure a countdown in different formats and choose from a variety of animations. It's a standalone CLI and does not act as a drop-in replacement for GNU `sleep`.

## Status

Early development.

## Planned

- [ ] Flexible durations: `30s`, `5m`, `1h30m`, `1.5h`, or wait until a clock time
- [ ] Accurate waits anchored on a monotonic deadline, with no accumulated drift
- [ ] Configurable animations and themes
- [ ] Silent and pipe-safe when stdout is not a terminal
- [ ] Linux, macOS, Windows cmd, PowerShell and Windows Terminal support, with an ASCII fallback included
- [ ] Configuration via a config file, env vars, and flags
- [ ] Terminal restored on Ctrl+C, SIGTERM or panic
- [ ] Distribution on crates.io

## License

MIT