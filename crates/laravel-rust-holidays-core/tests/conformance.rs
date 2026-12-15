//! PHP parity conformance test suite for `laravel-rust-holidays-core`.
//!
//! Compares every factory method, calendar calculation, provider (all 160 across 46 curated years
//! plus 22 flagship providers across 1900-2100), filter, working-day traversal, and translation
//! against the committed PHP 8.5 fixtures generated from `azuyalabs/yasumi` 2.13.0.

use std::collections::BTreeMap;
use std::path::PathBuf;

use jiff::civil::Date;
use laravel_rust_holidays_core::calendar::{
    calculate_easter, calculate_orthodox_easter, christian, common, japan_autumnal_equinox,
    japan_vernal_equinox, korean_lunar_holiday, new_zealand_matariki, summer_time_date, winter_time_date,
};
use laravel_rust_holidays_core::{
    BankHolidaysFilter, BetweenFilter, DEFAULT_LOCALE, Holiday, HolidayCalendar, HolidayType, HolidaysError,
    LOCALE_KEY, ObservedHolidaysFilter, OfficialHolidaysFilter, OnFilter, OtherHolidaysFilter,
    SeasonalHolidaysFilter, SubstituteHoliday, Translations, YEAR_LOWER_BOUND, YEAR_UPPER_BOUND, Yasumi,
    weekend_days_for_iso,
};
use serde::Deserialize;
use serde_json::Value;

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("conformance/fixtures")
}

fn load_json(name: &str) -> Value {
    let path = fixtures_dir().join(name);
    let raw =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
    serde_json::from_str(&raw).unwrap_or_else(|e| panic!("failed to parse {}: {e}", path.display()))
}

fn parse_date(s: &str) -> Date {
    s.parse::<Date>()
        .unwrap_or_else(|e| panic!("invalid date '{s}': {e}"))
}

#[derive(Debug, Deserialize)]
struct HolidayTuple(String, String, String, Option<String>);

fn assert_holidays_match(case_id: &str, actual: &[Holiday], expected: &[HolidayTuple]) {
    let actual_tuples: Vec<(String, String, String, Option<String>)> = actual
        .iter()
        .map(|h| {
            (
                h.key().to_string(),
                h.to_string(),
                h.holiday_type().as_str().to_string(),
                h.substituted_holiday().map(|s| s.key().to_string()),
            )
        })
        .collect();
    let expected_tuples: Vec<(String, String, String, Option<String>)> = expected
        .iter()
        .map(|t| (t.0.clone(), t.1.clone(), t.2.clone(), t.3.clone()))
        .collect();
    assert_eq!(
        actual_tuples, expected_tuples,
        "case '{case_id}': holiday list mismatch"
    );
}

#[test]
fn factory_and_errors_match_php_fixtures() {
    let doc = load_json("factory.json");
    let cases = doc["cases"].as_array().expect("cases array");

    for case in cases {
        let id = case["id"].as_str().expect("case id");
        let kind = case["kind"].as_str().expect("case kind");
        match kind {
            "providers_map" => {
                let expected = case["providers"].as_object().expect("providers object");
                let actual = Yasumi::providers();
                assert_eq!(
                    actual.len(),
                    expected.len(),
                    "case '{id}': provider count mismatch"
                );
                for &(iso, name) in actual {
                    assert_eq!(
                        expected.get(iso).and_then(Value::as_str),
                        Some(name),
                        "case '{id}': ISO {iso} mismatch"
                    );
                }
            }
            "available_locales" => {
                let expected: Vec<&str> = case["locales"]
                    .as_array()
                    .expect("locales array")
                    .iter()
                    .map(|v| v.as_str().expect("locale str"))
                    .collect();
                assert_eq!(
                    Yasumi::available_locales(),
                    expected.as_slice(),
                    "case '{id}': locales mismatch"
                );
            }
            "constants" => {
                assert_eq!(
                    DEFAULT_LOCALE,
                    case["default_locale"].as_str().expect("default_locale"),
                    "case '{id}'"
                );
                assert_eq!(
                    YEAR_LOWER_BOUND,
                    case["year_lower_bound"].as_i64().expect("lower") as i32,
                    "case '{id}'"
                );
                assert_eq!(
                    YEAR_UPPER_BOUND,
                    case["year_upper_bound"].as_i64().expect("upper") as i32,
                    "case '{id}'"
                );
            }
            "create_ok" => {
                let method = case["method"].as_str().expect("method");
                let arg = case["arg"].as_str().expect("arg");
                let year = case["year"].as_i64().expect("year") as i32;
                let locale = case["locale"].as_str().expect("locale");
                let cal = match method {
                    "create" => Yasumi::create(arg, year, Some(locale)),
                    "createByISO3166_2" => Yasumi::create_by_iso3166_2(arg, year, Some(locale)),
                    other => panic!("case '{id}': unknown method {other}"),
                }
                .unwrap_or_else(|e| panic!("case '{id}': unexpected error: {e}"));

                assert_eq!(
                    cal.year(),
                    case["resolved_year"].as_i64().expect("resolved_year") as i32,
                    "case '{id}': year mismatch"
                );
                assert_eq!(
                    cal.count(),
                    case["count"].as_u64().expect("count") as usize,
                    "case '{id}': count mismatch"
                );
                let expected: Vec<HolidayTuple> =
                    serde_json::from_value(case["holidays"].clone()).expect("holidays");
                assert_holidays_match(id, cal.holidays(), &expected);
            }
            "error" => match id {
                "factory-err-unknown-provider" => {
                    assert!(
                        matches!(
                            Yasumi::create("Atlantis", 2026, None),
                            Err(HolidaysError::ProviderNotFound { .. })
                        ),
                        "case '{id}'"
                    );
                }
                "factory-err-abstract-provider" => {
                    assert!(
                        matches!(
                            Yasumi::create("AbstractProvider", 2026, None),
                            Err(HolidaysError::ProviderNotFound { .. })
                        ),
                        "case '{id}'"
                    );
                }
                "factory-err-unknown-iso" => {
                    assert!(
                        matches!(
                            Yasumi::create_by_iso3166_2("ZZ", 2026, None),
                            Err(HolidaysError::ProviderNotFound { .. })
                        ),
                        "case '{id}'"
                    );
                }
                "factory-err-year-too-low" => {
                    assert!(
                        matches!(
                            Yasumi::create("Belgium", 999, None),
                            Err(HolidaysError::InvalidYear { year: 999, .. })
                        ),
                        "case '{id}'"
                    );
                }
                "factory-err-year-too-high" => {
                    assert!(
                        matches!(
                            Yasumi::create("Belgium", 10000, None),
                            Err(HolidaysError::InvalidYear { year: 10000, .. })
                        ),
                        "case '{id}'"
                    );
                }
                "factory-err-unknown-locale" => {
                    assert!(
                        matches!(
                            Yasumi::create("Belgium", 2026, Some("xx_YY")),
                            Err(HolidaysError::UnknownLocale { .. })
                        ),
                        "case '{id}'"
                    );
                }
                "factory-err-holiday-blank-key" => {
                    assert!(
                        matches!(
                            Holiday::new(
                                "",
                                BTreeMap::new(),
                                parse_date("2026-01-01"),
                                DEFAULT_LOCALE,
                                HolidayType::Official
                            ),
                            Err(HolidaysError::InvalidArgument { .. })
                        ),
                        "case '{id}'"
                    );
                }
                "factory-err-substitute-same-date" => {
                    let h = Holiday::new(
                        "newYearsDay",
                        BTreeMap::new(),
                        parse_date("2026-01-01"),
                        DEFAULT_LOCALE,
                        HolidayType::Official,
                    )
                    .expect("valid base holiday");
                    assert!(
                        matches!(
                            SubstituteHoliday::new(
                                h,
                                BTreeMap::new(),
                                parse_date("2026-01-01"),
                                DEFAULT_LOCALE,
                                HolidayType::Official
                            ),
                            Err(HolidaysError::InvalidArgument { .. })
                        ),
                        "case '{id}'"
                    );
                }
                "factory-err-when-is-missing" => {
                    let be = Yasumi::create("Belgium", 2026, None).expect("Belgium");
                    assert!(
                        matches!(
                            be.when_is("doesNotExist"),
                            Err(HolidaysError::HolidayNotFound { .. })
                        ),
                        "case '{id}'"
                    );
                }
                "factory-err-when-is-blank" => {
                    let be = Yasumi::create("Belgium", 2026, None).expect("Belgium");
                    assert!(
                        matches!(be.when_is(""), Err(HolidaysError::InvalidArgument { .. })),
                        "case '{id}'"
                    );
                }
                "factory-err-between-inverted" => {
                    let be = Yasumi::create("Belgium", 2026, None).expect("Belgium");
                    assert!(
                        matches!(
                            be.between(parse_date("2026-12-31"), parse_date("2026-01-01"), true),
                            Err(HolidaysError::InvalidArgument { .. })
                        ),
                        "case '{id}'"
                    );
                }
                "factory-err-missing-translation" => {
                    let be = Yasumi::create("Belgium", 2026, None).expect("Belgium");
                    let h = be.holiday("nationalDay").expect("nationalDay");
                    assert!(
                        matches!(
                            h.name_in(&["ja_JP"]),
                            Err(HolidaysError::MissingTranslation { .. })
                        ),
                        "case '{id}'"
                    );
                }
                other => panic!("unhandled error case '{other}'"),
            },
            other => panic!("case '{id}': unknown kind '{other}'"),
        }
    }
}

#[test]
fn calendar_helpers_match_php_fixtures() {
    let doc = load_json("calendar.json");
    let cases = doc["cases"].as_array().expect("cases array");

    for case in cases {
        let id = case["id"].as_str().expect("case id");
        let kind = case["kind"].as_str().expect("case kind");
        match kind {
            "western_easter" => {
                for (year_str, expected_date) in case["dates"].as_object().expect("dates") {
                    let year: i32 = year_str.parse().expect("year");
                    let actual = calculate_easter(year).expect("easter");
                    assert_eq!(
                        actual.to_string(),
                        expected_date.as_str().expect("date"),
                        "case '{id}' year {year}"
                    );
                }
            }
            "orthodox_easter" => {
                for (year_str, expected_date) in case["dates"].as_object().expect("dates") {
                    let year: i32 = year_str.parse().expect("year");
                    let actual = calculate_orthodox_easter(year).expect("orthodox easter");
                    assert_eq!(
                        actual.to_string(),
                        expected_date.as_str().expect("date"),
                        "case '{id}' year {year}"
                    );
                }
            }
            "christian_helpers" => {
                let year = case["year"].as_i64().expect("year") as i32;
                let expected = case["holidays"].as_object().expect("holidays");
                let actual_list = vec![
                    christian::corpus_christi(year, DEFAULT_LOCALE, HolidayType::Other).expect("cc"),
                    christian::all_saints_day(year, DEFAULT_LOCALE, HolidayType::Official).expect("as"),
                    christian::assumption_of_mary(year, DEFAULT_LOCALE, HolidayType::Official).expect("am"),
                    christian::good_friday(year, DEFAULT_LOCALE, HolidayType::Official).expect("gf"),
                    christian::epiphany(year, DEFAULT_LOCALE, HolidayType::Official).expect("ep"),
                    christian::st_josephs_day(year, DEFAULT_LOCALE, HolidayType::Official).expect("sj"),
                    christian::st_georges_day(year, DEFAULT_LOCALE, HolidayType::Official).expect("sg"),
                    christian::reformation_day(year, DEFAULT_LOCALE, HolidayType::Official).expect("rd"),
                    christian::easter(year, DEFAULT_LOCALE, HolidayType::Official).expect("e"),
                    christian::pentecost(year, DEFAULT_LOCALE, HolidayType::Official).expect("p"),
                    christian::easter_monday(year, DEFAULT_LOCALE, HolidayType::Official).expect("em"),
                    christian::ascension_day(year, DEFAULT_LOCALE, HolidayType::Official).expect("ad"),
                    christian::pentecost_monday(year, DEFAULT_LOCALE, HolidayType::Official).expect("pm"),
                    christian::christmas_eve(year, DEFAULT_LOCALE, HolidayType::Observance).expect("ce"),
                    christian::christmas_day(year, DEFAULT_LOCALE, HolidayType::Official).expect("cd"),
                    christian::second_christmas_day(year, DEFAULT_LOCALE, HolidayType::Official)
                        .expect("scd"),
                    christian::ash_wednesday(year, DEFAULT_LOCALE, HolidayType::Official).expect("aw"),
                    christian::immaculate_conception(year, DEFAULT_LOCALE, HolidayType::Official)
                        .expect("ic"),
                    christian::st_stephens_day(year, DEFAULT_LOCALE, HolidayType::Official).expect("ss"),
                    christian::maundy_thursday(year, DEFAULT_LOCALE, HolidayType::Official).expect("mt"),
                    christian::st_johns_day(year, DEFAULT_LOCALE, HolidayType::Official).expect("sjd"),
                    christian::annunciation(year, DEFAULT_LOCALE, HolidayType::Official).expect("an"),
                ];
                assert_eq!(actual_list.len(), expected.len(), "case '{id}': len mismatch");
                for h in actual_list {
                    let exp = expected.get(h.key()).expect("expected holiday key");
                    assert_eq!(
                        h.to_string(),
                        exp["date"].as_str().expect("date"),
                        "case '{id}' key {}",
                        h.key()
                    );
                    assert_eq!(
                        h.holiday_type().as_str(),
                        exp["type"].as_str().expect("type"),
                        "case '{id}' key {}",
                        h.key()
                    );
                }
            }
            "common_helpers" => {
                let year = case["year"].as_i64().expect("year") as i32;
                let expected = case["holidays"].as_object().expect("holidays");
                let actual_list = vec![
                    common::new_years_day(year, DEFAULT_LOCALE, HolidayType::Official).expect("nyd"),
                    common::international_workers_day(year, DEFAULT_LOCALE, HolidayType::Official)
                        .expect("iwd"),
                    common::st_martins_day(year, DEFAULT_LOCALE, HolidayType::Official).expect("smd"),
                    common::international_womens_day(year, DEFAULT_LOCALE, HolidayType::Official)
                        .expect("iwmd"),
                    common::new_years_eve(year, DEFAULT_LOCALE, HolidayType::Official).expect("nye"),
                    common::valentines_day(year, DEFAULT_LOCALE, HolidayType::Official).expect("vd"),
                    common::world_animal_day(year, DEFAULT_LOCALE, HolidayType::Official).expect("wad"),
                    common::fathers_day(year, DEFAULT_LOCALE, HolidayType::Official).expect("fd"),
                    common::mothers_day(year, DEFAULT_LOCALE, HolidayType::Official).expect("md"),
                    common::victory_in_europe_day(year, DEFAULT_LOCALE, HolidayType::Official).expect("ve"),
                    common::armistice_day(year, DEFAULT_LOCALE, HolidayType::Official).expect("ad"),
                ];
                assert_eq!(actual_list.len(), expected.len(), "case '{id}': len mismatch");
                for h in actual_list {
                    let exp = expected.get(h.key()).expect("expected holiday key");
                    assert_eq!(
                        h.to_string(),
                        exp["date"].as_str().expect("date"),
                        "case '{id}' key {}",
                        h.key()
                    );
                    assert_eq!(
                        h.holiday_type().as_str(),
                        exp["type"].as_str().expect("type"),
                        "case '{id}' key {}",
                        h.key()
                    );
                }
            }
            "dst_transitions" => {
                let tz = case["timezone"].as_str().expect("timezone");
                let year = case["year"].as_i64().expect("year") as i32;
                let summer = summer_time_date(year, tz).expect("summer").map(|d| d.to_string());
                let winter = winter_time_date(year, tz).expect("winter").map(|d| d.to_string());
                assert_eq!(
                    summer.as_deref(),
                    case["summer"].as_str(),
                    "case '{id}': summer mismatch"
                );
                assert_eq!(
                    winter.as_deref(),
                    case["winter"].as_str(),
                    "case '{id}': winter mismatch"
                );
            }
            "japan_equinox" => {
                for (year_str, entry) in case["dates"].as_object().expect("dates") {
                    let year: i32 = year_str.parse().expect("year");
                    let v = japan_vernal_equinox(year).map(|d| d.to_string());
                    let a = japan_autumnal_equinox(year).map(|d| d.to_string());
                    assert_eq!(
                        v.as_deref(),
                        entry["vernal"].as_str(),
                        "case '{id}' vernal {year}"
                    );
                    assert_eq!(
                        a.as_deref(),
                        entry["autumnal"].as_str(),
                        "case '{id}' autumnal {year}"
                    );
                }
            }
            "south_korea_lunar" => {
                for (year_str, entry) in case["dates"].as_object().expect("dates") {
                    let year: i32 = year_str.parse().expect("year");
                    for (k, exp) in entry.as_object().expect("entry") {
                        let actual = korean_lunar_holiday(k, year).map(|d| d.to_string());
                        assert_eq!(actual.as_deref(), exp.as_str(), "case '{id}' {k} {year}");
                    }
                }
            }
            "new_zealand_matariki" => {
                for (year_str, exp) in case["dates"].as_object().expect("dates") {
                    let year: i32 = year_str.parse().expect("year");
                    let actual = new_zealand_matariki(year).map(|d| d.to_string());
                    assert_eq!(actual.as_deref(), exp.as_str(), "case '{id}' matariki {year}");
                }
            }
            other => panic!("case '{id}': unknown kind '{other}'"),
        }
    }
}

#[test]
fn filters_and_provider_methods_match_php_fixtures() {
    let doc = load_json("filters-and-methods.json");
    let cases = doc["cases"].as_array().expect("cases array");

    for case in cases {
        let id = case["id"].as_str().expect("case id");
        let kind = case["kind"].as_str().expect("case kind");
        match kind {
            "filters" => {
                let provider = case["provider"].as_str().expect("provider");
                let year = case["year"].as_i64().expect("year") as i32;
                let cal = Yasumi::create(provider, year, None).unwrap_or_else(|e| panic!("case '{id}': {e}"));

                assert_eq!(
                    cal.count(),
                    case["total_count"].as_u64().expect("total_count") as usize,
                    "case '{id}': total_count"
                );
                let expected_names: Vec<&str> = case["holiday_names"]
                    .as_array()
                    .expect("names")
                    .iter()
                    .map(|v| v.as_str().expect("name"))
                    .collect();
                assert_eq!(cal.holiday_names(), expected_names, "case '{id}': holiday_names");

                let expected_dates = case["holiday_dates"].as_object().expect("dates");
                let actual_dates = cal.holiday_dates();
                assert_eq!(
                    actual_dates.len(),
                    expected_dates.len(),
                    "case '{id}': holiday_dates len"
                );
                for (k, d) in actual_dates {
                    assert_eq!(
                        expected_dates.get(k).and_then(Value::as_str),
                        Some(d.to_string().as_str()),
                        "case '{id}': holiday_dates {k}"
                    );
                }

                let check_list =
                    |label: &str, actual: laravel_rust_holidays_core::HolidayList, exp: &Value| {
                        assert_eq!(
                            actual.count(),
                            exp["count"].as_u64().expect("count") as usize,
                            "case '{id}' ({label}): count mismatch"
                        );
                        let exp_h: Vec<HolidayTuple> =
                            serde_json::from_value(exp["holidays"].clone()).expect("holidays");
                        assert_holidays_match(&format!("{id}:{label}"), actual.as_slice(), &exp_h);
                    };

                check_list(
                    "official",
                    OfficialHolidaysFilter::apply(cal.holidays()),
                    &case["official"],
                );
                check_list(
                    "observed",
                    ObservedHolidaysFilter::apply(cal.holidays()),
                    &case["observed"],
                );
                check_list(
                    "seasonal",
                    SeasonalHolidaysFilter::apply(cal.holidays()),
                    &case["seasonal"],
                );
                check_list("bank", BankHolidaysFilter::apply(cal.holidays()), &case["bank"]);
                check_list(
                    "other",
                    OtherHolidaysFilter::apply(cal.holidays()),
                    &case["other"],
                );

                let start = parse_date(case["between_start"].as_str().expect("start"));
                let end = parse_date(case["between_end"].as_str().expect("end"));
                check_list(
                    "between_inc",
                    BetweenFilter::apply(cal.holidays(), start, end, true).expect("between inc"),
                    &case["between_inclusive"],
                );
                check_list(
                    "between_exc",
                    cal.between(start, end, false).expect("between exc"),
                    &case["between_exclusive"],
                );

                let on_date = parse_date(case["on_date"].as_str().expect("on_date"));
                check_list("on", OnFilter::apply(cal.holidays(), on_date), &case["on"]);
            }
            "working_day" => {
                let provider = case["provider"].as_str().expect("provider");
                let direction = case["direction"].as_str().expect("direction");
                let start = parse_date(case["start"].as_str().expect("start"));
                let days = case["days"].as_u64().expect("days") as u32;
                let expected = case["result"].as_str().expect("result");
                let actual = match direction {
                    "next" => Yasumi::next_working_day(provider, start, days),
                    "prev" => Yasumi::prev_working_day(provider, start, days),
                    other => panic!("case '{id}': unknown direction '{other}'"),
                }
                .unwrap_or_else(|e| panic!("case '{id}': {e}"));
                assert_eq!(actual.to_string(), expected, "case '{id}': working day mismatch");
            }
            "day_queries" => {
                let provider = case["provider"].as_str().expect("provider");
                let year = case["year"].as_i64().expect("year") as i32;
                let cal = Yasumi::create(provider, year, None).expect("provider");
                for (date_str, exp) in case["results"].as_object().expect("results") {
                    let d = parse_date(date_str);
                    assert_eq!(
                        cal.is_holiday(d),
                        exp["is_holiday"].as_bool().expect("b"),
                        "case '{id}' {date_str} is_holiday"
                    );
                    assert_eq!(
                        cal.is_weekend_day(d),
                        exp["is_weekend"].as_bool().expect("b"),
                        "case '{id}' {date_str} is_weekend"
                    );
                    assert_eq!(
                        cal.is_working_day(d),
                        exp["is_working_day"].as_bool().expect("b"),
                        "case '{id}' {date_str} is_working_day"
                    );
                }
            }
            "weekend_data" => {
                for (iso, exp_days) in case["table"].as_object().expect("table") {
                    let exp_vec: Vec<u8> = exp_days
                        .as_array()
                        .expect("days")
                        .iter()
                        .map(|v| v.as_u64().expect("u8") as u8)
                        .collect();
                    assert_eq!(
                        weekend_days_for_iso(iso),
                        exp_vec.as_slice(),
                        "case '{id}' iso {iso}"
                    );
                }
            }
            "provider_methods" => {
                let provider = case["provider"].as_str().expect("provider");
                let year = case["year"].as_i64().expect("year") as i32;
                let cal = Yasumi::create(provider, year, None).expect("provider");
                for (k, exp) in case["when_is"].as_object().expect("when_is") {
                    assert_eq!(
                        cal.when_is(k).expect("when_is").to_string(),
                        exp.as_str().expect("s"),
                        "case '{id}' when_is {k}"
                    );
                }
                for (k, exp) in case["what_weekday_is"].as_object().expect("wd") {
                    assert_eq!(
                        cal.what_weekday_is(k).expect("wd"),
                        exp.as_u64().expect("u") as u8,
                        "case '{id}' what_weekday_is {k}"
                    );
                }
                assert_eq!(
                    cal.next("easter")
                        .expect("next")
                        .map(|h| h.to_string())
                        .as_deref(),
                    case["next_easter"].as_str(),
                    "case '{id}' next_easter"
                );
                assert_eq!(
                    cal.previous("easter")
                        .expect("prev")
                        .map(|h| h.to_string())
                        .as_deref(),
                    case["previous_easter"].as_str(),
                    "case '{id}' previous_easter"
                );
                let exp_sources: Vec<&str> = case["sources"]
                    .as_array()
                    .expect("sources")
                    .iter()
                    .map(|v| v.as_str().expect("s"))
                    .collect();
                assert_eq!(cal.sources(), exp_sources.as_slice(), "case '{id}' sources");
            }
            "mutate" => {
                let provider = case["provider"].as_str().expect("provider");
                let year = case["year"].as_i64().expect("year") as i32;
                let mut cal = Yasumi::create(provider, year, None).expect("provider");
                cal.remove_holiday(case["removed"].as_str().expect("removed"))
                    .expect("remove");
                let added = &case["added"];
                let mut map = BTreeMap::new();
                map.insert("en".to_string(), "Company Day".to_string());
                let h = Holiday::new(
                    added["key"].as_str().expect("key"),
                    map,
                    parse_date(added["date"].as_str().expect("date")),
                    DEFAULT_LOCALE,
                    HolidayType::Other,
                )
                .expect("holiday");
                cal.add_holiday(h);
                assert_eq!(
                    cal.count(),
                    case["count"].as_u64().expect("count") as usize,
                    "case '{id}' count"
                );
                let exp_names: Vec<&str> = case["holiday_names"]
                    .as_array()
                    .expect("names")
                    .iter()
                    .map(|v| v.as_str().expect("s"))
                    .collect();
                assert_eq!(cal.holiday_names(), exp_names, "case '{id}' holiday_names");
            }
            "seasonal_positive" => {
                let provider = case["provider"].as_str().expect("provider");
                let year = case["year"].as_i64().expect("year") as i32;
                let mut cal = Yasumi::create(provider, year, None).expect("provider");
                for item in case["added_seasonal"].as_array().expect("added_seasonal") {
                    let h = Holiday::new(
                        item["key"].as_str().expect("key"),
                        BTreeMap::new(),
                        parse_date(item["date"].as_str().expect("date")),
                        DEFAULT_LOCALE,
                        HolidayType::Season,
                    )
                    .expect("season holiday");
                    cal.add_holiday(h);
                }
                let seasonal = SeasonalHolidaysFilter::apply(cal.holidays());
                let exp_seasonal = &case["seasonal"];
                assert_eq!(
                    seasonal.count(),
                    exp_seasonal["count"].as_u64().expect("count") as usize,
                    "case '{id}': seasonal count mismatch"
                );
                let exp_h: Vec<HolidayTuple> =
                    serde_json::from_value(exp_seasonal["holidays"].clone()).expect("holidays");
                assert_holidays_match(id, seasonal.as_slice(), &exp_h);
                assert_eq!(
                    cal.official().count(),
                    case["official_count"].as_u64().expect("official_count") as usize,
                    "case '{id}': official_count mismatch"
                );
            }
            other => panic!("case '{id}': unknown kind '{other}'"),
        }
    }
}

#[test]
fn translations_match_php_fixtures() {
    let doc = load_json("translations.json");
    let cases = doc["cases"].as_array().expect("cases array");
    let global = Translations::global();

    for case in cases {
        let id = case["id"].as_str().expect("case id");
        let kind = case["kind"].as_str().expect("case kind");
        match kind {
            "global_bundle" => {
                let expected = case["translations"].as_object().expect("translations");
                assert_eq!(
                    global.keys().len(),
                    expected.len(),
                    "case '{id}': global key count"
                );
                for (key, loc_map) in expected {
                    for (loc, text) in loc_map.as_object().expect("loc map") {
                        assert_eq!(
                            global.get_translation(key, loc),
                            text.as_str(),
                            "case '{id}': global translation {key}[{loc}]"
                        );
                    }
                }
            }
            "provider_translations" => {
                let provider = case["provider"].as_str().expect("provider");
                let year = case["year"].as_i64().expect("year") as i32;
                for (loc, expected_names) in case["locales"].as_object().expect("locales") {
                    let cal = Yasumi::create(provider, year, Some(loc))
                        .unwrap_or_else(|e| panic!("case '{id}' locale {loc}: {e}"));
                    for (hkey, expected_name) in expected_names.as_object().expect("names") {
                        let h = cal
                            .holiday(hkey)
                            .unwrap_or_else(|| panic!("case '{id}' locale {loc}: missing {hkey}"));
                        assert_eq!(
                            h.name(),
                            expected_name.as_str().expect("str"),
                            "case '{id}' locale {loc} key {hkey}"
                        );
                    }
                }
            }
            "fallback_resolution" => {
                let be = Yasumi::create("Belgium", 2026, Some("nl_BE")).expect("BE");
                let h = be.holiday("nationalDay").expect("nationalDay");
                assert_eq!(
                    h.name(),
                    case["be_national_default_nl_be"].as_str().expect("s"),
                    "case '{id}' default"
                );
                assert_eq!(
                    h.name_in(&[]).expect("empty"),
                    case["be_national_empty_array"].as_str().expect("s"),
                    "case '{id}' empty"
                );
                assert_eq!(
                    h.name_in(&["fr_BE"]).expect("fr_BE"),
                    case["be_national_explicit_fr_be"].as_str().expect("s"),
                    "case '{id}' fr_BE"
                );
                assert_eq!(
                    h.name_in(&["ja_JP", "de_DE"]).expect("list"),
                    case["be_national_explicit_list_fallback"].as_str().expect("s"),
                    "case '{id}' list"
                );
                assert_eq!(
                    h.name_in(&[LOCALE_KEY]).expect("key"),
                    case["be_national_key_pseudo_locale"].as_str().expect("s"),
                    "case '{id}' key"
                );

                let us = Yasumi::create("USA", 2026, None).expect("US");
                let sub = us
                    .holiday("substituteHoliday:independenceDay")
                    .expect("sub independenceDay");
                assert_eq!(
                    sub.name(),
                    case["us_sub_default"].as_str().expect("s"),
                    "case '{id}' us sub default"
                );
                assert_eq!(
                    sub.name_in(&["fr_FR"]).expect("fr"),
                    case["us_sub_fr"].as_str().expect("s"),
                    "case '{id}' us sub fr"
                );
                assert_eq!(
                    sub.name_in(&["nl_NL"]).expect("nl"),
                    case["us_sub_nl"].as_str().expect("s"),
                    "case '{id}' us sub nl"
                );
                assert_eq!(
                    sub.name_in(&["zz"]).expect("zz"),
                    case["us_sub_unknown_explicit"].as_str().expect("s"),
                    "case '{id}' us sub zz"
                );

                let mut base_names = BTreeMap::new();
                base_names.insert("en".to_string(), "Base Day".to_string());
                base_names.insert("fr".to_string(), "Jour de Base".to_string());
                let base = Holiday::new(
                    "customBase",
                    base_names,
                    parse_date("2026-08-01"),
                    DEFAULT_LOCALE,
                    HolidayType::Official,
                )
                .expect("base");
                let mut sub_names = BTreeMap::new();
                sub_names.insert("en".to_string(), "Custom Observed".to_string());
                let mut custom_sub = Holiday::substitute(
                    base,
                    sub_names,
                    parse_date("2026-08-03"),
                    DEFAULT_LOCALE,
                    HolidayType::Official,
                )
                .expect("custom sub");
                custom_sub.merge_global_translations(global);
                assert_eq!(
                    custom_sub.name(),
                    case["custom_sub_override_en"].as_str().expect("s"),
                    "case '{id}' custom sub en"
                );
                assert_eq!(
                    custom_sub.name_in(&["fr"]).expect("fr"),
                    case["custom_sub_override_fr"].as_str().expect("s"),
                    "case '{id}' custom sub fr"
                );

                let mut base_fr_names = BTreeMap::new();
                base_fr_names.insert("en".to_string(), "Base Day".to_string());
                base_fr_names.insert("fr".to_string(), "Jour de Base".to_string());
                let base_fr = Holiday::new(
                    "customBase",
                    base_fr_names,
                    parse_date("2026-08-01"),
                    "fr_FR",
                    HolidayType::Official,
                )
                .expect("base fr");
                let mut sub_fr_names = BTreeMap::new();
                sub_fr_names.insert("en".to_string(), "Custom Observed".to_string());
                sub_fr_names.insert("fr".to_string(), "Observé personnalisé".to_string());
                let mut custom_sub_fr = Holiday::substitute(
                    base_fr,
                    sub_fr_names,
                    parse_date("2026-08-03"),
                    "fr_FR",
                    HolidayType::Official,
                )
                .expect("custom sub fr");
                custom_sub_fr.merge_global_translations(global);
                assert_eq!(
                    custom_sub_fr.name(),
                    case["custom_sub_fr_default"].as_str().expect("s"),
                    "case '{id}' custom sub fr default"
                );
                assert_eq!(
                    custom_sub_fr.name_in(&[]).expect("empty"),
                    case["custom_sub_fr_empty_array"].as_str().expect("s"),
                    "case '{id}' custom sub fr empty array"
                );
            }
            other => panic!("case '{id}': unknown kind '{other}'"),
        }
    }
}

#[test]
fn all_160_providers_grid_match_php_fixtures() {
    let doc = load_json("providers-grid.json");
    let cases = doc["cases"].as_array().expect("cases array");
    assert_eq!(cases.len(), 160, "expected all 160 providers in grid");

    let mut failures: Vec<String> = Vec::new();
    for case in cases {
        let id = case["id"].as_str().expect("case id");
        let provider = case["provider"].as_str().expect("provider");
        let exp_sources: Vec<&str> = case["sources"]
            .as_array()
            .expect("sources")
            .iter()
            .map(|v| v.as_str().expect("s"))
            .collect();

        for (year_str, ydata) in case["years"].as_object().expect("years") {
            let year: i32 = year_str.parse().expect("year");
            let cal = match Yasumi::create(provider, year, None) {
                Ok(c) => c,
                Err(e) => {
                    failures.push(format!("{id} ({year}): create error: {e}"));
                    continue;
                }
            };
            if year == 2026 && cal.sources() != exp_sources.as_slice() {
                failures.push(format!("{id}: sources mismatch"));
            }
            let exp_count = ydata["count"].as_u64().expect("count") as usize;
            let exp_holidays: Vec<HolidayTuple> =
                serde_json::from_value(ydata["holidays"].clone()).expect("holidays");

            if cal.count() != exp_count {
                failures.push(format!(
                    "{id} ({year}): count actual={} expected={exp_count}",
                    cal.count()
                ));
            }
            let actual_tuples: Vec<(String, String, String, Option<String>)> = cal
                .holidays()
                .iter()
                .map(|h| {
                    (
                        h.key().to_string(),
                        h.to_string(),
                        h.holiday_type().as_str().to_string(),
                        h.substituted_holiday().map(|s| s.key().to_string()),
                    )
                })
                .collect();
            let expected_tuples: Vec<(String, String, String, Option<String>)> = exp_holidays
                .iter()
                .map(|t| (t.0.clone(), t.1.clone(), t.2.clone(), t.3.clone()))
                .collect();
            if actual_tuples != expected_tuples {
                failures.push(format!(
                    "{id} ({year}):\n  actual:   {actual_tuples:?}\n  expected: {expected_tuples:?}"
                ));
            }
            if failures.len() >= 25 {
                break;
            }
        }
        if failures.len() >= 25 {
            break;
        }
    }

    assert!(
        failures.is_empty(),
        "Provider grid parity failures (first {}):\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn flagship_providers_full_range_1900_2100_match_php_fixtures() {
    let doc = load_json("providers-full-range.json");
    let cases = doc["cases"].as_array().expect("cases array");
    assert_eq!(cases.len(), 22, "expected 22 flagship providers");

    let mut failures: Vec<String> = Vec::new();
    for case in cases {
        let id = case["id"].as_str().expect("case id");
        let provider = case["provider"].as_str().expect("provider");
        for (year_str, ydata) in case["years"].as_object().expect("years") {
            let year: i32 = year_str.parse().expect("year");
            let cal: HolidayCalendar = match Yasumi::create(provider, year, None) {
                Ok(c) => c,
                Err(e) => {
                    failures.push(format!("{id} ({year}): create error: {e}"));
                    continue;
                }
            };
            let exp_count = ydata["count"].as_u64().expect("count") as usize;
            let exp_holidays: Vec<HolidayTuple> =
                serde_json::from_value(ydata["holidays"].clone()).expect("holidays");

            if cal.count() != exp_count {
                failures.push(format!(
                    "{id} ({year}): count actual={} expected={exp_count}",
                    cal.count()
                ));
            }
            let actual_tuples: Vec<(String, String, String, Option<String>)> = cal
                .holidays()
                .iter()
                .map(|h| {
                    (
                        h.key().to_string(),
                        h.to_string(),
                        h.holiday_type().as_str().to_string(),
                        h.substituted_holiday().map(|s| s.key().to_string()),
                    )
                })
                .collect();
            let expected_tuples: Vec<(String, String, String, Option<String>)> = exp_holidays
                .iter()
                .map(|t| (t.0.clone(), t.1.clone(), t.2.clone(), t.3.clone()))
                .collect();
            if actual_tuples != expected_tuples {
                failures.push(format!(
                    "{id} ({year}):\n  actual:   {actual_tuples:?}\n  expected: {expected_tuples:?}"
                ));
            }
            if failures.len() >= 25 {
                break;
            }
        }
        if failures.len() >= 25 {
            break;
        }
    }

    assert!(
        failures.is_empty(),
        "Full-range 1900-2100 parity failures (first {}):\n{}",
        failures.len(),
        failures.join("\n")
    );
}
