//! Service provider registering [`HolidaysConfig`], [`Holidays`], and optional Oxblade helpers.

use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;

use crate::config::HolidaysConfig;
use crate::service::Holidays;

/// Registers the `holidays` configuration section, the [`Holidays`] singleton service, and
/// (with the `oxblade` feature enabled) the Blade holiday helpers.
///
/// Invalid `HOLIDAYS_PROVIDER` or `HOLIDAYS_LOCALE` settings fail during application boot.
///
/// ```
/// use laravel::Application;
/// use laravel_rust_holidays::HolidaysServiceProvider;
///
/// let _builder = Application::configure().with_providers(|providers| {
///     providers.add(HolidaysServiceProvider::new().provider("BE").locale("nl_BE"));
/// });
/// ```
#[derive(Debug, Clone, Default, Eq, PartialEq)]
#[non_exhaustive]
pub struct HolidaysServiceProvider {
    provider: Option<String>,
    locale: Option<String>,
}

impl HolidaysServiceProvider {
    /// Creates a provider that reads `HOLIDAYS_PROVIDER` and `HOLIDAYS_LOCALE` from
    /// [`HolidaysConfig`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Overrides the default provider name or ISO 3166-2 code (for example `"BE"` or
    /// `"Germany/Bavaria"`).
    #[must_use]
    pub fn provider(mut self, provider_or_iso: impl Into<String>) -> Self {
        self.provider = Some(provider_or_iso.into());
        self
    }

    /// Overrides the default display locale (for example `"nl_BE"`).
    #[must_use]
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    fn effective_config(&self, config: &Config) -> HolidaysConfig {
        let mut section = config.section::<HolidaysConfig>().clone();
        if let Some(provider) = &self.provider {
            section.provider.clone_from(provider);
        }
        if let Some(locale) = &self.locale {
            section.locale.clone_from(locale);
        }
        section
    }
}

impl ServiceProvider for HolidaysServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);

        #[cfg(feature = "oxblade")]
        {
            let overrides = self.clone();
            oxblade_laravel::try_register_blade_extensions(config, move |builder, cfg| {
                let effective = overrides.effective_config(cfg);
                let holidays = Holidays::from_config(&effective).map_err(|err| {
                    oxblade::error::Error::new(oxblade::error::ErrorKind::Render, err.to_string(), None)
                })?;
                Ok(crate::blade::register(builder, holidays))
            });
        }
    }

    fn register(&self, app: &mut Registrar) {
        let overrides = self.clone();
        app.singleton(move |app: Container| {
            let overrides = overrides.clone();
            async move {
                let effective = overrides.effective_config(app.config());
                Holidays::from_config(&effective).map_err(|err| laravel::abort_with(500, err.to_string()))
            }
        });
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        app.resolve::<Holidays>().await?;
        Ok(())
    }
}
