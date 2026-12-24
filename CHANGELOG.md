# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-24

### Added

- Initial crates.io release.
- `CellId`, `CellState`, `Cell` — the smallest reactive unit with
  TICK counting (wrapping) and alive/sleeping/dead states.
- `Opcode` — the 5+1 Quilt opcodes (BIND, LINK, EFFECT, VIEW, TICK,
  FORGET) with `as_str()` and `OpCode` alias.
- `CellGraph` — heapless cell topology (max 1024 cells) with
  add/find/tick-all operations.
- `std` default feature; `no_std` for embedded (heapless, embedded-hal,
  esp-println). Optional serde/postcard/serde_json serialization.
- 1 doctest.

### Fixed

- `heapless` promoted from optional to required (graph.rs uses it
  unconditionally).
- Declared missing `psram`, `pre_dispatch`, `dma` features (were
  cfg-gated in source but absent from Cargo.toml).

[0.1.0]: https://github.com/SuperInstance/quilt-edge-arch/releases/tag/v0.1.0
