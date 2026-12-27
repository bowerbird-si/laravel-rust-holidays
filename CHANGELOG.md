# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.4.0] - 2026-12-27

Requires `oxblade` 0.9 (was 0.8) and `laravel-rust` 0.7 (was 0.5).

### Changed

- **Breaking:** requires `oxblade` 0.9 (was 0.8) and `laravel-rust` 0.7 (was 0.5).

### Migration from 0.3
Update your dependencies in `Cargo.toml`.
Before:

```toml
[dependencies]
oxblade = "0.8"
laravel-rust = "0.5"
laravel-rust-holidays = "0.3"
```

After:

```toml
[dependencies]
oxblade = "0.9"
laravel-rust = "0.7"
laravel-rust-holidays = "0.4"
```

If you use only `laravel-rust-holidays-core`, update it to `"0.4"`. The core crate remains independent of Laravel.

## [0.3.0] - 2026-12-22

Requires `oxblade` 0.8 (was 0.7) and `laravel-rust` 0.5 (was 0.4).

### Changed

- **Breaking:** requires `oxblade` 0.8 (was 0.7) and `laravel-rust` 0.5 (was 0.4).

### Added

- A Discord community badge, a "Questions and help" contact in the issue chooser and `SUPPORT.md`.

### Fixed

- The install commands and requirement lines in the README and the guides name the current versions.

### Migration from 0.2

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
oxblade = "0.7"
laravel-rust = "0.4"
laravel-rust-holidays = "0.2"
```

After:

```toml
[dependencies]
oxblade = "0.8"
laravel-rust = "0.5"
laravel-rust-holidays = "0.3"
```

If you use only `laravel-rust-holidays-core`, update it to `"0.3"`. The core crate remains independent of Laravel.

## [0.2.0] - 2026-12-17

Requires `oxblade` 0.7 (was 0.6) and `laravel-rust` 0.4 (was 0.3).

### Changed

- **Breaking:** requires `oxblade` 0.7 (was 0.6) and `laravel-rust` 0.4 (was 0.3).

### Migration from 0.1

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
oxblade = "0.6"
laravel-rust = "0.3"
laravel-rust-holidays = "0.1"
```

After:

```toml
[dependencies]
oxblade = "0.7"
laravel-rust = "0.4"
laravel-rust-holidays = "0.2"
```

If you use only `laravel-rust-holidays-core`, update it to `"0.2"`. The core crate remains independent of Laravel.

## [0.1.0] - 2026-12-15

Requires `laravel-rust` 0.3 and Rust 1.99.

### Added

- Framework-free `laravel-rust-holidays-core` crate porting `azuyalabs/yasumi` 2.13.0: `Yasumi`
  factory (`create`, `create_by_iso3166_2`, `next_working_day`, `prev_working_day`), `Holiday` and
  `SubstituteHoliday` types, all 160 country and sub-region providers (including Belgium), movable
  feast and astronomical/lunar helpers (Western and Orthodox Easter, Japanese equinoxes, South
  Korean KASI lunar tables, New Zealand Matariki, and DST transition helpers), all seven holiday
  filters, and bundled translations across 745 locales.
- Laravel adapter `laravel-rust-holidays` crate: `HolidaysConfig` (`HOLIDAYS_PROVIDER`,
  `HOLIDAYS_LOCALE`), `HolidaysServiceProvider`, facade-style `Holidays` service with cross-year
  December 31 support, `WorkingDay`, `NotHoliday`, and `HolidayDate` validation rules, free
  view helpers, and optional `oxblade` template helpers (`is_holiday`, `is_working_day`,
  `holiday_name`).
- Deterministic PHP 8.5 conformance oracle (269 fixtures across 6 files) covering 86 abilities
  (82 covered, 4 diverged, 0 planned) at `full` parity level.
- User documentation, cookbook recipes, PHP migration guide, troubleshooting guide, and
  `docs/home.toml`.
