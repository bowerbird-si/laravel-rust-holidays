//! Targeted edge-case audit for date arithmetic, leap years, DST-free civil dates,
//! substitute-day rules, year bounds, and Belgium exactness.

use std::collections::BTreeMap;

use jiff::civil::Date;
use laravel_rust_holidays_core::calendar::{
    add_days, calculate_easter, calculate_orthodox_easter, civil_date, last_weekday_of_month,
    nth_weekday_of_month, summer_time, winter_time,
};
use laravel_rust_holidays_core::{
    DEFAULT_LOCALE, Holiday, HolidayType, HolidaysError, SubstituteHoliday, Translations, YEAR_LOWER_BOUND,
    YEAR_UPPER_BOUND, Yasumi,
};

fn d(s: &str) -> Date {
    s.parse::<Date>()
        .unwrap_or_else(|e| panic!("invalid test date '{s}': {e}"))
}

#[test]
fn leap_year_and_century_date_arithmetic() {
    // 1900 and 2100 are NOT leap years; 2000 and 2024 ARE leap years.
    assert!(civil_date(1900, 2, 29).is_err());
    assert!(civil_date(2100, 2, 29).is_err());
    assert_eq!(
        civil_date(2000, 2, 29).expect("2000 leap").to_string(),
        "2000-02-29"
    );
    assert_eq!(
        civil_date(2024, 2, 29).expect("2024 leap").to_string(),
        "2024-02-29"
    );

    // Adding 1 day from Feb 28 respects century leap rules.
    assert_eq!(
        add_days(d("1900-02-28"), 1).expect("add").to_string(),
        "1900-03-01"
    );
    assert_eq!(
        add_days(d("2000-02-28"), 1).expect("add").to_string(),
        "2000-02-29"
    );
    assert_eq!(
        add_days(d("2024-02-28"), 1).expect("add").to_string(),
        "2024-02-29"
    );
    assert_eq!(
        add_days(d("2100-02-28"), 1).expect("add").to_string(),
        "2100-03-01"
    );

    // Working day traversal across Feb 28/29.
    assert_eq!(
        Yasumi::next_working_day("Belgium", d("2024-02-28"), 1).expect("2024"),
        d("2024-02-29")
    );
    assert_eq!(
        Yasumi::next_working_day("Belgium", d("2024-02-29"), 1).expect("2024"),
        d("2024-03-01")
    );
    assert_eq!(
        Yasumi::next_working_day("Belgium", d("2025-02-28"), 1).expect("2025"),
        d("2025-03-03")
    );

    // Nth/last weekday in leap February.
    assert_eq!(
        last_weekday_of_month(2024, 2, 4).expect("last Thu Feb 2024"),
        d("2024-02-29")
    );
    assert_eq!(
        nth_weekday_of_month(2024, 2, 4, 5).expect("5th Thu Feb 2024"),
        d("2024-02-29")
    );
    assert!(nth_weekday_of_month(2025, 2, 4, 5).is_err());
}

#[test]
fn dst_free_civil_dates_and_dst_helpers() {
    // Brazil 1985-11-02 (All Souls' Day) coincides with America/Fortaleza midnight DST spring-forward.
    let br = Yasumi::create("Brazil", 1985, None).expect("Brazil 1985");
    assert_eq!(br.when_is("allSoulsDay").expect("allSoulsDay"), d("1985-11-02"));

    // Western Europe spring-forward weekend (2026-03-29) does not affect Easter arithmetic.
    let be = Yasumi::create("Belgium", 2026, None).expect("Belgium 2026");
    assert_eq!(be.when_is("easter").expect("easter"), d("2026-04-05"));
    assert_eq!(be.when_is("easterMonday").expect("easterMonday"), d("2026-04-06"));
    assert_eq!(be.when_is("ascensionDay").expect("ascensionDay"), d("2026-05-14"));

    // summerTime / winterTime return HolidayType::Season with bundled translations.
    let st = summer_time(2026, "Europe/Brussels", "en_US", None)
        .expect("summer_time")
        .expect("has DST");
    assert_eq!(st.date(), d("2026-03-29"));
    assert_eq!(st.holiday_type(), HolidayType::Season);
    assert_eq!(st.name(), "Summertime");

    let wt = winter_time(2026, "Europe/Brussels", "en_US", None)
        .expect("winter_time")
        .expect("has DST");
    assert_eq!(wt.date(), d("2026-10-25"));
    assert_eq!(wt.holiday_type(), HolidayType::Season);
    assert_eq!(wt.name(), "Wintertime");

    // Asia/Tokyo has no modern DST transitions.
    assert!(
        summer_time(2026, "Asia/Tokyo", "en_US", None)
            .expect("ok")
            .is_none()
    );
    assert!(
        winter_time(2026, "Asia/Tokyo", "en_US", None)
            .expect("ok")
            .is_none()
    );
}

#[test]
fn substitute_day_rules_and_count_deduplication() {
    // USA 2022: New Year's Day 2022 falls on Saturday -> observed Friday 2021-12-31 (in the 2022 calendar).
    let us2022 = Yasumi::create("USA", 2022, None).expect("USA 2022");
    let sub_nyd = us2022
        .holiday("substituteHoliday:newYearsDay")
        .expect("2022 has substituteHoliday:newYearsDay on 2021-12-31");
    assert!(sub_nyd.is_substitute());
    assert_eq!(sub_nyd.date(), d("2021-12-31"));

    // USA 2026: July 4 is Saturday -> observed Friday July 3; count() does not double-count.
    let us2026 = Yasumi::create("USA", 2026, None).expect("USA 2026");
    let sub_ind = us2026
        .holiday("substituteHoliday:independenceDay")
        .expect("substitute independenceDay");
    assert_eq!(sub_ind.date(), d("2026-07-03"));
    assert_eq!(
        sub_ind.substituted_holiday().expect("base").key(),
        "independenceDay"
    );
    assert_eq!(sub_ind.name(), "Independence Day observed");
    assert!(us2026.len() > us2026.count());

    // SubstituteHoliday rejects identical dates.
    let base = Holiday::new(
        "newYearsDay",
        BTreeMap::new(),
        d("2026-01-01"),
        DEFAULT_LOCALE,
        HolidayType::Official,
    )
    .expect("base");
    assert!(matches!(
        SubstituteHoliday::new(
            base,
            BTreeMap::new(),
            d("2026-01-01"),
            DEFAULT_LOCALE,
            HolidayType::Official
        ),
        Err(HolidaysError::InvalidArgument { .. })
    ));

    // Japan 2026: Golden Week + Silver Week bridge holiday (Autumnal Equinox 2026-09-23 + Respect for the Aged 2026-09-21 -> bridge 2026-09-22).
    let jp2026 = Yasumi::create("Japan", 2026, None).expect("Japan 2026");
    assert!(jp2026.is_holiday(d("2026-09-22")));
}

#[test]
fn year_bounds_and_boundary_traversal() {
    assert_eq!(YEAR_LOWER_BOUND, 1000);
    assert_eq!(YEAR_UPPER_BOUND, 9999);

    assert!(matches!(
        Yasumi::create("Belgium", 999, None),
        Err(HolidaysError::InvalidYear { year: 999, .. })
    ));
    assert!(matches!(
        Yasumi::create("Belgium", 10000, None),
        Err(HolidaysError::InvalidYear { year: 10000, .. })
    ));

    let cal_min = Yasumi::create("Belgium", 1000, None).expect("year 1000");
    assert!(matches!(
        cal_min.previous("newYearsDay"),
        Err(HolidaysError::InvalidYear { year: 999, .. })
    ));

    let cal_max = Yasumi::create("Belgium", 9999, None).expect("year 9999");
    assert!(matches!(
        cal_max.next("newYearsDay"),
        Err(HolidaysError::InvalidYear { year: 10000, .. })
    ));

    // Working-day traversal crossing 9999-12-31 or 1000-01-01 returns InvalidYear matching PHP.
    assert!(matches!(
        Yasumi::next_working_day("Belgium", d("9999-12-31"), 1),
        Err(HolidaysError::InvalidYear { year: 10000, .. })
    ));
    assert!(matches!(
        Yasumi::prev_working_day("Belgium", d("1000-01-01"), 1),
        Err(HolidaysError::InvalidYear { year: 999, .. })
    ));

    // Julian/Gregorian Easter transition at 1752 -> 1753 and Orthodox Easter century shift 2099 -> 2100.
    assert_eq!(calculate_easter(1752).expect("1752"), d("1752-03-29"));
    assert_eq!(calculate_easter(1753).expect("1753"), d("1753-04-22"));
    assert_eq!(calculate_orthodox_easter(2099).expect("2099"), d("2099-04-12"));
    assert_eq!(calculate_orthodox_easter(2100).expect("2100"), d("2100-05-02"));
}

#[test]
fn belgium_exactness_across_locales_and_filters() {
    let be_nl = Yasumi::create_by_iso3166_2("BE", 2026, Some("nl_BE")).expect("BE nl_BE");
    assert_eq!(be_nl.count(), 12);
    assert_eq!(be_nl.official().count(), 10);
    assert_eq!(be_nl.observed().count(), 2);
    assert_eq!(
        be_nl.holiday("nationalDay").expect("nationalDay").name(),
        "Nationale feestdag"
    );

    let be_fr = Yasumi::create("Belgium", 2026, Some("fr_BE")).expect("BE fr_BE");
    assert_eq!(
        be_fr.holiday("nationalDay").expect("nationalDay").name(),
        "Fête nationale"
    );

    let be_de = Yasumi::create("Belgium", 2026, Some("de_BE")).expect("BE de_BE");
    assert_eq!(
        be_de.holiday("nationalDay").expect("nationalDay").name(),
        "Nationalfeiertag"
    );

    let be_en = Yasumi::create("Belgium", 2026, Some("en_US")).expect("BE en_US");
    assert_eq!(
        be_en.holiday("nationalDay").expect("nationalDay").name(),
        "Belgian National Day"
    );

    // Custom translations API
    let mut tr = Translations::new();
    tr.add_translation("custom", "nl_BE", "Aangepaste feestdag")
        .expect("valid locale");
    assert_eq!(tr.get_translation("custom", "nl_BE"), Some("Aangepaste feestdag"));
    assert!(matches!(
        tr.add_translation("custom", "not_a_locale", "X"),
        Err(HolidaysError::UnknownLocale { .. })
    ));
}

#[test]
fn seasonal_filter_keeps_season_and_excludes_official() {
    let mut cal = Yasumi::create("Belgium", 2026, None).expect("Belgium 2026");
    let st = summer_time(2026, "Europe/Brussels", "en_US", None)
        .expect("summer_time")
        .expect("has DST");
    let wt = winter_time(2026, "Europe/Brussels", "en_US", None)
        .expect("winter_time")
        .expect("has DST");
    cal.add_holiday(st);
    cal.add_holiday(wt);

    let seasonal = cal.seasonal();
    assert_eq!(seasonal.count(), 2);
    let keys: Vec<&str> = seasonal.iter().map(Holiday::key).collect();
    assert_eq!(keys, vec!["summerTime", "winterTime"]);
    assert!(seasonal.iter().all(|h| h.holiday_type() == HolidayType::Season));
    assert_eq!(cal.official().count(), 10);
}

#[test]
fn diverged_custom_provider_and_serialization_contract() {
    // Custom PHP FQCNs are not dynamically loaded; callers mutate calendars via add_holiday / remove_holiday.
    assert!(matches!(
        Yasumi::create("App\\Holidays\\CustomProvider", 2026, None),
        Err(HolidaysError::ProviderNotFound { .. })
    ));
    let mut cal = Yasumi::create("Belgium", 2026, None).expect("Belgium");
    let custom = Holiday::new(
        "companyHoliday",
        BTreeMap::from([("en".to_string(), "Company Holiday".to_string())]),
        d("2026-06-15"),
        DEFAULT_LOCALE,
        HolidayType::Other,
    )
    .expect("custom");
    cal.add_holiday(custom);
    assert!(cal.holiday("companyHoliday").is_some());

    #[cfg(feature = "serde")]
    {
        let h = cal.holiday("nationalDay").expect("nationalDay");
        let val = serde_json::to_value(h).expect("serialize holiday");
        assert_eq!(val["key"], "nationalDay");
        assert_eq!(val["date"], "2026-07-21");
        assert_eq!(val["holiday_type"], "official");
    }
}
