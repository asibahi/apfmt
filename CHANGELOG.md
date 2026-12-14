# Changelog

## 0.2.0 (2026-12-14)

### Changed

- `;` is added after the last expression of a loop body (`for x in xs { g(x) }` → `g(x);`), as in rustfmt's style edition 2027. 
- The arms of `cfg_select! { ... }` are formatted like those of a `match`. Before, the call was copied unchanged.

### Added

- The option `reorder_modules` (default `true`), also read from `rustfmt.toml`.

### Fixed

- In `macro_rules!`, the braces around a repetition, a statement or an item (`{ $($body)* }`, `{ $s }`) are no longer removed from match arms and closure bodies, which could break the macro.

## 0.1.0 (2026-11-14)

Initial release.
