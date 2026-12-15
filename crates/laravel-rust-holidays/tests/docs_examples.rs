//! Compile-and-run verification for examples shown in `docs/home.toml` and `docs/*.md`.

use laravel::Application;
use laravel::config::Env;
use laravel::validation::{Rule, Rules};
use laravel_rust_holidays::jiff::civil::{Date, date};
use laravel_rust_holidays::{
    Holidays, HolidaysError, HolidaysServiceProvider, NotHoliday, WorkingDay, Yasumi,
};
use serde_json::{Map, json};

#[test]
fn home_and_provider_examples() -> Result<(), HolidaysError> {
    let belgium = Yasumi::create_by_iso3166_2("BE", 2026, Some("nl_BE"))?;
    assert_eq!(belgium.official().count(), 10);

    let holidays = Holidays::new("BE", "fr_BE")?;
    let next = holidays.next_working_day(date(2026, 7, 20), 1)?;
    assert_eq!(next, date(2026, 7, 22));

    let spring = belgium
        .between(date(2026, 4, 1), date(2026, 5, 31), true)?
        .official();
    assert_eq!(spring.count(), 4);

    let bavaria = Yasumi::create_by_iso3166_2("DE-BY", 2026, Some("de_DE"))?;
    let nyse = Yasumi::create_by_iso3166_2("US-NYSE", 2026, None)?;
    assert!(bavaria.holiday("epiphany").is_some());
    assert!(nyse.holiday("goodFriday").is_some());
    Ok(())
}

#[test]
fn cookbook_sla_and_multi_year_recipes() -> Result<(), HolidaysError> {
    fn sla_deadline(country: &str, start: Date, business_days: u32) -> Result<Date, HolidaysError> {
        let holidays = Holidays::new(country, "en_US")?;
        holidays.next_working_day(start, business_days)
    }

    let due = sla_deadline("BE", date(2025, 12, 31), 3)?;
    assert_eq!(due, date(2026, 1, 6));

    let holidays = Holidays::new("BE", "nl_BE")?;
    let list = holidays.holidays_between(date(2025, 12, 20), date(2026, 1, 5), true)?;
    let rendered: Vec<(String, String)> = list.iter().map(|h| (h.to_string(), h.name())).collect();
    assert_eq!(
        rendered,
        vec![
            ("2025-12-25".to_string(), "Kerstmis".to_string()),
            ("2026-01-01".to_string(), "Nieuwjaar".to_string()),
        ]
    );
    Ok(())
}

#[tokio::test]
async fn cookbook_delivery_validation_recipe() -> laravel::Result<()> {
    let app = Application::configure()
        .replace_env(Env::default())
        .with_providers(|providers| {
            providers.add(HolidaysServiceProvider::new().provider("BE").locale("nl_BE"));
        })
        .create();
    app.boot().await?;

    app.scope(async || {
        let rules = Rules::new()
            .field(
                "delivery_date",
                [
                    Rule::required(),
                    WorkingDay::new()
                        .with_message("Please pick a Belgian business day for :attribute.")
                        .into(),
                ],
            )
            .field(
                "event_date",
                [Rule::required(), NotHoliday::new().provider("BE").into()],
            );

        let valid = Map::from_iter([
            ("delivery_date".into(), json!("2026-07-22")),
            ("event_date".into(), json!("2026-07-19")),
        ]);
        assert!(rules.validate(&valid).await.is_ok());

        let holiday = Map::from_iter([
            ("delivery_date".into(), json!("2026-07-21")),
            ("event_date".into(), json!("2026-07-21")),
        ]);
        assert!(rules.validate(&holiday).await.is_err());
    })
    .await;

    Ok(())
}

#[cfg(feature = "oxblade")]
#[test]
fn cookbook_oxblade_banner_recipe() {
    use laravel_rust_holidays::blade;
    use oxblade::engine::Environment;
    use oxblade::loader::MemoryLoader;

    let holidays = Holidays::new("BE", "nl_BE").expect("valid provider and locale");
    let env = blade::register(Environment::builder(MemoryLoader::new()), holidays).build();
    let html = env
        .render_str(
            "{{ holiday_name('2026-07-21') }} / {{ holiday_name('2026-07-21', 'BE', 'fr_BE') }}",
            Default::default(),
        )
        .expect("Blade renders cleanly");
    assert_eq!(html, "Nationale feestdag / Fête nationale");
}
