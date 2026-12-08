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