<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo/svg/zizz-logo-dark-transparent.svg">
    <img alt="zizz" src="assets/logo/svg/zizz-logo-light-transparent.svg" width="260">
  </picture>
</p>

[![CI](https://github.com/SciaRook/zizz/actions/workflows/ci.yml/badge.svg)](https://github.com/SciaRook/zizz/actions/workflows/ci.yml)

A sleep command you can watch.

`zizz` is a CLI tool meant to work like `sleep`. You can configure a countdown in different formats and choose from a variety of animations. It's a standalone CLI and does not act as a drop-in replacement for GNU `sleep`.

## Status

Early development.

## Planned

- [ ] Configurable animations and themes
- [x] Silent and pipe-safe when stderr is not a terminal
- [ ] Linux, macOS, Windows cmd, PowerShell and Windows Terminal support, with an ASCII fallback included
- [ ] Configuration via a config file, env vars, and flags
- [ ] Terminal restored on Ctrl+C, SIGTERM or panic
- [ ] Distribution on crates.io

## License

MIT