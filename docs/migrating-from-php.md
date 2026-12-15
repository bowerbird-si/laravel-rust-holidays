# Migrating from PHP

Map every `azuyalabs/yasumi` PHP call, filter, exception, and type to its `laravel-rust-holidays` Rust equivalent.

## Side-by-side example

PHP (`azuyalabs/yasumi`):

```php
use Yasumi\Yasumi;
use Yasumi\Filters\OfficialHolidaysFilter;

$belgium = Yasumi::createByISO3166_2('BE', 2026, 'nl_BE');
$official = new OfficialHolidaysFilter($belgium->getIterator());
$next = Yasumi::nextWorkingDay('Belgium', new DateTimeImmutable('2026-07-20'), 1);
```

Rust (`laravel-rust-holidays`):

```rust
use laravel_rust_holidays::jiff::civil::date;
use laravel_rust_holidays::{HolidaysError, Yasumi};

fn example() -> Result<(), HolidaysError> {
    let belgium = Yasumi::create_by_iso3166_2("BE", 2026, Some("nl_BE"))?;
    let official = belgium.official();
    let next = Yasumi::next_working_day("Belgium", date(2026, 7, 20), 1)?;
    assert_eq!(official.count(), 10);
    assert_eq!(next, date(2026, 7, 22));
    Ok(())
}
```

## API mapping

| PHP (`azuyalabs/yasumi`) | Rust (`laravel-rust-holidays`) |
| --- | --- |
| `Yasumi::create($class, $year, $locale)` | `Yasumi::create(provider, year, Some(locale))` |
| `Yasumi::createByISO3166_2($iso, $year, $locale)` | `Yasumi::create_by_iso3166_2(iso, year, Some(locale))` |
| `Yasumi::getProviders()` | `Yasumi::providers()` |
| `Yasumi::getAvailableLocales()` | `Yasumi::available_locales()` |
| `Yasumi::nextWorkingDay($class, $date, $n)` | `Yasumi::next_working_day(provider, date, n)` |
| `Yasumi::prevWorkingDay($class, $date, $n)` | `Yasumi::prev_working_day(provider, date, n)` |
| `$cal->getHolidays()` | `cal.holidays()` |
| `$cal->getHoliday($key)` | `cal.holiday(key)` |
| `$cal->getHolidayNames()` | `cal.holiday_names()` |
| `$cal->getHolidayDates()` | `cal.holiday_dates()` |
| `count($cal)` | `cal.count()` |
| `$cal->isHoliday($date)` | `cal.is_holiday(date)` |
| `$cal->isWeekendDay($date)` | `cal.is_weekend_day(date)` |
| `$cal->isWorkingDay($date)` | `cal.is_working_day(date)` |
| `$cal->whenIs($key)` | `cal.when_is(key)` |
| `$cal->whatWeekDayIs($key)` | `cal.what_weekday_is(key)` |
| `$cal->next($key)` / `$cal->previous($key)` | `cal.next(key)` / `cal.previous(key)` |
| `$cal->addHoliday($h)` / `$cal->removeHoliday($key)` | `cal.add_holiday(h)` / `cal.remove_holiday(key)` |
| `$cal->between($s, $e, $eq)` / `$cal->on($d)` | `cal.between(s, e, eq)` / `cal.on(d)` |
| `OfficialHolidaysFilter` | `cal.official()` or `OfficialHolidaysFilter::apply(...)` |
| `ObservedHolidaysFilter` | `cal.observed()` or `ObservedHolidaysFilter::apply(...)` |
| `SeasonalHolidaysFilter` | `cal.seasonal()` or `SeasonalHolidaysFilter::apply(...)` |
| `BankHolidaysFilter` | `cal.bank()` or `BankHolidaysFilter::apply(...)` |
| `OtherHolidaysFilter` | `cal.other()` or `OtherHolidaysFilter::apply(...)` |
| `BetweenFilter` / `OnFilter` | `BetweenFilter::apply(...)` / `OnFilter::apply(...)` |
| `Holiday::getKey()` / `getType()` / `getName()` | `h.key()` / `h.holiday_type()` / `h.name()` |
| `Holiday::getName($locales)` | `h.name_in(locales)` |
| `SubstituteHoliday::getSubstitutedHoliday()` | `h.substituted_holiday()` |
| `ProviderNotFoundException` | `HolidaysError::ProviderNotFound` |
| `InvalidYearException` | `HolidaysError::InvalidYear` |
| `UnknownLocaleException` | `HolidaysError::UnknownLocale` |
| `HolidayNotFoundException` | `HolidaysError::HolidayNotFound` |
| `MissingTranslationException` | `HolidaysError::MissingTranslation` |
| `\InvalidArgumentException` | `HolidaysError::InvalidArgument` |

## Migration notes

- **Explicit year parameter:** `Yasumi::create` in Rust requires an explicit `i32` year rather than reading the system clock implicitly. Pass the year from your application clock (`laravel::now().year()` or `jiff::Zoned::now().year()`).
- **DST-free dates:** `Holiday` stores a `jiff::civil::Date` rather than extending a timezone-bearing `DateTime`. Format with `holiday.to_string()` for `YYYY-MM-DD`.
- **Parity status:** All 82 abilities in [`parity.toml`](../parity.toml) are `covered` (0 `diverged`, 0 `planned`) and verified against 268 PHP 8.5 fixtures.
