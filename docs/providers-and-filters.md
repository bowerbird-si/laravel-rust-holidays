# Providers, filters, and calendars

Look up any of the 160 Yasumi providers, filter holiday types and date ranges, resolve localized holiday names, and use the movable-feast and astronomical helpers.

## Creating a holiday calendar

`Yasumi::create` accepts canonical provider names (slash or backslash separated) and the `Czechia` alias. `Yasumi::create_by_iso3166_2` accepts any of the 159 ISO 3166-2 codes returned by `Yasumi::providers()`.

```rust
use laravel_rust_holidays::{HolidaysError, Yasumi};

fn load_calendars() -> Result<(), HolidaysError> {
    let belgium = Yasumi::create("Belgium", 2026, Some("nl_BE"))?;
    let bavaria = Yasumi::create_by_iso3166_2("DE-BY", 2026, Some("de_DE"))?;
    let nyse = Yasumi::create_by_iso3166_2("US-NYSE", 2026, None)?;
    assert_eq!(belgium.count(), 12);
    assert!(bavaria.holiday("epiphany").is_some());
    assert!(nyse.holiday("goodFriday").is_some());
    Ok(())
}
```

Supported years span `YEAR_LOWER_BOUND` (`1000`) through `YEAR_UPPER_BOUND` (`9999`). Values outside this range return `Err(HolidaysError::InvalidYear { year, min, max })`. Unknown provider names or ISO codes return `Err(HolidaysError::ProviderNotFound { name })`, and unknown locale codes return `Err(HolidaysError::UnknownLocale { locale })`.

## Holiday types and substitute holidays

Every `Holiday` stores a DST-free `jiff::civil::Date`, a key (such as `"newYearsDay"`), a `HolidayType` (`Official`, `Observance`, `Season`, `Bank`, or `Other`), and optional substitute metadata when a holiday is observed in lieu of a weekend or colliding holiday.

- `calendar.holidays()` returns all entries sorted chronologically, preserving provider insertion order on same-day ties (matching PHP 8+ `uasort`).
- `calendar.count()` deduplicates substitute holidays against their base holiday key (matching PHP `AbstractProvider::count()`).
- `calendar.len()` returns the raw slice length including substitute entries separately.
- `holiday.is_substitute()` and `holiday.substituted_holiday()` inspect substitute holidays (`key()` starts with `"substituteHoliday:"`).

## Filtering holidays

Filter methods exist on both `HolidayCalendar` and `HolidayList`, and standalone filter structs live in `laravel_rust_holidays::filters`:

- `official()` / `OfficialHolidaysFilter`
- `observed()` / `ObservedHolidaysFilter`
- `seasonal()` / `SeasonalHolidaysFilter`
- `bank()` / `BankHolidaysFilter`
- `other()` / `OtherHolidaysFilter`
- `between(start, end, inclusive)` / `BetweenFilter` (returns `Err(HolidaysError::InvalidArgument { .. })` when `start > end`)
- `on(date)` / `OnFilter`

```rust
use laravel_rust_holidays::jiff::civil::date;
use laravel_rust_holidays::{HolidaysError, Yasumi};

fn filter_holidays() -> Result<(), HolidaysError> {
    let belgium = Yasumi::create("Belgium", 2026, Some("fr_BE"))?;
    let spring = belgium
        .between(date(2026, 4, 1), date(2026, 5, 31), true)?
        .official();
    assert_eq!(spring.count(), 4);
    Ok(())
}
```

## Working days and country weekends

`is_weekend_day(date)` respects Yasumi's `WEEKEND_DATA` table (Friday for Iran, Thursday–Friday for Afghanistan, Friday–Saturday for UAE/Israel/Saudi Arabia and neighbouring countries, Sunday for India, Saturday–Sunday elsewhere).

`Yasumi::next_working_day` and `Yasumi::prev_working_day` skip both holidays and country weekends across year boundaries:

```rust
use laravel_rust_holidays::jiff::civil::date;
use laravel_rust_holidays::{HolidaysError, Yasumi};

fn working_days() -> Result<(), HolidaysError> {
    let next = Yasumi::next_working_day("Belgium", date(2025, 12, 31), 1)?;
    assert_eq!(next, date(2026, 1, 2));

    let prev = Yasumi::prev_working_day("Belgium", date(2026, 1, 2), 1)?;
    assert_eq!(prev, date(2025, 12, 31));
    Ok(())
}
```

## Translations and locale fallback

`holiday.name()` resolves the display locale, expanding subtags (`nl_BE` -> `nl`), then falls back to `en_US`, `en`, and finally the raw key (`_key`).

`holiday.name_in(&["fr_BE", "nl_BE"])` searches only the provided locales (with parent expansion). For a regular holiday, if none match and `LOCALE_KEY` (`"_key"`) is absent, `name_in` returns `Err(HolidaysError::MissingTranslation { key, locales })`.

## Movable feasts and astronomical calculations

The `calendar` module exposes direct calculation helpers:

- `calendar::calculate_easter(year)`: Western Easter across `1000..=9999` (Julian computus for `<= 1752`, Gregorian computus for `>= 1753`, matching PHP `easter_days()`).
- `calendar::calculate_orthodox_easter(year)`: Eastern Orthodox Easter on the Gregorian calendar using Meeus's Julian algorithm plus the century shift.
- `calendar::japan_vernal_equinox(year)` and `calendar::japan_autumnal_equinox(year)`: National Astronomical Observatory linear approximation (`1900..=2150`).
- `calendar::korean_lunar_holiday(key, year)`: KASI precomputed table (`seollal` 1985–2050, `buddhasBirthday` 1975–2050, `chuseok` 1949–2050).
- `calendar::new_zealand_matariki(year)`: Matariki Advisory Committee schedule (`2022..=2052`).
- `calendar::summer_time` and `calendar::winter_time`: DST transition dates from bundled IANA tzdb via `jiff`.

See [Calendar calculation methods](../design/calculations.md) for the exact formulas and accuracy ranges.
