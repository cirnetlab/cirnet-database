# CIRNET Database version 0 changelog

[Changelog index](README.md)

## Unreleased

### Changed

- Organize backend options, pools, transactions, lock proof and
  administration into focused Rust modules within the existing crate.
- Add matching English and Vietnamese architecture, API, guides,
  operations and contributor documentation.

### Fixed

- Prove ownership of PostgreSQL advisory locks across the signed 64-bit
  key range.
- Handle native SQLite archive paths, including Windows verbatim paths
  and platform-valid filename characters, without URL conversion.
- Enforce the SQLite planner deadline inside the database worker and
  close it before returning.
- Drain SQLite checkouts returned during pool shutdown before releasing
  the owning file.

## v0.1.0 — Development

- Introduce the native PostgreSQL and SQLite persistence infrastructure
  and local administration CLI in
  [92b5963](https://github.com/cirnetlab/cirnet-database/commit/92b59631880ef691a240ace6c9ce71fc5c222000).
