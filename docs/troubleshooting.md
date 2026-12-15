# Troubleshooting

Diagnose common errors returned by `laravel-rust-holidays`, locale fallback surprises, substitute-day edge cases, and year-range limits.

## `HolidaysError::ProviderNotFound`

- **Symptom:** `Yasumi::create("BE", 2026, None)` returns `Err(HolidaysError::ProviderNotFound { name: "BE" })`.
- **Cause:** `Yasumi::create` takes a provider name (`"Belgium"`, `"Germany/Bavaria"`, `"Czechia"`), matching PHP `Yasumi::create()`. ISO 3166-2 codes require `Yasumi::create_by_iso3166_2("BE", ...)` or the adapter's `Holidays::new("BE", ...)`.
- **Fix:** Call `Yasumi::create_by_iso3166_2("BE", 2026, None)` in the core crate, or use `Holidays` / `resolve_provider_name` in the Laravel adapter (which accepts both names and ISO 3166-2 codes).

## `HolidaysError::UnknownLocale`

- **Symptom:** Passing `"nl-BE"` (with a hyphen) returns `Err(HolidaysError::UnknownLocale { locale: "nl-BE" })`.
- **Cause:** Yasumi locale identifiers use underscores (`"nl_BE"`, `"fr_BE"`, `"en_US"`), matching PHP's `data/locales.php`.
- **Fix:** Pass underscore-separated locale tags from `Yasumi::available_locales()`.

## `HolidaysError::MissingTranslation`

- **Symptom:** `holiday.name_in(&["ja_JP"])` returns `Err(HolidaysError::MissingTranslation { .. })`, even though `holiday.name()` succeeds.
- **Cause:** Matching PHP `Holiday::getName($locales)`, passing a non-empty locale slice disables the automatic fallback to `en_US` and `_key`.
- **Fix:** Include `"en_US"` or `LOCALE_KEY` (`"_key"`) at the end of your slice (`holiday.name_in(&["ja_JP", "en_US", LOCALE_KEY])`), or call `holiday.name()` to use the display locale with default fallback.

## `HolidaysError::InvalidYear`

- **Symptom:** Querying year `999`, `10000`, or traversing working days past `9999-12-31` returns `Err(HolidaysError::InvalidYear { .. })`.
- **Cause:** Yasumi restricts calendar construction to `1000..=9999`.
- **Fix:** Clamp or validate user-supplied years to `YEAR_LOWER_BOUND..=YEAR_UPPER_BOUND` before calling `Yasumi::create`.

## Why does `USA` 2022 contain a date in 2021?

- **Symptom:** `Yasumi::create("USA", 2022, None)` contains `substituteHoliday:newYearsDay` dated `2021-12-31`, while `Yasumi::create("USA", 2021, None)` does not.
- **Cause:** When January 1 falls on a Saturday, US federal law observes New Year's Day on the preceding Friday (December 31). Yasumi attaches that substitute holiday to the year being observed (`2022`). Core `Yasumi::next_working_day` and `prev_working_day` match upstream `azuyalabs/yasumi` 2.13.0 ([azuyalabs/yasumi#444](https://github.com/azuyalabs/yasumi/issues/444)) by inspecting only the stepped date's own calendar year.
- **Fix:** Use the Laravel adapter's `Holidays` service, validation rules (`WorkingDay`, `NotHoliday`, `HolidayDate`), free helpers, or Oxblade helpers, which automatically check `year + 1` on December 31 for point queries, range queries, and working-day traversal.

## Why is `calendar.len()` larger than `calendar.count()`?

- **Symptom:** For `USA` 2026, `cal.len()` is greater than `cal.count()`.
- **Cause:** Matching PHP `AbstractProvider::count()`, `count()` deduplicates `SubstituteHoliday` entries against the base holiday they substitute, whereas `len()` returns the total number of `Holiday` items in the slice.
- **Fix:** Use `count()` for unique holiday counts matching PHP's `count($provider)`, and `len()` for the raw slice length.

## Why are Islamic holidays absent in Iran, Kenya, Turkey, or Uzbekistan?

- **Symptom:** Eid al-Fitr and Eid al-Adha do not appear in those providers.
- **Cause:** Upstream `azuyalabs/yasumi` 2.13.0 does not yet implement lunar Hijri holiday calculations for those providers. See [Calendar calculation methods](../design/calculations.md) for the exact scope and accuracy ranges.
