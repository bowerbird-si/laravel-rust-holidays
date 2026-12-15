//! Integration tests for the `laravel-rust-holidays` adapter crate.

use laravel::Application;
use laravel::config::Env;
use laravel::validation::{Rule, Rules, ValidationError};
use laravel_rust_holidays::jiff::civil::date;
use laravel_rust_holidays::{
    DEFAULT_LOCALE, DEFAULT_PROVIDER, HolidayDate, HolidayType, Holidays, HolidaysConfig, HolidaysError,
    HolidaysServiceProvider, NotHoliday, WorkingDay, helpers, resolve_provider_name,
};
use serde_json::{Map, Value, json};

#[test]
fn config_defaults_and_validation() {
    let cfg = HolidaysConfig::default();
    assert_eq!(cfg.provider, DEFAULT_PROVIDER);
    assert_eq!(cfg.locale, DEFAULT_LOCALE);
    assert!(cfg.validate().is_ok());

    let mut bad_prov = HolidaysConfig::default();
    bad_prov.provider = "Atlantis".to_string();
    assert!(matches!(
        bad_prov.validate(),
        Err(HolidaysError::ProviderNotFound { .. })
    ));

    let mut bad_loc = HolidaysConfig::default();
    bad_loc.locale = "xx_YY".to_string();
    assert!(matches!(
        bad_loc.validate(),
        Err(HolidaysError::UnknownLocale { .. })
    ));
}

#[test]
fn provider_resolution_and_facade_service() {
    assert_eq!(resolve_provider_name("BE").expect("BE"), "Belgium");
    assert_eq!(resolve_provider_name("DE-BY").expect("DE-BY"), "Germany/Bavaria");
    assert_eq!(
        resolve_provider_name("Germany\\Bavaria").expect("backslash"),
        "Germany/Bavaria"
    );
    assert_eq!(resolve_provider_name("Czechia").expect("Czechia"), "Czechia");
    assert!(resolve_provider_name("").is_err());

    let service = Holidays::new("BE", "nl_BE").expect("Belgium");
    assert_eq!(service.default_provider(), "Belgium");
    assert_eq!(service.default_locale(), "nl_BE");
    assert!(service.is_holiday(date(2026, 7, 21)).expect("is_holiday"));
    assert!(!service.is_working_day(date(2026, 7, 21)).expect("not working"));
    assert!(service.is_weekend_day(date(2026, 7, 19)).expect("Sunday"));
    assert_eq!(
        service.holiday_name(date(2026, 7, 21)).expect("name"),
        Some("Nationale feestdag".to_string())
    );
    assert_eq!(service.holiday_name(date(2026, 7, 22)).expect("none"), None);
    assert_eq!(
        service
            .next_working_day(date(2026, 7, 20), 1)
            .expect("next_working_day"),
        date(2026, 7, 22)
    );
    assert_eq!(
        service
            .prev_working_day(date(2026, 7, 22), 1)
            .expect("prev_working_day"),
        date(2026, 7, 20)
    );

    // Multi-year between query across New Year's boundary (Christmas 2025 -> New Year 2026)
    let span = service
        .holidays_between(date(2025, 12, 25), date(2026, 1, 1), true)
        .expect("multi-year between");
    assert_eq!(span.count(), 2);
    assert_eq!(span.as_slice()[0].date(), date(2025, 12, 25));
    assert_eq!(span.as_slice()[1].date(), date(2026, 1, 1));
}

#[test]
fn free_helpers_work_without_container() {
    assert!(helpers::is_holiday("BE", date(2026, 7, 21)).expect("holiday"));
    assert!(!helpers::is_working_day("BE", date(2026, 7, 21)).expect("working"));
    assert_eq!(
        helpers::holiday_name("BE", date(2026, 7, 21), Some("fr_BE")).expect("name"),
        Some("Fête nationale".to_string())
    );
    assert_eq!(
        helpers::next_working_day("BE", date(2025, 12, 31), 1).expect("next"),
        date(2026, 1, 2)
    );
    assert_eq!(
        helpers::prev_working_day("BE", date(2026, 1, 2), 1).expect("prev"),
        date(2025, 12, 31)
    );
}

#[tokio::test]
async fn service_provider_registers_and_validates_config() {
    let app = Application::configure()
        .replace_env(Env::default())
        .with_providers(|providers| {
            providers.add(HolidaysServiceProvider::new().provider("BE").locale("nl_BE"));
        })
        .create();

    app.boot().await.expect("app boots cleanly");

    app.scope(async || {
        let holidays = laravel::resolve::<Holidays>().await.expect("Holidays resolved");
        assert_eq!(holidays.default_provider(), "Belgium");
        assert_eq!(holidays.default_locale(), "nl_BE");

        // Rules without explicit `.provider(...)` pick up the container's configured BE provider.
        let rules = Rules::new().field("day", [Rule::required(), WorkingDay::new().into()]);
        let ok = Map::from_iter([("day".into(), json!("2026-07-22"))]);
        assert!(rules.validate(&ok).await.is_ok());

        let holiday = Map::from_iter([("day".into(), json!("2026-07-21"))]);
        assert!(rules.validate(&holiday).await.is_err());
    })
    .await;

    let bad_app = Application::configure()
        .replace_env(Env::default())
        .with_providers(|providers| {
            providers.add(HolidaysServiceProvider::new().provider("Atlantis"));
        })
        .create();
    assert!(bad_app.boot().await.is_err());
}

#[tokio::test]
async fn validation_rules_enforce_working_day_and_holidays() {
    let rules = Rules::new()
        .field(
            "delivery_date",
            [Rule::required(), WorkingDay::new().provider("BE").into()],
        )
        .field(
            "booking_date",
            [Rule::required(), NotHoliday::new().provider("BE").into()],
        )
        .field(
            "holiday_date",
            [
                Rule::required(),
                HolidayDate::new()
                    .provider("BE")
                    .holiday_type(HolidayType::Official)
                    .into(),
            ],
        );

    // 2026-07-22 is Wednesday (working day), 2026-07-19 is Sunday (not a holiday), 2026-07-21 is Official Belgian National Day.
    let ok_input: Map<String, Value> = Map::from_iter([
        ("delivery_date".into(), json!("2026-07-22")),
        ("booking_date".into(), json!("2026-07-19")),
        ("holiday_date".into(), json!("2026-07-21")),
    ]);
    assert!(rules.validate(&ok_input).await.is_ok());

    // 2026-07-21 is a holiday (fails WorkingDay and NotHoliday); 2026-04-05 is Easter (Observance in Belgium, fails Official HolidayDate).
    let bad_input: Map<String, Value> = Map::from_iter([
        ("delivery_date".into(), json!("2026-07-21")),
        ("booking_date".into(), json!("2026-07-21")),
        ("holiday_date".into(), json!("2026-04-05")),
    ]);
    let Err(ValidationError::Invalid(bag)) = rules.validate(&bad_input).await else {
        panic!("expected validation errors");
    };
    assert!(bag.errors().contains_key("delivery_date"));
    assert!(bag.errors().contains_key("booking_date"));
    assert!(bag.errors().contains_key("holiday_date"));
}

#[cfg(feature = "oxblade")]
#[test]
fn oxblade_helpers_render_in_blade_templates() {
    use laravel_rust_holidays::blade;
    use oxblade::engine::Environment;
    use oxblade::loader::MemoryLoader;

    let holidays = Holidays::new("BE", "nl_BE").expect("Belgium");
    let env = blade::register(Environment::builder(MemoryLoader::new()), holidays).build();

    let rendered = env
        .render_str(
            "{{ holiday_name('2026-07-21') }}|{{ holiday_name('2026-07-21', 'BE', 'fr_BE') }}|{{ is_holiday('2026-07-21') }}|{{ is_working_day('2026-07-21') }}|{{ is_working_day('2026-07-22') }}",
            Default::default(),
        )
        .expect("Blade renders cleanly");
    assert_eq!(rendered, "Nationale feestdag|Fête nationale|true|false|true");
}
