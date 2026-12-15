# Getting started

Install `laravel-rust-holidays` or the framework-free `laravel-rust-holidays-core` crate, query public holidays for a country, and register the Laravel service provider.

## Prerequisites

- Rust 1.99 or newer (edition 2024).
- `laravel-rust` 0.3 if you use the adapter crate (`laravel-rust-holidays`).

## Install

Add the Laravel adapter crate:

```toml
[dependencies]
laravel-rust-holidays = { git = "https://github.com/bowerbird-si/laravel-rust-holidays" }
```

Enable optional features as needed:

```toml
[dependencies]
laravel-rust-holidays = { git = "https://github.com/bowerbird-si/laravel-rust-holidays", features = ["oxblade", "serde"] }
```

If your binary or library does not use Laravel for Rust, depend on the framework-free core crate directly:

```toml
[dependencies]
laravel-rust-holidays-core = { git = "https://github.com/bowerbird-si/laravel-rust-holidays" }
```

## Minimal runnable example

This example matches [`crates/laravel-rust-holidays/examples/quickstart.rs`](../crates/laravel-rust-holidays/examples/quickstart.rs), which CI compiles and runs:

```rust
use laravel_rust_holidays::jiff::civil::date;
use laravel_rust_holidays::{Holidays, HolidaysError, Yasumi};

fn main() -> Result<(), HolidaysError> {
    let belgium = Yasumi::create_by_iso3166_2("BE", 2026, Some("nl_BE"))?;
    println!(
        "Belgium 2026: {} holidays ({} official)",
        belgium.count(),
        belgium.official().count()
    );

    for holiday in belgium.official().iter() {
        println!("  {} — {}", holiday, holiday.name());
    }

    let holidays = Holidays::new("BE", "fr_BE")?;
    let next_day = holidays.next_working_day(date(2026, 7, 20), 1)?;
    println!(
        "2026-07-21 is {:?}; next working day after July 20 is {}",
        holidays.holiday_name(date(2026, 7, 21))?,
        next_day
    );
    Ok(())
}
```

## Register in Laravel for Rust

Register `HolidaysServiceProvider` on your application builder to expose `HolidaysConfig`, the `Holidays` singleton service, and (with the `oxblade` feature) the Blade template helpers:

```rust
use laravel::Application;
use laravel_rust_holidays::HolidaysServiceProvider;

fn configure_app() {
    let _builder = Application::configure().with_providers(|providers| {
        providers.add(HolidaysServiceProvider::new().provider("BE").locale("nl_BE"));
    });
}
```

## Next

- Read [Providers, filters, and calendars](providers-and-filters.md) for all 160 providers, filters, and movable-feast helpers.
- Read [Laravel integration](laravel-integration.md) for `HOLIDAYS_*` environment variables, validation rules, and Blade helpers.
- Read [Cookbook](cookbook.md) for end-to-end recipes.
