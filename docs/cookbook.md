# Cookbook

End-to-end recipes for delivery scheduling, multi-year holiday calendars, Belgian multilingual UI rendering, and validating business-day form submissions.

## Calculate an SLA deadline in working days

**Goal:** Compute a due date N working days from a start date, skipping both weekends and official or substitute holidays across a year boundary.

**Setup:** Use `laravel-rust-holidays` for the `Holidays` service.

```rust
use laravel_rust_holidays::jiff::civil::{Date, date};
use laravel_rust_holidays::{Holidays, HolidaysError};

fn sla_deadline(country: &str, start: Date, business_days: u32) -> Result<Date, HolidaysError> {
    let holidays = Holidays::new(country, "en_US")?;
    holidays.next_working_day(start, business_days)
}

fn example() -> Result<(), HolidaysError> {
    // 2025-12-31 -> skips 2026-01-01 (New Year's Day), 2026-01-03 (Sat), 2026-01-04 (Sun).
    let due = sla_deadline("BE", date(2025, 12, 31), 3)?;
    assert_eq!(due, date(2026, 1, 6));
    Ok(())
}
```

**How it works and pitfalls:** `Holidays::next_working_day` automatically reloads the provider when stepping from December 31 into January 1, and checks the following year's calendar on December 31 so cross-year substitutes (such as USA's Saturday New Year's Day observed on December 31) are skipped. The low-level `Yasumi::next_working_day` in `laravel-rust-holidays-core` only checks the current date's calendar year to preserve PHP Yasumi 2.13.0 parity (`azuyalabs/yasumi#444`), so use `Holidays::next_working_day` when cross-year observed closures matter. Passing `working_days = 0` returns `start` unchanged even if `start` is a holiday or weekend (matching Yasumi's PHP behaviour).

## List holidays across a multi-year booking window

**Goal:** Fetch all holidays between two dates that cross December 31 into the following year.

**Setup:** Use `Holidays::holidays_between` from `laravel-rust-holidays`.

```rust
use laravel_rust_holidays::jiff::civil::date;
use laravel_rust_holidays::{Holidays, HolidaysError};

fn winter_closures() -> Result<Vec<(String, String)>, HolidaysError> {
    let holidays = Holidays::new("BE", "nl_BE")?;
    let list = holidays.holidays_between(date(2025, 12, 20), date(2026, 1, 5), true)?;
    Ok(list
        .iter()
        .map(|h| (h.to_string(), h.name()))
        .collect())
}
```

**How it works and pitfalls:** Unlike a single-year `HolidayCalendar::between` (which only sees holidays belonging to that calendar's year), `Holidays::holidays_between` iterates every year in `start.year()..=end.year()` and also inspects `end.year() + 1` when `end` falls on December 31 (below year `9999`) so cross-year substitutes observed on December 31 are included. Passing `start > end` returns `Err(HolidaysError::InvalidArgument { .. })`.

## Validate a delivery form against Belgian working days

**Goal:** Reject form submissions whose `delivery_date` falls on a weekend, public holiday, or malformed date string, using the application's configured provider.

**Setup:** Register `HolidaysServiceProvider` on your `Application`.

```rust
use laravel::Application;
use laravel::config::Env;
use laravel::validation::{Rule, Rules};
use laravel_rust_holidays::{HolidaysServiceProvider, WorkingDay};
use serde_json::{Map, json};

async fn validate_delivery() -> laravel::Result<()> {
    let app = Application::configure()
        .replace_env(Env::default())
        .with_providers(|providers| {
            providers.add(HolidaysServiceProvider::new().provider("BE").locale("nl_BE"));
        })
        .create();
    app.boot().await?;

    app.scope(async || {
        let rules = Rules::new().field(
            "delivery_date",
            [
                Rule::required(),
                WorkingDay::new()
                    .with_message("Please pick a Belgian business day for :attribute.")
                    .into(),
            ],
        );

        let valid = Map::from_iter([("delivery_date".into(), json!("2026-07-22"))]);
        assert!(rules.validate(&valid).await.is_ok());

        let holiday = Map::from_iter([("delivery_date".into(), json!("2026-07-21"))]);
        assert!(rules.validate(&holiday).await.is_err());
    })
    .await;

    Ok(())
}
```

**How it works and pitfalls:** `WorkingDay` parses `YYYY-MM-DD` strings (trimming surrounding whitespace) and rejects any other format or invalid calendar date. Pair it with `Rule::required()` when the field is mandatory; otherwise empty or `null` values pass validation.

## Render localized holiday banners in Oxblade

**Goal:** Show a localized holiday notice in a Blade template using Belgian Dutch by default and French when requested.

**Setup:** Enable the `oxblade` Cargo feature on `laravel-rust-holidays`.

```rust
use laravel_rust_holidays::{Holidays, blade};
use oxblade::engine::Environment;
use oxblade::loader::MemoryLoader;

fn render_banner() -> oxblade::error::Result<String> {
    let holidays = Holidays::new("BE", "nl_BE")
        .expect("valid provider and locale");
    let env = blade::register(Environment::builder(MemoryLoader::new()), holidays).build();
    env.render_str(
        "{{ holiday_name('2026-07-21') }} / {{ holiday_name('2026-07-21', 'BE', 'fr_BE') }}",
        Default::default(),
    )
}
```

**How it works and pitfalls:** Invalid date strings or unknown provider codes inside a Blade helper return an Oxblade `Render` error rather than silently returning `false`.
