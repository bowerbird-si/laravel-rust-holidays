//! Western and Northern European holiday providers ported from `azuyalabs/yasumi` 2.13.0 (MIT).

use jiff::civil::Date;

use crate::calendar::{
    FRIDAY, MONDAY, SATURDAY, SUNDAY, TUESDAY, add_days, civil_date, last_weekday_of_month,
    next_weekday_after, nth_weekday_of_month, on_or_after_weekday, weekday_sun0,
};
use crate::error::HolidaysError;
use crate::holiday::HolidayType::{self, Bank, Observance, Official, Other};
use crate::provider::ProviderBuilder;

pub(crate) fn populate(name: &str, b: &mut ProviderBuilder) -> Result<bool, HolidaysError> {
    match name {
        "Belgium" => belgium(b)?,
        "France" => france(b)?,
        "France/BasRhin" | "France/HautRhin" | "France/Moselle" => france_alsace_moselle(b)?,
        "Netherlands" => netherlands(b)?,
        "Luxembourg" => luxembourg(b)?,
        "Ireland" => ireland(b)?,
        "UnitedKingdom" => united_kingdom(b, false)?,
        "UnitedKingdom/England" | "UnitedKingdom/Wales" => england_and_wales(b)?,
        "UnitedKingdom/NorthernIreland" => northern_ireland(b)?,
        "UnitedKingdom/Scotland" => scotland(b)?,
        "Andorra" => andorra(b)?,
        "Italy" => italy(b)?,
        "SanMarino" => san_marino(b)?,
        "Portugal" => portugal(b)?,
        "Denmark" => denmark(b)?,
        "Norway" => norway(b)?,
        "Sweden" => sweden(b)?,
        "Finland" => finland(b)?,
        _ => return Ok(false),
    }
    Ok(true)
}

fn belgium(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    b.new_years_day(Official)?;
    b.international_workers_day(Official)?;
    b.easter(Observance)?;
    b.easter_monday(Official)?;
    b.ascension_day(Official)?;
    b.pentecost(Observance)?;
    b.pentecost_monday(Official)?;
    b.christmas_day(Official)?;
    b.all_saints_day(Official)?;
    b.assumption_of_mary(Official)?;
    b.armistice_day(Official)?;
    b.add_fixed(
        "nationalDay",
        7,
        21,
        &[
            ("de", "Nationalfeiertag"),
            ("en", "Belgian National Day"),
            ("fr", "Fête nationale"),
            ("nl", "Nationale feestdag"),
        ],
        Official,
    )
}

fn france(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    b.new_years_day(Official)?;
    if year >= 1945 {
        b.victory_in_europe_day(Official)?;
    }
    b.easter_monday(Official)?;
    b.international_workers_day(Official)?;
    b.ascension_day(Official)?;
    b.assumption_of_mary(Official)?;
    b.all_saints_day(Official)?;
    if year >= 1919 {
        b.armistice_day(Official)?;
    }
    b.christmas_day(Official)?;

    if year >= 1790 {
        b.add_fixed(
            "bastilleDay",
            7,
            14,
            &[("en", "Bastille Day"), ("fr", "La Fête nationale")],
            Official,
        )?;
    }
    b.pentecost_monday(if year >= 2004 { Observance } else { Official })
}

fn france_alsace_moselle(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    france(b)?;
    b.good_friday(Official)?;
    b.st_stephens_day(Official)
}

fn netherlands(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    b.new_years_day(Official)?;
    b.international_workers_day(Other)?;
    b.valentines_day(Other)?;
    if year >= 1931 {
        b.world_animal_day(Other)?;
    }
    b.st_martins_day(Observance)?;
    b.fathers_day(Other)?;
    b.mothers_day(Other)?;

    b.easter(Official)?;
    b.easter_monday(Official)?;
    b.pentecost(Official)?;
    b.pentecost_monday(Official)?;
    b.ascension_day(Official)?;
    b.good_friday(Observance)?;
    b.ash_wednesday(Observance)?;
    b.epiphany(Other)?;
    b.christmas_day(Official)?;
    b.second_christmas_day(Official)?;

    let easter = b.easter_date()?;
    for (key, offset) in [
        ("carnivalDay", -49),
        ("secondCarnivalDay", -48),
        ("thirdCarnivalDay", -47),
    ] {
        b.add_custom(
            key,
            &[("en", "Carnival"), ("nl", "Carnaval")],
            add_days(easter, offset)?,
            Observance,
        );
    }
    b.add_fixed(
        "stNicholasDay",
        12,
        5,
        &[("en", "St. Nicholas’ Day"), ("nl", "Sinterklaas")],
        Observance,
    )?;
    b.add_fixed(
        "halloween",
        10,
        31,
        &[("en", "Halloween"), ("nl", "Halloween")],
        Observance,
    )?;
    b.add_nth_weekday(
        "princesDay",
        9,
        TUESDAY,
        3,
        &[("en", "Prince’s Day"), ("nl", "Prinsjesdag")],
        Other,
    )?;

    if (1891..=2013).contains(&year) {
        let mut date = if year <= 1948 {
            civil_date(year, 8, 31)?
        } else {
            civil_date(year, 4, 30)?
        };
        if weekday_sun0(date) == SUNDAY {
            date = add_days(date, if year < 1980 { 1 } else { -1 })?;
        }
        b.add_custom(
            "queensDay",
            &[("en", "Queen’s Day"), ("nl", "Koninginnedag")],
            date,
            Official,
        );
    }
    if year >= 2014 {
        let mut date = civil_date(year, 4, 27)?;
        if weekday_sun0(date) == SUNDAY {
            date = add_days(date, -1)?;
        }
        b.add_custom(
            "kingsDay",
            &[("en", "Kings Day"), ("nl", "Koningsdag")],
            date,
            Official,
        );
    }

    if year >= 1947 {
        b.add_fixed(
            "commemorationDay",
            5,
            4,
            &[("en", "Commemoration Day"), ("nl", "dodenherdenking")],
            Observance,
        )?;
        b.add_fixed(
            "liberationDay",
            5,
            5,
            &[("en", "Liberation Day"), ("nl", "Bevrijdingsdag")],
            if year % 5 == 0 { Official } else { Observance },
        )?;
    }

    if year == 2026 {
        b.add_fixed("dayAfterNewYearsDay", 1, 2, &[], Other)?;
    }
    if year == 2028 {
        b.add_fixed(
            "dayAfterKingsDay",
            4,
            28,
            &[("en", "Day after Kings Day"), ("nl", "Dag na Koningsdag")],
            Other,
        )?;
    }
    let ascension_friday = match year {
        2026 => 15,
        2027 => 7,
        2028 => 26,
        _ => return Ok(()),
    };
    b.add_fixed(
        "dayAfterAscensionDay",
        5,
        ascension_friday,
        &[("en", "Day after Ascension Day"), ("nl", "Dag na Hemelvaart")],
        Other,
    )
}

fn luxembourg(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    b.new_years_day(Official)?;
    b.easter_monday(Official)?;
    b.international_workers_day(Official)?;
    if b.year() >= 2019 {
        b.add_fixed(
            "europeDay",
            5,
            9,
            &[("en_US", "Europe day"), ("fr", "La Journée de l’Europe")],
            Official,
        )?;
    }
    b.ascension_day(Official)?;
    b.pentecost_monday(Official)?;
    b.add_fixed(
        "nationalDay",
        6,
        23,
        &[("en_US", "National day"), ("fr", "La Fête nationale")],
        Official,
    )?;
    b.assumption_of_mary(Official)?;
    b.all_saints_day(Official)?;
    b.christmas_day(Official)?;
    b.second_christmas_day(Official)
}

fn is_weekend(date: Date) -> bool {
    matches!(weekday_sun0(date), SUNDAY | SATURDAY)
}

fn add_weekend_substitute(
    b: &mut ProviderBuilder,
    key: &str,
    ty: HolidayType,
    substitute_date: impl FnOnce(Date) -> Result<Date, HolidaysError>,
) -> Result<(), HolidaysError> {
    if let Some(base) = b.get_holiday(key).filter(|base| is_weekend(base.date())) {
        let date = substitute_date(base.date())?;
        b.add_substitute(base.clone(), &[], date, ty)?;
    }
    Ok(())
}

fn next_monday(date: Date) -> Result<Date, HolidaysError> {
    next_weekday_after(date, MONDAY)
}

fn ireland(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    if year >= 1974 {
        b.new_years_day(Official)?;
        add_weekend_substitute(b, "newYearsDay", Official, next_monday)?;
    }
    if year >= 2023 {
        let february_first = civil_date(year, 2, 1)?;
        let date = if weekday_sun0(february_first) == FRIDAY {
            february_first
        } else {
            on_or_after_weekday(february_first, MONDAY)?
        };
        b.add_custom(
            "stBrigidsDay",
            &[("en", "Saint Brigid’s Day"), ("ga", "Lá Fhéile Bríde")],
            date,
            Official,
        );
    }
    b.good_friday(Observance)?;
    b.easter(Observance)?;
    b.easter_monday(Official)?;
    b.pentecost(Observance)?;
    if year <= 1973 {
        b.pentecost_monday(Official)?;
    }

    b.add_fixed(
        "christmasDay",
        12,
        25,
        &[("en", "Christmas Day"), ("ga", "Lá Nollag")],
        Official,
    )?;
    add_weekend_substitute(b, "christmasDay", Official, |date| {
        next_weekday_after(date, TUESDAY)
    })?;
    b.st_stephens_day(Official)?;
    add_weekend_substitute(b, "stStephensDay", Official, next_monday)?;

    if year >= 1903 {
        b.add_fixed(
            "stPatricksDay",
            3,
            17,
            &[("en", "St. Patrick’s Day"), ("ga", "Lá Fhéile Pádraig")],
            Official,
        )?;
        add_weekend_substitute(b, "stPatricksDay", Official, next_monday)?;
    }
    if year >= 1994 {
        b.add_nth_weekday(
            "mayDay",
            5,
            MONDAY,
            1,
            &[("en", "May Day"), ("ga", "Lá Bealtaine")],
            Official,
        )?;
    }
    if year >= 1974 {
        b.add_nth_weekday(
            "juneHoliday",
            6,
            MONDAY,
            1,
            &[("en", "June Holiday"), ("ga", "Lá Saoire i mí an Mheithimh")],
            Official,
        )?;
    }
    b.add_nth_weekday(
        "augustHoliday",
        8,
        MONDAY,
        1,
        &[("en", "August Holiday"), ("ga", "Lá Saoire i mí Lúnasa")],
        Official,
    )?;
    if year >= 1977 {
        b.add_last_weekday(
            "octoberHoliday",
            10,
            MONDAY,
            &[
                ("en", "October Holiday"),
                ("ga", "Lá Saoire i mí Dheireadh Fómhair"),
            ],
            Official,
        )?;
    }
    Ok(())
}

fn united_kingdom(b: &mut ProviderBuilder, scottish_summer: bool) -> Result<(), HolidaysError> {
    let year = b.year();
    if year >= 1871 {
        let mut date = civil_date(year, 1, 1)?;
        if is_weekend(date) {
            date = next_monday(date)?;
        }
        let ty = if year < 1974 { Observance } else { Bank };
        b.add_custom("newYearsDay", &[], date, ty);
    }
    uk_may_day_bank_holiday(b)?;
    uk_spring_bank_holiday(b)?;
    uk_summer_bank_holiday(b, scottish_summer)?;
    b.good_friday(Official)?;
    uk_christmas_holidays(b, Official)?;

    if year == 2022 {
        b.add_fixed(
            "platinumJubileeBankHoliday",
            6,
            3,
            &[("en", "Platinum Jubilee Bank Holiday")],
            Bank,
        )?;
    }
    let mothering_sunday = add_days(b.easter_date()?, -21)?;
    b.add_custom(
        "motheringSunday",
        &[("en", "Mothering Sunday")],
        mothering_sunday,
        Other,
    );
    if year == 2022 {
        b.add_fixed(
            "queenElizabethFuneralBankHoliday",
            9,
            19,
            &[("en", "Queen Elizabeth II’s State Funeral Bank Holiday")],
            Bank,
        )?;
    }
    if year == 2023 {
        b.add_fixed(
            "kingCharlesCoronationBankHoliday",
            5,
            8,
            &[("en", "King Charles III’s Coronation Bank Holiday")],
            Bank,
        )?;
    }
    Ok(())
}

fn uk_may_day_bank_holiday(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    if year >= 1978 {
        let date = match year {
            1995 | 2020 => civil_date(year, 5, 8)?,
            _ => nth_weekday_of_month(year, 5, MONDAY, 1)?,
        };
        b.add_custom("mayDayBankHoliday", &[("en", "May Day Bank Holiday")], date, Bank);
    }
    Ok(())
}

fn uk_spring_bank_holiday(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    if year >= 1965 {
        let date = match year {
            2002 | 2012 => civil_date(year, 6, 4)?,
            2022 => civil_date(year, 6, 2)?,
            _ => last_weekday_of_month(year, 5, MONDAY)?,
        };
        b.add_custom("springBankHoliday", &[("en", "Spring Bank Holiday")], date, Bank);
    }
    Ok(())
}

fn uk_summer_bank_holiday(b: &mut ProviderBuilder, scottish_summer: bool) -> Result<(), HolidaysError> {
    let year = b.year();
    if year >= 1871 {
        let (date, name) = if scottish_summer || year < 1965 {
            (nth_weekday_of_month(year, 8, MONDAY, 1)?, "August Bank Holiday")
        } else if matches!(year, 1968 | 1969) {
            (nth_weekday_of_month(year, 9, MONDAY, 1)?, "Summer Bank Holiday")
        } else {
            (last_weekday_of_month(year, 8, MONDAY)?, "Summer Bank Holiday")
        };
        b.add_custom("summerBankHoliday", &[("en", name)], date, Bank);
    }
    Ok(())
}

fn uk_christmas_holidays(b: &mut ProviderBuilder, christmas_type: HolidayType) -> Result<(), HolidaysError> {
    b.christmas_day(christmas_type)?;
    b.second_christmas_day(Bank)?;
    add_weekend_substitute(b, "christmasDay", Bank, |date| add_days(date, 2))?;
    add_weekend_substitute(b, "secondChristmasDay", Bank, |date| add_days(date, 2))
}

fn england_and_wales(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    united_kingdom(b, false)?;
    b.easter_monday(Bank)
}

fn northern_ireland(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    england_and_wales(b)?;
    let year = b.year();
    if year >= 1971 {
        b.add_fixed("stPatricksDay", 3, 17, &[("en", "St. Patrick’s Day")], Bank)?;
        add_weekend_substitute(b, "stPatricksDay", Bank, next_monday)?;
    }
    if year >= 1926 {
        b.add_fixed("battleOfTheBoyne", 7, 12, &[("en", "Battle of the Boyne")], Bank)?;
        add_weekend_substitute(b, "battleOfTheBoyne", Bank, next_monday)?;
    }
    Ok(())
}

fn scotland(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    united_kingdom(b, true)?;

    // Replacing an inherited holiday by key keeps its original position for same-day ties.
    let year = b.year();
    if year >= 1871 {
        let ty = if year < 1974 { Observance } else { Bank };
        b.new_years_day(ty)?;
        b.add_fixed("secondNewYearsDay", 1, 2, &[], ty)?;
        add_weekend_substitute(b, "newYearsDay", ty, |date| add_days(date, 2))?;
        add_weekend_substitute(b, "secondNewYearsDay", ty, |date| add_days(date, 2))?;
    }
    uk_may_day_bank_holiday(b)?;
    uk_spring_bank_holiday(b)?;
    uk_summer_bank_holiday(b, true)?;
    b.good_friday(Bank)?;
    if year >= 2007 {
        b.add_fixed("stAndrewsDay", 11, 30, &[], Bank)?;
        add_weekend_substitute(b, "stAndrewsDay", Bank, next_monday)?;
    }
    uk_christmas_holidays(b, Bank)
}

fn andorra(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    b.new_years_day(Official)?;
    b.international_workers_day(Official)?;
    b.epiphany(Official)?;
    b.good_friday(Official)?;
    b.easter_monday(Official)?;
    b.pentecost_monday(Official)?;
    b.assumption_of_mary(Official)?;
    b.all_saints_day(Official)?;
    b.immaculate_conception(Official)?;
    b.christmas_day(Official)?;
    b.st_stephens_day(Official)?;

    let carnival = add_days(b.easter_date()?, -47)?;
    b.add_custom(
        "carnival",
        &[
            ("ca", "Dimarts Gras"),
            ("en", "Carnival"),
            ("es", "Martes de Carnaval"),
        ],
        carnival,
        Official,
    );
    if b.year() >= 1993 {
        b.add_fixed(
            "constitutionDay",
            3,
            14,
            &[
                ("ca", "Dia de la Constitució"),
                ("en", "Constitution Day"),
                ("es", "Día de la Constitución"),
            ],
            Official,
        )?;
    }
    b.add_fixed(
        "meritxellDay",
        9,
        8,
        &[
            ("ca", "Dia de la Mare de Déu de Meritxell"),
            ("en", "Our Lady of Meritxell Day"),
            ("es", "Día de Nuestra Señora de Meritxell"),
        ],
        Official,
    )
}

fn italy(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    b.new_years_day(Official)?;
    b.epiphany(Official)?;
    b.easter(Official)?;
    b.easter_monday(Official)?;
    b.international_workers_day(Official)?;
    b.assumption_of_mary(Official)?;
    b.all_saints_day(Official)?;
    b.immaculate_conception(Official)?;
    b.christmas_day(Official)?;
    b.st_stephens_day(Official)?;

    if year >= 1949 {
        b.add_fixed(
            "liberationDay",
            4,
            25,
            &[("it", "Festa della Liberazione")],
            Official,
        )?;
    }
    if year >= 1946 {
        b.add_fixed("republicDay", 6, 2, &[("it", "Festa della Repubblica")], Official)?;
    }
    if year >= 2026 {
        b.add_fixed(
            "sanFrancescoAssisi",
            10,
            4,
            &[("it", "Festa di San Francesco d’Assisi")],
            Official,
        )?;
    }
    Ok(())
}

fn san_marino(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    b.new_years_day(Official)?;
    b.international_workers_day(Official)?;
    b.epiphany(Official)?;
    b.easter(Official)?;
    b.easter_monday(Official)?;
    b.corpus_christi(Official)?;
    b.assumption_of_mary(Official)?;
    b.all_saints_day(Official)?;
    b.immaculate_conception(Official)?;
    b.christmas_day(Official)?;
    b.st_stephens_day(Official)?;

    b.add_fixed(
        "feastOfSaintAgatha",
        2,
        5,
        &[("it", "Festa di Sant’Agata"), ("en", "Feast of Saint Agatha")],
        Official,
    )?;
    if year >= 1906 {
        b.add_fixed(
            "anniversaryOfArengo",
            3,
            25,
            &[
                ("it", "Anniversario dell’Arengo"),
                ("en", "Anniversary of the Arengo"),
            ],
            Official,
        )?;
    }
    let investiture = &[
        ("it", "Investitura dei Capitani Reggenti"),
        ("en", "Investiture of the Captains Regent"),
    ];
    b.add_fixed("investitureCaptainsRegentApril", 4, 1, investiture, Official)?;
    if year >= 1944 {
        b.add_fixed(
            "fallOfFascism",
            7,
            28,
            &[("it", "Caduta del Fascismo"), ("en", "Fall of Fascism")],
            Official,
        )?;
    }
    b.add_fixed(
        "foundationDay",
        9,
        3,
        &[
            ("it", "Anniversario della Fondazione della Repubblica"),
            ("en", "Foundation Day"),
        ],
        Official,
    )?;
    b.add_fixed("investitureCaptainsRegentOctober", 10, 1, investiture, Official)?;
    b.add_fixed(
        "commemorationOfTheFallen",
        11,
        2,
        &[
            ("it", "Commemorazione dei Defunti"),
            ("en", "Commemoration of the Fallen"),
        ],
        Official,
    )
}

fn portugal(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    let suspended = (2013..=2015).contains(&year);
    b.new_years_day(Official)?;
    b.good_friday(Official)?;
    b.easter(Official)?;
    if year >= 1974 {
        b.add_fixed("25thApril", 4, 25, &[("pt", "Dia da Liberdade")], Official)?;
    }
    b.international_workers_day(Official)?;
    if !suspended {
        b.corpus_christi(Official)?;
    }
    if year <= 1932 || year >= 1974 {
        b.add_fixed("portugalDay", 6, 10, &[("pt", "Dia de Portugal")], Official)?;
    }
    b.assumption_of_mary(Official)?;
    if year >= 1910 && !suspended {
        b.add_fixed(
            "portugueseRepublic",
            10,
            5,
            &[("pt", "Implantação da República Portuguesa")],
            Official,
        )?;
    }
    if !suspended {
        b.all_saints_day(Official)?;
        if year >= 1850 {
            b.add_fixed(
                "restorationOfIndependence",
                12,
                1,
                &[("pt", "Restauração da Independência")],
                Official,
            )?;
        }
    }
    b.immaculate_conception(Official)?;
    b.christmas_day(Official)
}

fn denmark(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    b.new_years_day(Official)?;
    b.maundy_thursday(Official)?;
    b.good_friday(Official)?;
    b.easter(Official)?;
    b.easter_monday(Official)?;
    b.ascension_day(Official)?;
    b.pentecost(Official)?;
    b.pentecost_monday(Official)?;
    b.christmas_day(Official)?;
    b.second_christmas_day(Official)?;
    if (1686..=2023).contains(&year) {
        // PHP parses the fourth Friday from the civil date returned by the Easter calculation.
        let first_friday = next_weekday_after(b.easter_date()?, FRIDAY)?;
        b.add_custom(
            "greatPrayerDay",
            &[("da", "store bededag")],
            add_days(first_friday, 21)?,
            Official,
        );
    }
    b.international_workers_day(Observance)?;
    b.christmas_eve(Observance)?;
    b.new_years_eve(Observance)?;
    if year >= 1849 {
        b.add_fixed("constitutionDay", 6, 5, &[("da", "grundlovsdag")], Observance)?;
    }
    Ok(())
}

fn norway(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    b.new_years_day(Official)?;
    b.international_workers_day(Official)?;
    b.maundy_thursday(Official)?;
    b.good_friday(Official)?;
    b.easter(Official)?;
    b.easter_monday(Official)?;
    b.ascension_day(Official)?;
    b.pentecost(Official)?;
    b.pentecost_monday(Official)?;
    b.christmas_day(Official)?;
    b.second_christmas_day(Official)?;
    if b.year() >= 1836 {
        b.add_fixed("constitutionDay", 5, 17, &[("nb", "grunnlovsdagen")], Official)?;
    }
    Ok(())
}

fn sweden(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    b.new_years_day(Official)?;
    b.international_workers_day(Official)?;
    b.epiphany(Official)?;
    b.add_fixed("epiphanyEve", 1, 5, &[], Observance)?;
    b.add_fixed("walpurgisEve", 4, 30, &[], Observance)?;
    b.good_friday(Official)?;
    b.easter(Official)?;
    b.easter_monday(Official)?;
    b.ascension_day(Official)?;
    b.pentecost(Official)?;

    let midsummer = on_or_after_weekday(civil_date(year, 6, 20)?, SATURDAY)?;
    b.add_custom("stJohnsDay", &[], midsummer, Official);
    b.add_custom("stJohnsEve", &[], add_days(midsummer, -1)?, Observance);

    let all_saints = on_or_after_weekday(civil_date(year, 10, 31)?, SATURDAY)?;
    b.add_custom("allSaintsDay", &[], all_saints, Official);
    b.add_custom("allSaintsEve", &[], add_days(all_saints, -1)?, Observance);

    b.christmas_eve(Observance)?;
    b.christmas_day(Official)?;
    b.second_christmas_day(Official)?;
    b.new_years_eve(Observance)?;
    if year >= 1916 {
        let name = if year < 1983 {
            "Svenska flaggans dag"
        } else {
            "Sveriges nationaldag"
        };
        b.add_fixed("nationalDay", 6, 6, &[("sv", name)], Official)?;
    }
    Ok(())
}

fn finland(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    b.new_years_day(Official)?;
    b.international_workers_day(Official)?;
    b.epiphany(Official)?;
    b.good_friday(Official)?;
    b.easter(Official)?;
    b.easter_monday(Official)?;
    b.ascension_day(Official)?;
    b.pentecost(Official)?;

    if year < 1955 {
        b.st_johns_day(Official)?;
    } else {
        let midsummer = on_or_after_weekday(civil_date(year, 6, 20)?, SATURDAY)?;
        b.add_custom("stJohnsDay", &[], midsummer, Official);
    }
    let all_saints = on_or_after_weekday(civil_date(year, 10, 31)?, SATURDAY)?;
    b.add_custom("allSaintsDay", &[], all_saints, Official);
    b.christmas_day(Official)?;
    b.second_christmas_day(Official)?;

    if year >= 1917 {
        b.add_fixed("independenceDay", 12, 6, &[("fi", "Itsenäisyyspäivä")], Official)?;
    }
    Ok(())
}
