//! Application configuration for `laravel-rust-holidays`.

use laravel::config::Section;
use laravel_rust_holidays_core::{DEFAULT_LOCALE, HolidaysError, validate_locale};

use crate::service::resolve_provider_name;

/// Default holiday provider when `HOLIDAYS_PROVIDER` is unset (`"USA"`).
pub const DEFAULT_PROVIDER: &str = "USA";

/// Application settings for public holidays, read from `HOLIDAYS_*` environment variables.
///
/// Both canonical provider names (`"Belgium"`, `"Germany/Bavaria"`) and ISO 3166-2 codes
/// (`"BE"`, `"DE-BY"`) are accepted for [`Self::provider`].
///
/// ```
/// use laravel::Application;
/// use laravel_rust_holidays::HolidaysConfig;
///
/// let _builder = Application::configure().with_config(|config, _env| {
///     let holidays = config.section_mut::<HolidaysConfig>();
///     holidays.provider = "BE".to_string();
///     holidays.locale = "nl_BE".to_string();
/// });
/// ```
#[derive(Debug, Clone, Section, Eq, PartialEq)]
#[non_exhaustive]
pub struct HolidaysConfig {
    /// Default holiday provider name or ISO 3166-2 code (`HOLIDAYS_PROVIDER`, default `"USA"`).
    #[env("HOLIDAYS_PROVIDER", default = DEFAULT_PROVIDER.to_owned())]
    pub provider: String,

    /// Default display locale for localized holiday names (`HOLIDAYS_LOCALE`, default `"en_US"`).
    #[env("HOLIDAYS_LOCALE", default = DEFAULT_LOCALE.to_owned())]
    pub locale: String,
}

impl HolidaysConfig {
    /// Validates that [`Self::provider`] resolves to a supported Yasumi provider and
    /// [`Self::locale`] is a supported Yasumi locale.
    ///
    /// # Errors
    ///
    /// Returns [`HolidaysError::ProviderNotFound`] or [`HolidaysError::UnknownLocale`].
    pub fn validate(&self) -> Result<(), HolidaysError> {
        let _ = resolve_provider_name(&self.provider)?;
        validate_locale(&self.locale)?;
        Ok(())
    }
}
