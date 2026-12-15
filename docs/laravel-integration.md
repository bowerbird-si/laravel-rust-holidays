# Laravel integration

Configure `HolidaysConfig`, register `HolidaysServiceProvider`, validate form dates with `WorkingDay`, `NotHoliday`, and `HolidayDate`, and render holiday names in Blade templates.

## Configuration (`HolidaysConfig`)

`HolidaysConfig` reads two environment variables:

| Environment variable | Field | Default | Notes |
| --- | --- | --- | --- |
| `HOLIDAYS_PROVIDER` | `provider` | `"USA"` | Canonical provider name (`"Belgium"`, `"Germany/Bavaria"`) or ISO 3166-2 code (`"BE"`, `"DE-BY"`) |
| `HOLIDAYS_LOCALE` | `locale` | `"en_US"` | Any locale in `Yasumi::available_locales()` |

Override settings in code during application setup:

```rust
use laravel::Application;
use laravel_rust_holidays::{HolidaysConfig, HolidaysServiceProvider};

fn configure() {
    let _builder = Application::configure()
        .with_config(|config, _env| {
            let holidays = config.section_mut::<HolidaysConfig>();
            holidays.provider = "BE".to_string();
            holidays.locale = "nl_BE".to_string();
        })
        .with_providers(|providers| {
            providers.add(HolidaysServiceProvider::new());
        });
}
```

`HolidaysServiceProvider::boot` validates `HolidaysConfig` and resolves the `Holidays` singleton at startup, so invalid `HOLIDAYS_PROVIDER` or `HOLIDAYS_LOCALE` values fail fast before serving traffic.

## Facade-style `Holidays` service

Resolve `Holidays` from the Laravel container (or construct it directly with `Holidays::new("BE", "nl_BE")?`) to query calendars without repeating the default provider and locale:

- `calendar(year)` and `calendar_for(provider_or_iso, year, locale)`
- `is_holiday(date)` and `is_holiday_in(provider_or_iso, date)`
- `is_weekend_day(date)`
- `is_working_day(date)` and `is_working_day_in(provider_or_iso, date)`
- `next_working_day(start_date, working_days)` and `prev_working_day(start_date, working_days)`
- `holidays_on(date)`, `holiday_name(date)`, and multi-year `holidays_between(start, end, inclusive)`

## Validation rules

All three rules accept `YYYY-MM-DD` string inputs and pass on `null` or empty strings unless paired with `Rule::required()`. When no `.provider(...)` override is set on a rule, it resolves the application's configured `Holidays` service from the active Laravel context (falling back to `"USA"` outside a container context).

| Rule | Default failure message | Behaviour |
| --- | --- | --- |
| `WorkingDay` | `"The :attribute must be a working day."` | Rejects weekends, public holidays, and invalid dates |
| `NotHoliday` | `"The :attribute must not be a public holiday."` | Rejects holidays (optionally restricted by `.holiday_type(...)`); allows non-holiday weekends |
| `HolidayDate` | `"The :attribute must be a public holiday."` | Accepts only dates matching a holiday (optionally restricted by `.holiday_type(...)`) |

```rust
use laravel::validation::{Rule, Rules};
use laravel_rust_holidays::{HolidayDate, HolidayType, NotHoliday, WorkingDay};

fn rules() -> Rules {
    Rules::new()
        .field("dispatch_date", [Rule::required(), WorkingDay::new().provider("BE").into()])
        .field("pickup_date", [Rule::required(), NotHoliday::new().provider("BE").into()])
        .field(
            "promo_holiday",
            [
                Rule::required(),
                HolidayDate::new()
                    .provider("BE")
                    .holiday_type(HolidayType::Official)
                    .into(),
            ],
        )
}
```

## Blade and view helpers

Free functions in `laravel_rust_holidays::helpers` work without any optional features (`helpers::is_holiday`, `helpers::is_working_day`, `helpers::holiday_name`, `helpers::next_working_day`, `helpers::prev_working_day`).

With the `oxblade` Cargo feature enabled, `HolidaysServiceProvider` automatically registers three template functions with `oxblade_laravel::BladeServiceProvider` (or you can call `laravel_rust_holidays::blade::register` manually on an `oxblade::engine::EnvironmentBuilder`):

- `is_holiday('2026-07-21')` or `is_holiday('2026-07-21', 'BE')` -> `bool`
- `is_working_day('2026-07-21')` or `is_working_day('2026-07-21', 'BE')` -> `bool`
- `holiday_name('2026-07-21')`, `holiday_name('2026-07-21', 'BE')`, or `holiday_name('2026-07-21', 'BE', 'fr_BE')` -> `string | null`

```blade
@if(is_holiday('2026-07-21'))
  <p>Closed for {{ holiday_name('2026-07-21') }}.</p>
@endif
```
