//! Asia-Pacific and African holiday providers ported from `azuyalabs/yasumi` 2.13.0 (MIT).

use std::collections::BTreeSet;

use jiff::civil::Date;

use crate::calendar::{
    FRIDAY, MONDAY, SATURDAY, SUNDAY, THURSDAY, TUESDAY, WEDNESDAY, add_days, civil_date,
    japan_autumnal_equinox, japan_vernal_equinox, korean_lunar_holiday, last_weekday_of_month,
    new_zealand_matariki, next_weekday_after, nth_weekday_of_month, on_or_after_weekday,
    previous_weekday_before, weekday_sun0,
};
use crate::data::lunar::KOREAN_HOLIDAY_NAMES;
use crate::error::HolidaysError;
use crate::holiday::HolidayType::{Bank, Official};
use crate::provider::{ProviderBuilder, weekend_days_for_iso};

pub(crate) fn populate(name: &str, b: &mut ProviderBuilder) -> Result<bool, HolidaysError> {
    match name {
        "Australia" => australia(b)?,
        "Australia/AustralianCapitalTerritory" => australian_capital_territory(b)?,
        "Australia/NewSouthWales" => new_south_wales(b)?,
        "Australia/NorthernTerritory" => northern_territory(b)?,
        "Australia/Queensland" => queensland(b)?,
        "Australia/Queensland/Brisbane" => brisbane(b)?,
        "Australia/SouthAustralia" => south_australia(b)?,
        "Australia/Tasmania" => tasmania(b)?,
        "Australia/Tasmania/CentralNorth" => tasmania_central_north(b)?,
        "Australia/Tasmania/FlindersIsland" => tasmania_flinders_island(b)?,
        "Australia/Tasmania/KingIsland" => tasmania_king_island(b)?,
        "Australia/Tasmania/Northeast" => tasmania_northeast(b)?,
        "Australia/Tasmania/Northwest" => tasmania_northwest(b)?,
        "Australia/Tasmania/Northwest/CircularHead" => tasmania_circular_head(b)?,
        "Australia/Tasmania/South" => tasmania_south(b)?,
        "Australia/Tasmania/South/Southeast" => tasmania_southeast(b)?,
        "Australia/Victoria" => victoria(b)?,
        "Australia/WesternAustralia" => western_australia(b)?,
        "NewZealand" => new_zealand(b)?,
        "Japan" => japan(b)?,
        "SouthKorea" => south_korea(b)?,
        "Iran" => iran(b)?,
        "Uzbekistan" => uzbekistan(b)?,
        "SouthAfrica" => south_africa(b)?,
        "Kenya" => kenya(b)?,
        _ => return Ok(false),
    }
    Ok(true)
}

fn weekend_monday_offset(date: Date) -> Option<i64> {
    match weekday_sun0(date) {
        SUNDAY => Some(1),
        SATURDAY => Some(2),
        _ => None,
    }
}

fn christmas_offsets(christmas: Date) -> (i64, i64) {
    match weekday_sun0(christmas) {
        SUNDAY => (2, 0),
        FRIDAY => (0, 2),
        SATURDAY => (2, 2),
        _ => (0, 0),
    }
}

fn australia(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    b.new_years_day(Official)?;
    let new_year = civil_date(year, 1, 1)?;
    if let Some(offset) = weekend_monday_offset(new_year) {
        b.add_custom(
            "newYearsHoliday",
            &[("en", "New Year’s Holiday")],
            add_days(new_year, offset)?,
            Official,
        );
    }

    let national_day = civil_date(year, 1, 26)?;
    b.add_custom("australiaDay", &[("en", "Australia Day")], national_day, Official);
    if let Some(offset) = weekend_monday_offset(national_day)
        && let Some(base) = b.get_holiday("australiaDay").cloned()
    {
        b.add_substitute(base, &[], add_days(national_day, offset)?, Official)?;
    }

    if year >= 1921 {
        let anzac = civil_date(year, 4, 25)?;
        b.add_custom("anzacDay", &[], anzac, Official);
        let easter = b.easter_date()?;
        if anzac == easter || anzac == add_days(easter, 1)? {
            b.add_custom(
                "easterTuesday",
                &[("en", "Easter Tuesday")],
                add_days(easter, 2)?,
                Official,
            );
        }
    }
    if year == 2022 {
        b.add_fixed(
            "nationalDayOfMourning",
            9,
            22,
            &[("en", "National Day of Mourning")],
            Official,
        )?;
    }
    b.good_friday(Official)?;
    b.easter_monday(Official)?;

    b.christmas_day(Official)?;
    b.second_christmas_day(Official)?;
    let christmas = civil_date(year, 12, 25)?;
    let (christmas_offset, boxing_offset) = christmas_offsets(christmas);
    if christmas_offset != 0 {
        b.add_custom(
            "christmasHoliday",
            &[("en", "Christmas Holiday")],
            add_days(christmas, christmas_offset)?,
            Official,
        );
    }
    if boxing_offset != 0 {
        b.add_custom(
            "secondChristmasHoliday",
            &[("en", "Boxing Day Holiday")],
            add_days(christmas, 1 + boxing_offset)?,
            Official,
        );
    }
    Ok(())
}

fn australian_easter_saturday(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let easter = b.easter_date()?;
    b.add_custom(
        "easterSaturday",
        &[("en", "Easter Saturday")],
        add_days(easter, -1)?,
        Official,
    );
    Ok(())
}

fn australian_easter_sunday(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let easter = b.easter_date()?;
    b.add_custom("easter", &[("en", "Easter Sunday")], easter, Official);
    Ok(())
}

fn monarch_birthday(b: &mut ProviderBuilder, date: Date) {
    let name = if b.year() >= 2023 {
        "King’s Birthday"
    } else {
        "Queen’s Birthday"
    };
    b.add_custom("monarchsBirthday", &[("en", name)], date, Official);
    // Yasumi retains the previous key as an alias, with the current monarch's name.
    b.add_custom("queensBirthday", &[("en", name)], date, Official);
}

fn june_monarch_birthday(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    monarch_birthday(b, nth_weekday_of_month(b.year(), 6, MONDAY, 2)?);
    Ok(())
}

fn australian_anzac_monday(b: &mut ProviderBuilder, include_saturday: bool) -> Result<(), HolidaysError> {
    let anzac = civil_date(b.year(), 4, 25)?;
    if let Some(offset) = weekend_monday_offset(anzac)
        && (include_saturday || offset == 1)
    {
        b.add_custom(
            "anzacDayMonday",
            &[("en", "ANZAC Day")],
            add_days(anzac, offset)?,
            Official,
        );
    }
    Ok(())
}

fn australian_capital_territory(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    australia(b)?;
    let year = b.year();
    australian_easter_sunday(b)?;
    australian_easter_saturday(b)?;
    june_monarch_birthday(b)?;
    b.add_nth_weekday("labourDay", 10, MONDAY, 1, &[], Official)?;
    let canberra_monday = if year < 2007 { 3 } else { 2 };
    b.add_nth_weekday(
        "canberraDay",
        3,
        MONDAY,
        canberra_monday,
        &[("en", "Canberra Day")],
        Official,
    )?;
    if year >= 2018 {
        let date = on_or_after_weekday(civil_date(year, 5, 27)?, MONDAY)?;
        b.add_custom(
            "reconciliationDay",
            &[("en", "Reconciliation Day")],
            date,
            Official,
        );
    }
    if year >= 2020 {
        australian_anzac_monday(b, true)?;
    }
    Ok(())
}

fn new_south_wales(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    australia(b)?;
    b.easter(Official)?;
    australian_easter_saturday(b)?;
    june_monarch_birthday(b)?;
    b.add_nth_weekday("labourDay", 10, MONDAY, 1, &[], Official)?;
    b.add_nth_weekday("bankHoliday", 8, MONDAY, 1, &[("en", "Bank Holiday")], Bank)?;
    if (2026..=2027).contains(&b.year()) {
        australian_anzac_monday(b, true)?;
    }
    Ok(())
}

fn northern_territory(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    australia(b)?;
    australian_easter_saturday(b)?;
    australian_easter_sunday(b)?;
    australian_anzac_monday(b, false)?;
    june_monarch_birthday(b)?;
    b.add_nth_weekday("mayDay", 5, MONDAY, 1, &[("en", "May Day")], Official)?;
    b.add_nth_weekday("picnicDay", 8, MONDAY, 1, &[("en", "Picnic Day")], Official)
}

fn queensland(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    australia(b)?;
    let year = b.year();
    australian_easter_saturday(b)?;
    if year >= 2017 {
        australian_easter_sunday(b)?;
    }
    let labour_in_october = (2013..=2015).contains(&year);
    let date = if year < 2012 || labour_in_october {
        nth_weekday_of_month(year, 6, MONDAY, 2)?
    } else {
        nth_weekday_of_month(year, 10, MONDAY, 1)?
    };
    monarch_birthday(b, date);
    let labour_month = if labour_in_october { 10 } else { 5 };
    b.add_nth_weekday("labourDay", labour_month, MONDAY, 1, &[], Official)
}

fn brisbane(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    queensland(b)?;
    let friday = nth_weekday_of_month(b.year(), 8, FRIDAY, 1)?;
    let offset = if friday.day() < 5 { 12 } else { 5 };
    b.add_custom(
        "peoplesDay",
        &[("en", "Ekka People’s Day")],
        add_days(friday, offset)?,
        Official,
    );
    Ok(())
}

fn south_australia(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    australia(b)?;
    let year = b.year();
    australian_easter_saturday(b)?;
    if year >= 2024 {
        australian_easter_sunday(b)?;
    }
    june_monarch_birthday(b)?;
    b.add_nth_weekday("labourDay", 10, MONDAY, 1, &[("en", "Labour Day")], Official)?;
    if year >= 1973 {
        let (month, nth) = if year < 2006 { (5, 3) } else { (3, 2) };
        b.add_nth_weekday(
            "adelaideCup",
            month,
            MONDAY,
            nth,
            &[("en", "Adelaide Cup")],
            Official,
        )?;
    }

    for key in [
        "christmasDay",
        "secondChristmasDay",
        "christmasHoliday",
        "secondChristmasHoliday",
    ] {
        b.remove_holiday(key);
    }
    b.christmas_day(Official)?;
    let christmas = civil_date(year, 12, 25)?;
    let weekday = weekday_sun0(christmas);
    let names = &[("en", "Proclamation Day")];
    if year >= 2024 && weekday == FRIDAY {
        b.add_fixed("proclamationDay", 12, 26, names, Official)?;
        if let Some(base) = b.get_holiday("proclamationDay").cloned() {
            b.add_substitute(base, &[], add_days(christmas, 3)?, Official)?;
        }
        return Ok(());
    }

    let proclamation_offset = match weekday {
        SUNDAY | SATURDAY => {
            let offset = if weekday == SUNDAY { 1 } else { 2 };
            b.add_custom(
                "christmasHoliday",
                &[("en", "Christmas Holiday")],
                add_days(christmas, offset)?,
                Official,
            );
            offset + 1
        }
        FRIDAY => 3,
        _ => 1,
    };
    b.add_custom(
        "proclamationDay",
        names,
        add_days(christmas, proclamation_offset)?,
        Official,
    );
    Ok(())
}

fn tasmania(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    australia(b)?;
    b.add_nth_weekday(
        "eightHourDay",
        3,
        MONDAY,
        2,
        &[("en", "Eight Hour Day")],
        Official,
    )?;
    june_monarch_birthday(b)?;
    b.add_nth_weekday(
        "recreationDay",
        11,
        MONDAY,
        1,
        &[("en", "Recreation Day")],
        Official,
    )
}

fn tasmania_central_north(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    tasmania(b)?;
    let date = previous_weekday_before(civil_date(b.year(), 12, 2)?, FRIDAY)?;
    b.add_custom("devonportShow", &[("en", "Devonport Show")], date, Official);
    Ok(())
}

fn tasmania_flinders_island(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    tasmania(b)?;
    let saturday = nth_weekday_of_month(b.year(), 10, SATURDAY, 3)?;
    b.add_custom(
        "flindersIslandShow",
        &[("en", "Flinders Island Show")],
        add_days(saturday, -1)?,
        Official,
    );
    Ok(())
}

fn tasmania_king_island(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    tasmania(b)?;
    b.add_nth_weekday(
        "kingIslandShow",
        3,
        TUESDAY,
        1,
        &[("en", "King Island Show")],
        Official,
    )
}

fn tasmania_northeast(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    tasmania(b)?;
    let saturday = nth_weekday_of_month(b.year(), 10, SATURDAY, 2)?;
    b.add_custom(
        "launcestonShow",
        &[("en", "Royal Launceston Show")],
        add_days(saturday, -2)?,
        Official,
    );
    Ok(())
}

fn tasmania_northwest(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    tasmania(b)?;
    let saturday = nth_weekday_of_month(b.year(), 10, SATURDAY, 1)?;
    b.add_custom(
        "burnieShow",
        &[("en", "Burnie Show")],
        add_days(saturday, -1)?,
        Official,
    );
    Ok(())
}

fn tasmania_circular_head(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    tasmania_northwest(b)?;
    let thursday = nth_weekday_of_month(b.year(), 5, THURSDAY, 1)?;
    b.add_custom("agfest", &[("en", "AGFEST")], add_days(thursday, 1)?, Official);
    Ok(())
}

fn tasmania_south(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    tasmania(b)?;
    let saturday = nth_weekday_of_month(b.year(), 10, SATURDAY, 4)?;
    b.add_custom(
        "hobartShow",
        &[("en", "Royal Hobart Show")],
        add_days(saturday, -2)?,
        Official,
    );
    Ok(())
}

fn tasmania_southeast(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    tasmania_south(b)?;
    b.remove_holiday("recreationDay");
    b.add_nth_weekday(
        "hobartRegatta",
        2,
        MONDAY,
        2,
        &[("en", "Royal Hobart Regatta")],
        Official,
    )
}

fn victoria(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    australia(b)?;
    australian_easter_sunday(b)?;
    australian_easter_saturday(b)?;
    b.add_nth_weekday("labourDay", 3, MONDAY, 2, &[], Official)?;
    june_monarch_birthday(b)?;
    b.add_nth_weekday(
        "melbourneCup",
        11,
        TUESDAY,
        1,
        &[("en", "Melbourne Cup")],
        Official,
    )?;
    let (month, day) = match b.year() {
        2015 => (10, 2),
        2016 => (9, 30),
        2017 | 2023 => (9, 29),
        2018 => (9, 28),
        2019 | 2024 => (9, 27),
        2020 => (9, 25),
        2021 => (9, 24),
        2022 => (9, 23),
        2025 => (9, 26),
        _ => return Ok(()),
    };
    b.add_fixed(
        "aflGrandFinalFriday",
        month,
        day,
        &[("en", "AFL Grand Final Friday")],
        Official,
    )
}

fn western_australia(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    australia(b)?;
    let year = b.year();
    if year >= 2022 {
        australian_easter_sunday(b)?;
    }
    let date = match year {
        2011 => civil_date(year, 10, 28)?,
        2012 => civil_date(year, 10, 1)?,
        2024 => civil_date(year, 9, 23)?,
        _ => last_weekday_of_month(year, 9, MONDAY)?,
    };
    monarch_birthday(b, date);
    b.add_nth_weekday("labourDay", 3, MONDAY, 1, &[], Official)?;
    b.add_nth_weekday(
        "westernAustraliaDay",
        6,
        MONDAY,
        1,
        &[("en", "Western Australia Day")],
        Official,
    )?;
    if year >= 1972 {
        australian_anzac_monday(b, true)?;
    }
    Ok(())
}

fn new_zealand(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    let new_year = civil_date(year, 1, 1)?;
    let (first_offset, second_offset) = match weekday_sun0(new_year) {
        SUNDAY => (1, 1),
        FRIDAY => (0, 2),
        SATURDAY => (2, 2),
        _ => (0, 0),
    };
    b.add_custom("newYearsDay", &[], add_days(new_year, first_offset)?, Official);
    b.add_custom(
        "dayAfterNewYearsDay",
        &[],
        add_days(new_year, 1 + second_offset)?,
        Official,
    );

    for (key, first_year, month, day) in [("waitangiDay", 1974, 2, 6), ("anzacDay", 1921, 4, 25)] {
        if year >= first_year {
            let mut date = civil_date(year, month, day)?;
            if year >= 2015 && (weekend_monday_offset(date).is_some() || b.is_holiday(date)) {
                date = next_weekday_after(date, MONDAY)?;
            }
            b.add_custom(key, &[], date, Official);
        }
    }
    if year >= 1952 {
        b.add_nth_weekday("queensBirthday", 6, MONDAY, 1, &[], Official)?;
    }
    if let Some(date) = new_zealand_matariki(year) {
        b.add_custom("matariki", &[], date, Official);
    }
    if year >= 1900 {
        let (weekday, nth) = if year < 1910 { (WEDNESDAY, 2) } else { (MONDAY, 4) };
        b.add_nth_weekday("labourDay", 10, weekday, nth, &[], Official)?;
    }
    b.good_friday(Official)?;
    b.easter_monday(Official)?;

    let christmas = civil_date(year, 12, 25)?;
    let (christmas_offset, boxing_offset) = christmas_offsets(christmas);
    b.add_custom(
        "christmasDay",
        &[],
        add_days(christmas, christmas_offset)?,
        Official,
    );
    b.add_custom(
        "secondChristmasDay",
        &[],
        add_days(christmas, 1 + boxing_offset)?,
        Official,
    );
    Ok(())
}

fn japan(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    if year < 1948 {
        return Ok(());
    }

    b.new_years_day(Official)?;
    if year >= 1966 {
        b.add_fixed(
            "nationalFoundationDay",
            2,
            11,
            &[("en", "National Foundation Day"), ("ja", "建国記念の日")],
            Official,
        )?;
    }
    if year >= 2007 {
        b.add_fixed(
            "showaDay",
            4,
            29,
            &[("en", "Showa Day"), ("ja", "昭和の日")],
            Official,
        )?;
    }
    for (key, month, day, en, ja) in [
        (
            "constitutionMemorialDay",
            5,
            3,
            "Constitution Memorial Day",
            "憲法記念日",
        ),
        ("childrensDay", 5, 5, "Children’s Day", "こどもの日"),
        ("cultureDay", 11, 3, "Culture Day", "文化の日"),
        (
            "laborThanksgivingDay",
            11,
            23,
            "Labor Thanksgiving Day",
            "勤労感謝の日",
        ),
    ] {
        b.add_fixed(key, month, day, &[("en", en), ("ja", ja)], Official)?;
    }

    let birthday = match year {
        1949..=1988 => Some((4, 29)),
        1989..=2018 => Some((12, 23)),
        2020.. => Some((2, 23)),
        _ => None,
    };
    if let Some((month, day)) = birthday {
        b.add_fixed(
            "emperorsBirthday",
            month,
            day,
            &[("en", "Emperor’s Birthday"), ("ja", "天皇誕生日")],
            Official,
        )?;
    }
    if let Some(date) = japan_vernal_equinox(year) {
        b.add_custom(
            "vernalEquinoxDay",
            &[("en", "Vernal Equinox Day"), ("ja", "春分の日")],
            date,
            Official,
        );
    }
    let coming_of_age = if year >= 2000 {
        nth_weekday_of_month(year, 1, MONDAY, 2)?
    } else {
        civil_date(year, 1, 15)?
    };
    b.add_custom(
        "comingOfAgeDay",
        &[("en", "Coming of Age Day"), ("ja", "成人の日")],
        coming_of_age,
        Official,
    );
    if year >= 1989 {
        let (month, day) = if year >= 2007 { (5, 4) } else { (4, 29) };
        b.add_fixed(
            "greeneryDay",
            month,
            day,
            &[("en", "Greenery Day"), ("ja", "みどりの日")],
            Official,
        )?;
    }

    japanese_summer_and_autumn(b)?;
    japanese_substitutes(b)?;
    if year == 2019 {
        b.add_fixed(
            "coronationDay",
            5,
            1,
            &[("en", "Coronation Day"), ("ja", "即位の日")],
            Official,
        )?;
        b.add_fixed(
            "enthronementProclamationCeremony",
            10,
            22,
            &[
                ("en", "Enthronement Proclamation Ceremony"),
                ("ja", "即位礼正殿の儀"),
            ],
            Official,
        )?;
    }
    if year >= 1986 {
        japanese_bridge_holidays(b)?;
    }
    Ok(())
}

fn japanese_summer_and_autumn(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    if year >= 1996 {
        let marine_day = match year {
            1996..=2002 => civil_date(year, 7, 20)?,
            2020 => civil_date(year, 7, 23)?,
            2021 => civil_date(year, 7, 22)?,
            _ => nth_weekday_of_month(year, 7, MONDAY, 3)?,
        };
        b.add_custom(
            "marineDay",
            &[("en", "Marine Day"), ("ja", "海の日")],
            marine_day,
            Official,
        );
    }
    if year >= 2016 {
        let day = match year {
            2020 => 10,
            2021 => 8,
            _ => 11,
        };
        b.add_fixed(
            "mountainDay",
            8,
            day,
            &[("en", "Mountain Day"), ("ja", "山の日")],
            Official,
        )?;
    }
    if year >= 1966 {
        let respect_day = if year >= 2003 {
            nth_weekday_of_month(year, 9, MONDAY, 3)?
        } else {
            civil_date(year, 9, 15)?
        };
        b.add_custom(
            "respectfortheAgedDay",
            &[("en", "Respect for the Aged Day"), ("ja", "敬老の日")],
            respect_day,
            Official,
        );

        let sports_day = match year {
            1966..=1999 => civil_date(year, 10, 10)?,
            2020 => civil_date(year, 7, 24)?,
            2021 => civil_date(year, 7, 23)?,
            _ => nth_weekday_of_month(year, 10, MONDAY, 2)?,
        };
        let names = if year >= 2020 {
            [("en", "Sports Day"), ("ja", "スポーツの日")]
        } else {
            [("en", "Health And Sports Day"), ("ja", "体育の日")]
        };
        b.add_custom("sportsDay", &names, sports_day, Official);
    }
    if let Some(date) = japan_autumnal_equinox(year) {
        b.add_custom(
            "autumnalEquinoxDay",
            &[("en", "Autumnal Equinox Day"), ("ja", "秋分の日")],
            date,
            Official,
        );
    }
    Ok(())
}

fn japanese_substitutes(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    if year < 1973 {
        return Ok(());
    }
    let start = civil_date(1973, 4, 12)?;
    let originals = b.sorted_holidays_clone();
    let occupied: BTreeSet<_> = originals.iter().map(crate::holiday::Holiday::date).collect();
    for holiday in originals {
        let original = holiday.date();
        if original < start || weekday_sun0(original) != SUNDAY {
            continue;
        }
        let mut date = add_days(original, 1)?;
        if year < 2007 && occupied.contains(&date) {
            continue;
        }
        while occupied.contains(&date) {
            date = add_days(date, 1)?;
        }
        b.add_substitute(holiday, &[], date, Official)?;
    }
    Ok(())
}

fn japanese_bridge_holidays(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    let holidays = b.sorted_holidays_clone();
    let mut counter = 1;
    for pair in holidays.windows(2) {
        let date = add_days(pair[0].date(), 1)?;
        if add_days(date, 1)? == pair[1].date() && (year >= 2007 || weekday_sun0(date) != SUNDAY) {
            b.add_custom(
                &format!("bridgeDay{counter}"),
                &[("en", "Bridge Public holiday"), ("ja", "国民の休日")],
                date,
                Official,
            );
            counter += 1;
        }
    }
    Ok(())
}

fn korean_names(key: &str, year: i32) -> &'static [(&'static str, &'static str)] {
    match (key, year) {
        ("seollal", 1985..=1988) => &[("en", "Seollal"), ("ko", "민속의 날")],
        ("arborDay", 1960) => &[("en", "Arbor Day"), ("ko", "사방의 날")],
        ("buddhasBirthday", ..=2017) => &[("en", "Buddha’s Birthday"), ("ko", "석가탄신일")],
        _ => KOREAN_HOLIDAY_NAMES
            .iter()
            .find_map(|&(name, translations)| (name == key).then_some(translations))
            .unwrap_or_default(),
    }
}

fn korean_fixed(b: &mut ProviderBuilder, key: &str, month: u8, day: u8) -> Result<(), HolidaysError> {
    b.add_fixed(key, month, day, korean_names(key, b.year()), Official)
}

fn korean_lunar_cluster(
    b: &mut ProviderBuilder,
    main: &str,
    before: &str,
    after: &str,
    first_after_year: i32,
) -> Result<(), HolidaysError> {
    let year = b.year();
    if let Some(date) = korean_lunar_holiday(main, year) {
        // Yasumi adds the central holiday first, which matters on a same-day collision.
        b.add_custom(main, korean_names(main, year), date, Official);
        if year >= 1989 {
            b.add_custom(before, korean_names(before, year), add_days(date, -1)?, Official);
        }
        if year >= first_after_year {
            b.add_custom(after, korean_names(after, year), add_days(date, 1)?, Official);
        }
    }
    Ok(())
}

fn south_korea(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    if year < 1949 {
        return Ok(());
    }
    b.new_years_day(Official)?;
    if year <= 1998 {
        korean_fixed(b, "dayAfterNewYearsDay", 1, 2)?;
    }
    if year <= 1989 {
        korean_fixed(b, "twoDaysLaterNewYearsDay", 1, 3)?;
    }
    korean_lunar_cluster(b, "seollal", "dayBeforeSeollal", "dayAfterSeollal", 1989)?;
    korean_fixed(b, "independenceMovementDay", 3, 1)?;
    if year < 2006 {
        let (month, day) = if year == 1960 { (3, 21) } else { (4, 5) };
        korean_fixed(b, "arborDay", month, day)?;
    }
    if let Some(date) = korean_lunar_holiday("buddhasBirthday", year) {
        b.add_custom(
            "buddhasBirthday",
            korean_names("buddhasBirthday", year),
            date,
            Official,
        );
    }
    if year >= 2026 {
        korean_fixed(b, "labourDay", 5, 1)?;
    }
    if year >= 1975 {
        korean_fixed(b, "childrensDay", 5, 5)?;
    }
    if year >= 1956 {
        korean_fixed(b, "memorialDay", 6, 6)?;
    }
    if !(2008..=2025).contains(&year) {
        korean_fixed(b, "constitutionDay", 7, 17)?;
    }
    korean_fixed(b, "liberationDay", 8, 15)?;
    korean_lunar_cluster(b, "chuseok", "dayBeforeChuseok", "dayAfterChuseok", 1986)?;
    if (1976..=1990).contains(&year) {
        korean_fixed(b, "armedForcesDay", 10, 1)?;
    }
    korean_fixed(b, "nationalFoundationDay", 10, 3)?;
    if !(1991..=2012).contains(&year) {
        korean_fixed(b, "hangulDay", 10, 9)?;
    }
    if (1950..=1975).contains(&year) {
        korean_fixed(b, "unitedNationsDay", 10, 24)?;
    }
    b.christmas_day(Official)?;

    if year < 2023 {
        korean_historical_substitutes(b)
    } else {
        korean_substitutes(b)
    }
}

fn korean_historical_substitutes(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    let substitutes: &[(&str, u8, u8)] = match year {
        1959 => &[("arborDay", 4, 6)],
        1960 => &[
            ("constitutionDay", 7, 18),
            ("hangulDay", 10, 10),
            ("christmasDay", 12, 26),
        ],
        1989 => &[("armedForcesDay", 10, 2)],
        2014 => &[("dayBeforeChuseok", 9, 10)],
        2015 => &[("chuseok", 9, 29)],
        2016 => &[("dayBeforeSeollal", 2, 10)],
        2017 => &[("dayAfterSeollal", 1, 30), ("dayBeforeChuseok", 10, 6)],
        2018 => &[("childrensDay", 5, 7), ("dayBeforeChuseok", 9, 26)],
        2019 => &[("childrensDay", 5, 6)],
        2020 => &[("dayAfterSeollal", 1, 27)],
        2021 => &[
            ("liberationDay", 8, 16),
            ("nationalFoundationDay", 10, 4),
            ("hangulDay", 10, 11),
        ],
        2022 => &[("dayAfterChuseok", 9, 12), ("hangulDay", 10, 10)],
        _ => &[],
    };
    for &(key, month, day) in substitutes {
        if let Some(base) = b.get_holiday(key).cloned() {
            let ty = base.holiday_type();
            b.add_substitute(base, &[], civil_date(year, month, day)?, ty)?;
        }
    }
    Ok(())
}

fn korean_substitute_weekdays(key: &str, year: i32) -> &'static [u8] {
    match key {
        "dayBeforeSeollal" | "seollal" | "dayAfterSeollal" | "dayBeforeChuseok" | "chuseok"
        | "dayAfterChuseok" => &[SUNDAY],
        "childrensDay"
        | "independenceMovementDay"
        | "liberationDay"
        | "nationalFoundationDay"
        | "hangulDay"
        | "buddhasBirthday"
        | "christmasDay" => &[SUNDAY, SATURDAY],
        "labourDay" | "constitutionDay" if year >= 2026 => &[SUNDAY, SATURDAY],
        _ => &[],
    }
}

fn korean_substitutes(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    let holidays = b.sorted_holidays_clone();
    for group in holidays.chunk_by(|a, b| a.date() == b.date()) {
        let weekday = weekday_sun0(group[0].date());
        let weekend = matches!(weekday, SUNDAY | SATURDAY);
        // PHP appends a weekend marker, then drops the last entry in each group.
        let candidates = if weekend { group } else { &group[..group.len() - 1] };
        for holiday in candidates {
            let weekdays = korean_substitute_weekdays(holiday.key(), year);
            if weekdays.is_empty() || (weekend && !weekdays.contains(&weekday)) {
                continue;
            }

            let mut date = add_days(holiday.date(), 1)?;
            while weekend_monday_offset(date).is_some() || b.is_holiday(date) {
                date = add_days(date, 1)?;
            }
            b.add_substitute(holiday.clone(), &[], date, holiday.holiday_type())?;
        }
    }
    Ok(())
}

fn iran(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    for (key, day) in [("nowruz1", 21), ("nowruz2", 22), ("nowruz3", 23), ("nowruz4", 24)] {
        b.add_fixed(key, 3, day, &[("en", "Nowruz"), ("fa", "نوروز")], Official)?;
    }
    if year >= 1979 {
        let (month, day) = if year == 2016 { (3, 31) } else { (4, 1) };
        b.add_fixed(
            "islamicRepublicDay",
            month,
            day,
            &[("en", "Ruz e Jomhuri ye Eslami"), ("fa", "روز جمهوری اسلامی")],
            Official,
        )?;
    }
    b.add_fixed(
        "sizdahBedar",
        4,
        2,
        &[("en", "Sizdah be dar"), ("fa", "سیزده بدر")],
        Official,
    )?;
    if year >= 1989 {
        b.add_fixed(
            "deathOfKhomeini",
            6,
            4,
            &[("en", "Marg e Khomeini"), ("fa", "مرگ خمینی")],
            Official,
        )?;
    }
    if year >= 1979 {
        b.add_fixed(
            "revoltOfKhordad15",
            6,
            5,
            &[("en", "Qiam e Panzdah e Khordad"), ("fa", "قیام ۱۵ خرداد")],
            Official,
        )?;
        b.add_fixed(
            "anniversaryOfIslamicRevolution",
            2,
            11,
            &[("en", "Enqelab e Eslami"), ("fa", "انقلاب اسلامی پنجاه و هفت")],
            Official,
        )?;
    }
    if year >= 1951 {
        b.add_fixed(
            "nationalizationOfTheIranianOilIndustry",
            3,
            20,
            &[("en", "Melli Shodan e Saneat e Naft"), ("fa", "ملی شدن صنعت نفت")],
            Official,
        )?;
    }
    Ok(())
}

fn uzbekistan(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    if year < 1992 {
        return Ok(());
    }

    b.new_years_day(Official)?;
    b.international_womens_day(Official)?;
    b.add_fixed(
        "nowruz",
        3,
        21,
        &[("en", "Nowruz"), ("uz_Latn", "Navroʻz bayrami")],
        Official,
    )?;
    if year <= 1998 {
        b.add_fixed(
            "victoryDay",
            5,
            9,
            &[("en", "Victory Day"), ("uz_Latn", "Gʻalaba kuni")],
            Official,
        )?;
    } else {
        b.add_fixed(
            "dayOfRemembranceAndHonour",
            5,
            9,
            &[
                ("en", "Day of Remembrance and Honour"),
                ("uz_Latn", "Xotira va qadrlash kuni"),
            ],
            Official,
        )?;
    }
    b.add_fixed(
        "independenceDay",
        9,
        1,
        &[("uz_Latn", "Mustaqillik kuni")],
        Official,
    )?;
    if year >= 1997 {
        b.add_fixed(
            "teachersDay",
            10,
            1,
            &[
                ("en", "Teachers’ and Mentors’ Day"),
                ("uz_Latn", "Oʻqituvchi va murabbiylar kuni"),
            ],
            Official,
        )?;
    }
    if year >= 1993 {
        b.add_fixed(
            "constitutionDay",
            12,
            8,
            &[
                ("en", "Constitution Day"),
                ("uz_Latn", "Oʻzbekiston Respublikasi Konstitutsiyasi kuni"),
            ],
            Official,
        )?;
    }

    let start = civil_date(2023, 4, 30)?;
    let weekend = weekend_days_for_iso(&b.iso_code);
    for holiday in b.sorted_holidays_clone() {
        let original = holiday.date();
        if original >= start && weekend.contains(&weekday_sun0(original)) {
            let mut date = add_days(original, 1)?;
            while weekend.contains(&weekday_sun0(date)) || b.is_holiday(date) {
                date = add_days(date, 1)?;
            }
            b.add_substitute(holiday, &[], date, Official)?;
        }
    }
    Ok(())
}

fn south_africa(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    if year < 1994 {
        return Ok(());
    }

    b.new_years_day(Official)?;
    b.international_workers_day(Official)?;
    b.good_friday(Official)?;
    b.christmas_day(Official)?;
    b.second_christmas_day(Official)?;

    b.add_fixed("humanRightsDay", 3, 21, &[("en", "Human Rights Day")], Official)?;
    let easter = b.easter_date()?;
    b.add_custom(
        "familyDay",
        &[("en", "Family Day")],
        add_days(easter, 1)?,
        Official,
    );
    b.add_fixed("freedomDay", 4, 27, &[("en", "Freedom Day")], Official)?;
    b.add_fixed("youthDay", 6, 16, &[("en", "Youth Day")], Official)?;
    if year == 2016 {
        b.add_fixed(
            "2016MunicipalElectionsDay",
            8,
            3,
            &[("en", "2016 Municipal Elections Day")],
            Official,
        )?;
    }
    b.add_fixed(
        "nationalWomensDay",
        8,
        9,
        &[("en", "National Women’s Day")],
        Official,
    )?;
    b.add_fixed("heritageDay", 9, 24, &[("en", "Heritage Day")], Official)?;
    b.add_fixed(
        "reconciliationDay",
        12,
        16,
        &[("en", "Day of Reconciliation")],
        Official,
    )?;
    if year == 2016 {
        b.add_fixed(
            "substituteDayOfGoodwill",
            12,
            27,
            &[("en", "Day of Goodwill observed")],
            Official,
        )?;
    }

    for holiday in b.sorted_holidays_clone() {
        if weekday_sun0(holiday.date()) == SUNDAY {
            let date = add_days(holiday.date(), 1)?;
            b.add_substitute(holiday, &[], date, Official)?;
        }
    }
    Ok(())
}

fn kenya(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    if year < 1964 {
        return Ok(());
    }

    b.new_years_day(Official)?;
    b.international_workers_day(Official)?;
    b.good_friday(Official)?;
    b.easter_monday(Official)?;
    b.christmas_day(Official)?;
    b.second_christmas_day(Official)?;

    b.add_fixed(
        "madarakaDay",
        6,
        1,
        &[("en", "Madaraka Day"), ("sw", "Siku ya Madaraka")],
        Official,
    )?;
    let october_10 = match year {
        1989..=2009 | 2018..=2019 => Some(("moiDay", "Moi Day", "Siku ya Moi")),
        2020..=2023 => Some(("utamaduniDay", "Utamaduni Day", "Siku ya Utamaduni")),
        2024.. => Some(("mazingiraDay", "Mazingira Day", "Siku ya Mazingira")),
        _ => None,
    };
    if let Some((key, en, sw)) = october_10 {
        b.add_fixed(key, 10, 10, &[("en", en), ("sw", sw)], Official)?;
    }
    let (key, en, sw) = if year <= 2009 {
        ("kenyattaDay", "Kenyatta Day", "Siku ya Kenyatta")
    } else {
        ("mashujaaDay", "Mashujaa Day", "Siku ya Mashujaa")
    };
    b.add_fixed(key, 10, 20, &[("en", en), ("sw", sw)], Official)?;
    b.add_fixed(
        "jamhuriDay",
        12,
        12,
        &[("en", "Jamhuri Day"), ("sw", "Siku ya Jamhuri")],
        Official,
    )?;

    for holiday in b.sorted_holidays_clone() {
        if weekday_sun0(holiday.date()) == SUNDAY {
            let mut date = add_days(holiday.date(), 1)?;
            while b.is_holiday(date) {
                date = add_days(date, 1)?;
            }
            b.add_substitute(holiday, &[], date, Official)?;
        }
    }
    Ok(())
}
