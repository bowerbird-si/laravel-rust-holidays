//! Laravel validation rules for working days and public holidays.

use jiff::civil::Date;
use laravel::context::Context;
use laravel::validation::{Field, Rule, RuleError, ValidationRule};
use laravel_rust_holidays_core::{DEFAULT_LOCALE, HolidayType};

use crate::config::DEFAULT_PROVIDER;
use crate::service::Holidays;

/// Default validation failure message for [`WorkingDay`].
pub const DEFAULT_WORKING_DAY_MESSAGE: &str = "The :attribute must be a working day.";

/// Default validation failure message for [`NotHoliday`].
pub const DEFAULT_NOT_HOLIDAY_MESSAGE: &str = "The :attribute must not be a public holiday.";

/// Default validation failure message for [`HolidayDate`].
pub const DEFAULT_HOLIDAY_DATE_MESSAGE: &str = "The :attribute must be a public holiday.";

async fn resolve_service(provider_override: Option<&str>) -> Option<Holidays> {
    if let Some(provider) = provider_override {
        return Holidays::new(provider, DEFAULT_LOCALE).ok();
    }
    if Context::current().is_some()
        && let Ok(service) = laravel::resolve::<Holidays>().await
    {
        return Some((*service).clone());
    }
    Holidays::new(DEFAULT_PROVIDER, DEFAULT_LOCALE).ok()
}

fn parse_civil_date(raw: &str) -> Option<Date> {
    let trimmed = raw.trim();
    if trimmed.len() != 10 {
        return None;
    }
    trimmed.parse::<Date>().ok()
}

/// Validation rule asserting that a `YYYY-MM-DD` date field is a working day (neither a weekend
/// nor a public holiday).
///
/// Uses the application's [`Holidays`] service when available, or an explicit `.provider(...)`
/// override. Empty or `null` values pass unless paired with `Rule::required()`.
///
/// ```
/// use laravel::validation::{Rule, Rules};
/// use laravel_rust_holidays::WorkingDay;
///
/// let _rules = Rules::new().field("delivery_date", [
///     Rule::required(),
///     WorkingDay::new().provider("BE").into(),
/// ]);
/// ```
#[derive(Debug, Clone, Default)]
pub struct WorkingDay {
    provider: Option<String>,
    message: Option<String>,
}

impl WorkingDay {
    /// Creates a `WorkingDay` rule using the application's configured provider (or `"USA"` outside
    /// a request/application context).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Overrides the country/sub-region provider name or ISO 3166-2 code for this rule.
    #[must_use]
    pub fn provider(mut self, provider_or_iso: impl Into<String>) -> Self {
        self.provider = Some(provider_or_iso.into());
        self
    }

    /// Overrides the validation failure message template while keeping the builder type.
    #[must_use]
    pub fn with_message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }

    /// Overrides the validation failure message and converts into a Laravel [`Rule`].
    #[must_use]
    pub fn message(self, message: impl Into<String>) -> Rule {
        Rule::from(self).message(message)
    }
}

impl ValidationRule for WorkingDay {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(value) = field.value.filter(|v| !v.is_null()) else {
            return Ok(());
        };
        let Some(text) = value.as_str() else {
            return Err(field.reject(self.message.as_deref().unwrap_or(DEFAULT_WORKING_DAY_MESSAGE)));
        };
        if text.is_empty() {
            return Ok(());
        }

        if let Some(date) = parse_civil_date(text)
            && let Some(service) = resolve_service(self.provider.as_deref()).await
            && service.is_working_day(date).unwrap_or(false)
        {
            return Ok(());
        }

        Err(field.reject(self.message.as_deref().unwrap_or(DEFAULT_WORKING_DAY_MESSAGE)))
    }
}

impl From<WorkingDay> for Rule {
    fn from(rule: WorkingDay) -> Self {
        Self::custom(rule)
    }
}

/// Validation rule asserting that a `YYYY-MM-DD` date field does not fall on a public holiday.
///
/// Unlike [`WorkingDay`], non-holiday weekend days pass this rule. Empty or `null` values pass
/// unless paired with `Rule::required()`.
#[derive(Debug, Clone, Default)]
pub struct NotHoliday {
    provider: Option<String>,
    holiday_type: Option<HolidayType>,
    message: Option<String>,
}

impl NotHoliday {
    /// Creates a `NotHoliday` rule using the application's configured provider.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Overrides the country/sub-region provider name or ISO 3166-2 code for this rule.
    #[must_use]
    pub fn provider(mut self, provider_or_iso: impl Into<String>) -> Self {
        self.provider = Some(provider_or_iso.into());
        self
    }

    /// Restricts the check to holidays of a specific [`HolidayType`] (for example
    /// [`HolidayType::Official`]).
    #[must_use]
    pub const fn holiday_type(mut self, holiday_type: HolidayType) -> Self {
        self.holiday_type = Some(holiday_type);
        self
    }

    /// Overrides the validation failure message template while keeping the builder type.
    #[must_use]
    pub fn with_message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }

    /// Overrides the validation failure message and converts into a Laravel [`Rule`].
    #[must_use]
    pub fn message(self, message: impl Into<String>) -> Rule {
        Rule::from(self).message(message)
    }
}

impl ValidationRule for NotHoliday {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(value) = field.value.filter(|v| !v.is_null()) else {
            return Ok(());
        };
        let Some(text) = value.as_str() else {
            return Err(field.reject(self.message.as_deref().unwrap_or(DEFAULT_NOT_HOLIDAY_MESSAGE)));
        };
        if text.is_empty() {
            return Ok(());
        }

        if let Some(date) = parse_civil_date(text)
            && let Some(service) = resolve_service(self.provider.as_deref()).await
            && let Ok(on_date) = service.holidays_on(date)
        {
            let matched = match self.holiday_type {
                Some(ty) => on_date.iter().any(|h| h.holiday_type() == ty),
                None => !on_date.is_empty(),
            };
            if !matched {
                return Ok(());
            }
        }

        Err(field.reject(self.message.as_deref().unwrap_or(DEFAULT_NOT_HOLIDAY_MESSAGE)))
    }
}

impl From<NotHoliday> for Rule {
    fn from(rule: NotHoliday) -> Self {
        Self::custom(rule)
    }
}

/// Validation rule asserting that a `YYYY-MM-DD` date field falls on a public holiday.
///
/// Empty or `null` values pass unless paired with `Rule::required()`.
#[derive(Debug, Clone, Default)]
pub struct HolidayDate {
    provider: Option<String>,
    holiday_type: Option<HolidayType>,
    message: Option<String>,
}

impl HolidayDate {
    /// Creates a `HolidayDate` rule using the application's configured provider.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Overrides the country/sub-region provider name or ISO 3166-2 code for this rule.
    #[must_use]
    pub fn provider(mut self, provider_or_iso: impl Into<String>) -> Self {
        self.provider = Some(provider_or_iso.into());
        self
    }

    /// Restricts the check to holidays of a specific [`HolidayType`].
    #[must_use]
    pub const fn holiday_type(mut self, holiday_type: HolidayType) -> Self {
        self.holiday_type = Some(holiday_type);
        self
    }

    /// Overrides the validation failure message template while keeping the builder type.
    #[must_use]
    pub fn with_message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }

    /// Overrides the validation failure message and converts into a Laravel [`Rule`].
    #[must_use]
    pub fn message(self, message: impl Into<String>) -> Rule {
        Rule::from(self).message(message)
    }
}

impl ValidationRule for HolidayDate {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(value) = field.value.filter(|v| !v.is_null()) else {
            return Ok(());
        };
        let Some(text) = value.as_str() else {
            return Err(field.reject(self.message.as_deref().unwrap_or(DEFAULT_HOLIDAY_DATE_MESSAGE)));
        };
        if text.is_empty() {
            return Ok(());
        }

        if let Some(date) = parse_civil_date(text)
            && let Some(service) = resolve_service(self.provider.as_deref()).await
            && let Ok(on_date) = service.holidays_on(date)
        {
            let matched = match self.holiday_type {
                Some(ty) => on_date.iter().any(|h| h.holiday_type() == ty),
                None => !on_date.is_empty(),
            };
            if matched {
                return Ok(());
            }
        }

        Err(field.reject(self.message.as_deref().unwrap_or(DEFAULT_HOLIDAY_DATE_MESSAGE)))
    }
}

impl From<HolidayDate> for Rule {
    fn from(rule: HolidayDate) -> Self {
        Self::custom(rule)
    }
}
