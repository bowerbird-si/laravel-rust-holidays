//! Facade-style holiday service configured with a default country/sub-region and locale.

use std::collections::BTreeSet;

use jiff::civil::Date;
use laravel_rust_holidays_core::calendar::add_days;
use laravel_rust_holidays_core::{
    Holiday, HolidayCalendar, HolidayList, HolidaysError, YEAR_LOWER_BOUND, YEAR_UPPER_BOUND, Yasumi,
    validate_locale,
};

use crate::config::HolidaysConfig;

/// Resolves either a canonical Yasumi provider name (`"Belgium"`, `"Germany/Bavaria"`,
/// `"Germany\\Bavaria"`, `"Czechia"`) or an ISO 3166-2 code (`"BE"`, `"DE-BY"`, `"AU-TAS-NW-CH"`)
/// into the canonical Yasumi provider name.
///
/// # Errors
///
/// Returns [`HolidaysError::ProviderNotFound`] when the input matches neither an ISO 3166-2 code
/// nor a built-in Yasumi provider name.
pub fn resolve_provider_name(provider_or_iso: &str) -> Result<String, HolidaysError> {
    let trimmed = provider_or_iso.trim();
    if trimmed.is_empty() {
        return Err(HolidaysError::ProviderNotFound {
            name: provider_or_iso.to_string(),
        });
    }

    if let Ok(idx) = Yasumi::providers().binary_search_by_key(&trimmed, |&(iso, _)| iso) {
        return Ok(Yasumi::providers()[idx].1.to_string());
    }

    let normalized = trimmed.replace('\\', "/");
    if normalized == "Czechia" {
        return Ok(normalized);
    }
    if Yasumi::providers().iter().any(|&(_, name)| name == normalized) {
        return Ok(normalized);
    }

    Err(HolidaysError::ProviderNotFound {
        name: provider_or_iso.to_string(),
    })
}

/// Facade-style holiday service bound to a default country/sub-region provider and locale.
///
/// Accepts either canonical Yasumi provider names (`"Belgium"`, `"Germany/Bavaria"`) or
/// ISO 3166-2 codes (`"BE"`, `"DE-BY"`). Point and range queries automatically check `year + 1`
/// on December 31 so cross-year substitute holidays (such as USA's observed New Year's Day on
/// December 31 when January 1 falls on Saturday) are never missed.
///
/// ```
/// use laravel_rust_holidays::{Holidays, jiff::civil::date};
///
/// let holidays = Holidays::new("BE", "nl_BE")?;
/// assert!(holidays.is_holiday(date(2026, 7, 21))?);
/// assert_eq!(
///     holidays.holiday_name(date(2026, 7, 21))?,
///     Some("Nationale feestdag".to_string())
/// );
/// # Ok::<(), laravel_rust_holidays::HolidaysError>(())
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Holidays {
    provider: String,
    locale: String,
}

impl Holidays {
    /// Creates a new `Holidays` service with the given default provider (name or ISO 3166-2 code)
    /// and locale.
    ///
    /// # Errors
    ///
    /// Returns [`HolidaysError::ProviderNotFound`] or [`HolidaysError::UnknownLocale`].
    pub fn new(provider_or_iso: &str, locale: &str) -> Result<Self, HolidaysError> {
        let provider = resolve_provider_name(provider_or_iso)?;
        validate_locale(locale)?;
        Ok(Self {
            provider,
            locale: locale.to_string(),
        })
    }

    /// Creates a `Holidays` service from a [`HolidaysConfig`] section.
    ///
    /// # Errors
    ///
    /// Returns [`HolidaysError::ProviderNotFound`] or [`HolidaysError::UnknownLocale`] if the
    /// configured provider or locale is invalid.
    pub fn from_config(config: &HolidaysConfig) -> Result<Self, HolidaysError> {
        Self::new(&config.provider, &config.locale)
    }

    /// Returns the resolved canonical default provider name (for example `"Belgium"`).
    #[must_use]
    pub fn default_provider(&self) -> &str {
        &self.provider
    }

    /// Returns the configured default display locale (for example `"nl_BE"`).
    #[must_use]
    pub fn default_locale(&self) -> &str {
        &self.locale
    }

    /// Builds the [`HolidayCalendar`] for `year` using this service's default provider and locale.
    ///
    /// PHP equivalent: `Yasumi::create($defaultProvider, $year, $defaultLocale)`.
    ///
    /// # Errors
    ///
    /// Returns [`HolidaysError::InvalidYear`] if `year` is outside `1000..=9999`.
    pub fn calendar(&self, year: i32) -> Result<HolidayCalendar, HolidaysError> {
        Yasumi::create(&self.provider, year, Some(&self.locale))
    }

    /// Builds a [`HolidayCalendar`] for an explicit provider name or ISO 3166-2 code, `year`,
    /// and optional `locale` (defaulting to this service's configured locale).
    ///
    /// PHP equivalent: `Yasumi::create(...)` / `Yasumi::createByISO3166_2(...)`.
    ///
    /// # Errors
    ///
    /// Returns an error if the provider, year, or locale is invalid.
    pub fn calendar_for(
        &self,
        provider_or_iso: &str,
        year: i32,
        locale: Option<&str>,
    ) -> Result<HolidayCalendar, HolidaysError> {
        let provider = resolve_provider_name(provider_or_iso)?;
        let locale = locale.unwrap_or(&self.locale);
        Yasumi::create(&provider, year, Some(locale))
    }

    /// Returns all holidays falling on `date` for `provider_or_iso` and optional `locale`,
    /// including cross-year substitute holidays on December 31 (for example USA observed New Year's
    /// Day defined in `year + 1`).
    ///
    /// # Errors
    ///
    /// Returns an error if `provider_or_iso`, `locale`, or `date.year()` is invalid.
    pub fn holidays_on_in(
        &self,
        provider_or_iso: &str,
        date: Date,
        locale: Option<&str>,
    ) -> Result<HolidayList, HolidaysError> {
        let provider = resolve_provider_name(provider_or_iso)?;
        let locale = locale.unwrap_or(&self.locale);
        let year = i32::from(date.year());

        let cal = Yasumi::create(&provider, year, Some(locale))?;
        let mut combined: Vec<Holiday> = cal.on(date).into_vec();

        if date.month() == 12 && date.day() == 31 && year < YEAR_UPPER_BOUND {
            let next_cal = Yasumi::create(&provider, year + 1, Some(locale))?;
            let mut seen: BTreeSet<(String, Date)> =
                combined.iter().map(|h| (h.key().to_string(), h.date())).collect();
            for h in next_cal.on(date) {
                if seen.insert((h.key().to_string(), h.date())) {
                    combined.push(h);
                }
            }
        }

        Ok(HolidayList::new(combined))
    }

    /// Returns `true` if `date` is a holiday for this service's default provider, including
    /// cross-year December 31 substitute holidays.
    ///
    /// # Errors
    ///
    /// Returns [`HolidaysError::InvalidYear`] if `date.year()` is outside `1000..=9999`.
    pub fn is_holiday(&self, date: Date) -> Result<bool, HolidaysError> {
        self.is_holiday_in(&self.provider, date)
    }

    /// Returns `true` if `date` is a holiday for `provider_or_iso`, including cross-year
    /// December 31 substitute holidays.
    ///
    /// # Errors
    ///
    /// Returns an error if `provider_or_iso` is unknown or `date.year()` is out of range.
    pub fn is_holiday_in(&self, provider_or_iso: &str, date: Date) -> Result<bool, HolidaysError> {
        Ok(!self.holidays_on_in(provider_or_iso, date, None)?.is_empty())
    }

    /// Returns `true` if `date` is a weekend day for this service's default provider.
    ///
    /// # Errors
    ///
    /// Returns [`HolidaysError::InvalidYear`] if `date.year()` is outside `1000..=9999`.
    pub fn is_weekend_day(&self, date: Date) -> Result<bool, HolidaysError> {
        Ok(self.calendar(i32::from(date.year()))?.is_weekend_day(date))
    }

    /// Returns `true` if `date` is a working day (neither holiday nor weekend) for this service's
    /// default provider, accounting for cross-year December 31 substitute holidays.
    ///
    /// # Errors
    ///
    /// Returns [`HolidaysError::InvalidYear`] if `date.year()` is outside `1000..=9999`.
    pub fn is_working_day(&self, date: Date) -> Result<bool, HolidaysError> {
        self.is_working_day_in(&self.provider, date)
    }

    /// Returns `true` if `date` is a working day for `provider_or_iso`, accounting for cross-year
    /// December 31 substitute holidays.
    ///
    /// # Errors
    ///
    /// Returns an error if `provider_or_iso` is unknown or `date.year()` is out of range.
    pub fn is_working_day_in(&self, provider_or_iso: &str, date: Date) -> Result<bool, HolidaysError> {
        let cal = self.calendar_for(provider_or_iso, i32::from(date.year()), None)?;
        if cal.is_weekend_day(date) {
            return Ok(false);
        }
        Ok(!self.is_holiday_in(provider_or_iso, date)?)
    }

    /// Finds the `working_days`-th working day after `start_date` using the default provider,
    /// accounting for cross-year December 31 substitute holidays.
    ///
    /// PHP equivalent: `Yasumi::nextWorkingDay($defaultProvider, $startDate, $workingDays)`.
    ///
    /// # Errors
    ///
    /// Returns [`HolidaysError::InvalidYear`] if traversal leaves `1000..=9999`.
    pub fn next_working_day(&self, start_date: Date, working_days: u32) -> Result<Date, HolidaysError> {
        self.step_working_day(start_date, working_days, 1)
    }

    /// Finds the `working_days`-th working day before `start_date` using the default provider,
    /// accounting for cross-year December 31 substitute holidays.
    ///
    /// PHP equivalent: `Yasumi::prevWorkingDay($defaultProvider, $startDate, $workingDays)`.
    ///
    /// # Errors
    ///
    /// Returns [`HolidaysError::InvalidYear`] if traversal leaves `1000..=9999`.
    pub fn prev_working_day(&self, start_date: Date, working_days: u32) -> Result<Date, HolidaysError> {
        self.step_working_day(start_date, working_days, -1)
    }

    fn step_working_day(
        &self,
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
            if cal.as_ref().is_none_or(|c| c.year() != year) {
                cal = Some(self.calendar(year)?);
            }
            let mut working = cal.as_ref().is_some_and(|c| c.is_working_day(date));
            if working && date.month() == 12 && date.day() == 31 && year < YEAR_UPPER_BOUND {
                let next_cal = self.calendar(year + 1)?;
                if next_cal.is_holiday(date) {
                    working = false;
                }
            }
            if working {
                remaining -= 1;
            }
        }

        Ok(date)
    }

    /// Returns all holidays falling on `date` for this service's default provider and locale,
    /// including cross-year December 31 substitute holidays.
    ///
    /// # Errors
    ///
    /// Returns [`HolidaysError::InvalidYear`] if `date.year()` is outside `1000..=9999`.
    pub fn holidays_on(&self, date: Date) -> Result<HolidayList, HolidaysError> {
        self.holidays_on_in(&self.provider, date, None)
    }

    /// Returns the localized name of the first holiday falling on `date`, or `None` if `date` is
    /// not a holiday.
    ///
    /// # Errors
    ///
    /// Returns [`HolidaysError::InvalidYear`] if `date.year()` is outside `1000..=9999`.
    pub fn holiday_name(&self, date: Date) -> Result<Option<String>, HolidaysError> {
        let list = self.holidays_on(date)?;
        Ok(list.as_slice().first().map(Holiday::name))
    }

    /// Returns all holidays falling between `start` and `end` (supporting ranges that span
    /// multiple calendar years and cross-year December 31 substitute holidays) using the default
    /// provider and locale.
    ///
    /// # Errors
    ///
    /// Returns [`HolidaysError::InvalidArgument`] if `start > end`, or
    /// [`HolidaysError::InvalidYear`] if either year is outside `1000..=9999`.
    pub fn holidays_between(
        &self,
        start: Date,
        end: Date,
        inclusive: bool,
    ) -> Result<HolidayList, HolidaysError> {
        if start > end {
            return Err(HolidaysError::InvalidArgument {
                message: "Start date must be a date before the end date.".to_string(),
            });
        }
        let start_year = i32::from(start.year());
        let mut last_year = i32::from(end.year());
        if end.month() == 12 && end.day() == 31 && last_year < YEAR_UPPER_BOUND {
            last_year += 1;
        }
        let mut combined = Vec::new();
        let mut seen: BTreeSet<(String, Date)> = BTreeSet::new();
        for year in start_year..=last_year {
            let cal = self.calendar(year)?;
            for h in cal.between(start, end, inclusive)? {
                if seen.insert((h.key().to_string(), h.date())) {
                    combined.push(h);
                }
            }
        }
        combined.sort_by_key(Holiday::date);
        Ok(HolidayList::new(combined))
    }
}
