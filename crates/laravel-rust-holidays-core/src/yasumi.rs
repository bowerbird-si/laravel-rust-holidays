//! Top-level Yasumi factory and working-day traversal helpers.
//!
//! PHP equivalent: `Yasumi\Yasumi`.

use jiff::civil::Date;

use crate::calendar::{add_days, validate_year};
use crate::data::locales::AVAILABLE_LOCALES;
use crate::data::providers::PROVIDERS;
use crate::error::HolidaysError;
use crate::holiday::DEFAULT_LOCALE;
use crate::provider::{HolidayCalendar, ProviderBuilder, weekend_days_for_iso};
use crate::providers::populate_provider;
use crate::translations::validate_locale;

/// Inclusive lower year bound supported by Yasumi (`1000`).
///
/// PHP equivalent: `Yasumi::YEAR_LOWER_BOUND`.
pub const YEAR_LOWER_BOUND: i32 = 1000;

/// Inclusive upper year bound supported by Yasumi (`9999`).
///
/// PHP equivalent: `Yasumi::YEAR_UPPER_BOUND`.
pub const YEAR_UPPER_BOUND: i32 = 9999;

/// Entry point for creating holiday providers and computing working days.
///
/// PHP equivalent: `Yasumi\Yasumi`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Yasumi;

impl Yasumi {
    /// Creates a holiday calendar for `provider` (for example `"Belgium"`, `"Germany/Bavaria"`,
    /// `"Germany\\Bavaria"`, or `"Czechia"`), `year`, and optional `locale` (defaulting to
    /// `"en_US"`).
    ///
    /// PHP equivalent: `Yasumi::create($class, $year, $locale = 'en_US')`.
    ///
    /// # Errors
    ///
    /// Returns:
    /// - [`HolidaysError::ProviderNotFound`] if `provider` is unknown or `"AbstractProvider"`;
    /// - [`HolidaysError::InvalidYear`] if `year` is outside `1000..=9999`;
    /// - [`HolidaysError::UnknownLocale`] if `locale` is not a valid Yasumi locale.
    pub fn create(provider: &str, year: i32, locale: Option<&str>) -> Result<HolidayCalendar, HolidaysError> {
        let normalized = provider.replace('\\', "/");
        if normalized == "AbstractProvider" {
            return Err(HolidaysError::ProviderNotFound {
                name: provider.to_string(),
            });
        }

        let Some(iso_code) = resolve_iso_for_name(&normalized) else {
            return Err(HolidaysError::ProviderNotFound {
                name: provider.to_string(),
            });
        };

        validate_year(year)?;
        let locale = locale.unwrap_or(DEFAULT_LOCALE);
        validate_locale(locale)?;

        let mut builder = ProviderBuilder::new(&normalized, iso_code, year, locale);
        populate_provider(&normalized, &mut builder)?;
        Ok(HolidayCalendar::from_builder(builder))
    }

    /// Creates a holiday calendar from an ISO 3166-2 code (for example `"BE"`, `"DE-BY"`, or
    /// `"AU-TAS-NW-CH"`).
    ///
    /// PHP equivalent: `Yasumi::createByISO3166_2($isoCode, $year, $locale = 'en_US')`.
    ///
    /// # Errors
    ///
    /// Returns [`HolidaysError::ProviderNotFound`] if `iso_code` is not mapped, or propagates
    /// year/locale validation errors.
    pub fn create_by_iso3166_2(
        iso_code: &str,
        year: i32,
        locale: Option<&str>,
    ) -> Result<HolidayCalendar, HolidaysError> {
        let Ok(idx) = PROVIDERS.binary_search_by_key(&iso_code, |&(code, _)| code) else {
            return Err(HolidaysError::ProviderNotFound {
                name: iso_code.to_string(),
            });
        };
        let provider_name = PROVIDERS[idx].1;
        Self::create(provider_name, year, locale)
    }

    /// Returns all ISO 3166-2 code to provider name mappings (159 entries, sorted by ISO code).
    ///
    /// PHP equivalent: `Yasumi::getProviders()`.
    #[must_use]
    pub const fn providers() -> &'static [(&'static str, &'static str)] {
        PROVIDERS
    }

    /// Returns all supported locale identifiers (745 entries, sorted lexicographically).
    ///
    /// PHP equivalent: `Yasumi::getAvailableLocales()`.
    #[must_use]
    pub const fn available_locales() -> &'static [&'static str] {
        AVAILABLE_LOCALES
    }

    /// Returns the weekend weekday indices (`0 = Sunday` .. `6 = Saturday`) for an ISO 3166-2 code.
    ///
    /// PHP equivalent: `AbstractProvider::WEEKEND_DATA`.
    #[must_use]
    pub fn weekend_days(iso_code: &str) -> &'static [u8] {
        weekend_days_for_iso(iso_code)
    }

    /// Finds the `working_days`-th working day strictly after `start_date` for `provider`,
    /// skipping both holidays and weekends (crossing year boundaries as needed).
    ///
    /// When `working_days == 0`, returns `start_date` unchanged (matching PHP Yasumi).
    /// Matches upstream `azuyalabs/yasumi` 2.13.0 (`azuyalabs/yasumi#444`): each stepped date
    /// queries only that date's calendar year.
    ///
    /// PHP equivalent: `Yasumi::nextWorkingDay($class, $startDate, $workingDays = 1)`.
    ///
    /// # Errors
    ///
    /// Returns [`HolidaysError::ProviderNotFound`] if `provider` is unknown, or
    /// [`HolidaysError::InvalidYear`] if traversal crosses outside `1000..=9999`.
    pub fn next_working_day(
        provider: &str,
        start_date: Date,
        working_days: u32,
    ) -> Result<Date, HolidaysError> {
        step_working_day(provider, start_date, working_days, 1)
    }

    /// Finds the `working_days`-th working day strictly before `start_date` for `provider`,
    /// skipping both holidays and weekends (crossing year boundaries as needed).
    ///
    /// When `working_days == 0`, returns `start_date` unchanged (matching PHP Yasumi).
    /// Matches upstream `azuyalabs/yasumi` 2.13.0 (`azuyalabs/yasumi#444`): each stepped date
    /// queries only that date's calendar year.
    ///
    /// PHP equivalent: `Yasumi::prevWorkingDay($class, $startDate, $workingDays = 1)`.
    ///
    /// # Errors
    ///
    /// Returns [`HolidaysError::ProviderNotFound`] if `provider` is unknown, or
    /// [`HolidaysError::InvalidYear`] if traversal crosses outside `1000..=9999`.
    pub fn prev_working_day(
        provider: &str,
        start_date: Date,
        working_days: u32,
    ) -> Result<Date, HolidaysError> {
        step_working_day(provider, start_date, working_days, -1)
    }
}

fn step_working_day(
    provider: &str,
    start_date: Date,
    mut remaining: u32,
    step: i64,
) -> Result<Date, HolidaysError> {
    let mut date = start_date;
    let mut cal: Option<HolidayCalendar> = None;

    while remaining > 0 {
        if step > 0 && date == Date::constant(9999, 12, 31) {
            return Err(HolidaysError::InvalidYear {
                year: 10_000,
                min: YEAR_LOWER_BOUND,
                max: YEAR_UPPER_BOUND,
            });
        }
        if step < 0 && date == Date::constant(1000, 1, 1) {
            return Err(HolidaysError::InvalidYear {
                year: 999,
                min: YEAR_LOWER_BOUND,
                max: YEAR_UPPER_BOUND,
            });
        }
        date = add_days(date, step)?;
        let year = i32::from(date.year());
        let needs_reload = cal.as_ref().is_none_or(|c| c.year() != year);
        if needs_reload {
            cal = Some(Yasumi::create(provider, year, None)?);
        }
        if cal.as_ref().is_some_and(|c| c.is_working_day(date)) {
            remaining -= 1;
        }
    }

    Ok(date)
}

pub(crate) fn resolve_iso_for_name(normalized_name: &str) -> Option<&'static str> {
    if normalized_name == "Czechia" {
        return Some("CZ");
    }
    for &(iso, name) in PROVIDERS {
        if name == normalized_name {
            return Some(iso);
        }
    }
    None
}
