//! Central and Eastern European holiday providers ported from `azuyalabs/yasumi` 2.13.0 (MIT).

use jiff::civil::Date;

use crate::calendar::{
    MONDAY, SUNDAY, add_days, civil_date, next_weekday_after, nth_weekday_of_month, weekday_sun0,
};
use crate::error::HolidaysError;
use crate::holiday::{
    DEFAULT_LOCALE, Holiday,
    HolidayType::{Bank, Observance, Official, Other},
};
use crate::provider::{ProviderBuilder, weekend_days_for_iso};

pub(crate) fn populate(name: &str, b: &mut ProviderBuilder) -> Result<bool, HolidaysError> {
    match name {
        "Poland" => poland(b)?,
        "CzechRepublic" | "Czechia" => czech_republic(b)?,
        "Slovakia" => slovakia(b)?,
        "Hungary" => hungary(b)?,
        "Slovenia" => slovenia(b)?,
        "Croatia" => croatia(b)?,
        "Bosnia" => bosnia(b)?,
        "Estonia" => estonia(b)?,
        "Latvia" => latvia(b)?,
        "Lithuania" => lithuania(b)?,
        "Romania" => romania(b)?,
        "Bulgaria" => bulgaria(b)?,
        "Greece" => greece(b)?,
        "Ukraine" => ukraine(b)?,
        "Russia" => russia(b)?,
        "Georgia" => georgia(b)?,
        "Turkey" => turkey(b)?,
        _ => return Ok(false),
    }
    Ok(true)
}

// Some upstream constructors omit the display locale, using Holiday's default.
fn add_default_locale(b: &mut ProviderBuilder, key: &str, names: &[(&str, &str)], date: Date) {
    let translations = names
        .iter()
        .map(|&(locale, text)| (locale.to_owned(), text.to_owned()))
        .collect();
    b.add_holiday(Holiday::new_validated(
        key.to_owned(),
        translations,
        date,
        DEFAULT_LOCALE.to_owned(),
        Official,
    ));
}

fn poland(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();

    b.new_years_day(Official)?;
    b.international_workers_day(Official)?;
    b.all_saints_day(Official)?;
    b.assumption_of_mary(Official)?;
    b.christmas_day(Official)?;
    b.corpus_christi(Official)?;
    b.easter(Official)?;
    b.easter_monday(Official)?;
    b.epiphany(Official)?;
    b.pentecost(Official)?;
    b.second_christmas_day(Official)?;

    if year >= 2025 {
        b.christmas_eve(Official)?;
    }

    if year >= 1918 {
        b.add_fixed(
            "independenceDay",
            11,
            11,
            &[
                ("en", "Independence Day"),
                ("pl", "Narodowe Święto Niepodległości"),
            ],
            Official,
        )?;
    }
    if year >= 1791 {
        b.add_fixed(
            "constitutionDay",
            5,
            3,
            &[
                ("en", "Constitution Day"),
                ("pl", "Święto Narodowe Trzeciego Maja"),
            ],
            Official,
        )?;
    }
    Ok(())
}

fn czech_republic(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    b.new_years_day(Official)?;
    b.add_fixed(
        "czechRenewalOfIndependentStateDay",
        1,
        1,
        &[
            ("cs", "Den obnovy samostatného českého státu"),
            ("en", "Day of renewal of the independent Czech state"),
        ],
        Official,
    )?;
    b.good_friday(Official)?;
    b.easter_monday(Official)?;
    b.international_workers_day(Official)?;
    b.victory_in_europe_day(Official)?;
    b.add_fixed(
        "saintsCyrilAndMethodiusDay",
        7,
        5,
        &[
            ("cs", "Den slovanských věrozvěstů Cyrila a Metoděje"),
            ("en", "Saints Cyril and Methodius Day"),
        ],
        Official,
    )?;
    b.add_fixed(
        "janHusDay",
        7,
        6,
        &[("cs", "Den upálení mistra Jana Husa"), ("en", "Jan Hus Day")],
        Official,
    )?;
    b.add_fixed(
        "czechStateHoodDay",
        9,
        28,
        &[
            ("cs", "Den české státnosti"),
            ("en", "St. Wenceslas Day (Czech Statehood Day)"),
        ],
        Official,
    )?;
    b.add_fixed(
        "independentCzechoslovakStateDay",
        10,
        28,
        &[
            ("cs", "Den vzniku samostatného československého státu"),
            ("en", "Independent Czechoslovak State Day"),
        ],
        Official,
    )?;
    b.add_fixed(
        "struggleForFreedomAndDemocracyDay",
        11,
        17,
        &[
            ("cs", "Den boje za svobodu a demokracii"),
            ("en", "Struggle for Freedom and Democracy Day"),
        ],
        Official,
    )?;
    b.christmas_eve(Official)?;
    b.christmas_day(Official)?;
    b.second_christmas_day(Official)?;
    Ok(())
}

fn slovakia(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();

    b.add_fixed(
        "slovakIndependenceDay",
        1,
        1,
        &[
            ("sk", "Deň vzniku Slovenskej republiky"),
            ("en", "Day of the Establishment of the Slovak Republic"),
        ],
        Official,
    )?;

    b.epiphany(Bank)?;
    b.international_workers_day(Bank)?;

    if !(2025..=2026).contains(&year) {
        b.victory_in_europe_day(Bank)?;
    }

    b.add_fixed(
        "saintsCyrilAndMethodiusDay",
        7,
        5,
        &[
            ("sk", "Sviatok svätého Cyrila a Metoda"),
            ("cs", "Den slovanských věrozvěstů Cyrila a Metoděje"),
            ("en", "Saints Cyril and Methodius Day"),
        ],
        Official,
    )?;

    b.add_fixed(
        "slovakNationalUprisingDay",
        8,
        29,
        &[
            ("sk", "Výročie Slovenského národného povstania"),
            ("en", "Slovak National Uprising Day"),
        ],
        Official,
    )?;

    if year < 2024 {
        b.add_fixed(
            "slovakConstitutionDay",
            9,
            1,
            &[
                ("sk", "Deň Ústavy Slovenskej republiky"),
                ("en", "Day of the Constitution of the Slovak Republic"),
            ],
            Official,
        )?;
    }

    if !(2025..=2026).contains(&year) {
        b.add_fixed(
            "ourLadyOfSorrowsDay",
            9,
            15,
            &[
                ("sk", "Sviatok Sedembolestnej Panny Márie"),
                ("en", "Our Lady of Sorrows Day"),
            ],
            Bank,
        )?;
    }

    if year == 2018 {
        b.add_fixed(
            "declarationOfTheSlovakNation",
            10,
            30,
            &[
                ("sk", "Výročie Deklarácie slovenského národa"),
                ("en", "Anniversary of the Declaration of the Slovak Nation"),
            ],
            Official,
        )?;
    }

    b.all_saints_day(Bank)?;

    if year < 2025 {
        b.add_fixed(
            "struggleForFreedomAndDemocracyDay",
            11,
            17,
            &[
                ("sk", "Deň boja za slobodu a demokraciu"),
                ("cs", "Den boje za svobodu a demokracii"),
                ("en", "Struggle for Freedom and Democracy Day"),
            ],
            Official,
        )?;
    }

    b.christmas_eve(Bank)?;
    b.christmas_day(Bank)?;
    b.second_christmas_day(Bank)?;
    b.good_friday(Bank)?;
    b.easter_monday(Bank)?;
    Ok(())
}

fn hungary(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();

    b.new_years_day(Official)?;
    b.international_workers_day(Official)?;

    if year >= 2017 {
        b.good_friday(Official)?;
    }
    b.easter(Official)?;
    b.easter_monday(Official)?;
    b.pentecost(Observance)?;
    b.pentecost_monday(Official)?;
    b.all_saints_day(Official)?;
    if year >= 2026 {
        b.christmas_eve(Official)?;
    }
    b.christmas_day(Official)?;
    b.second_christmas_day(Official)?;

    if year >= 1927 {
        b.add_fixed(
            "memorialDay1848",
            3,
            15,
            &[
                ("en", "Memorial day of the 1848 Revolution"),
                ("hu", "Az 1848-as forradalom ünnepe"),
            ],
            Official,
        )?;
    }

    if year >= 1891 {
        b.add_fixed(
            "stateFoundation",
            8,
            20,
            &[("en", "State Foundation Day"), ("hu", "Az államalapítás ünnepe")],
            Official,
        )?;
    }

    if year >= 1991 {
        b.add_fixed(
            "memorialDay1956",
            10,
            23,
            &[
                ("en", "Memorial day of the 1956 Revolution"),
                ("hu", "Az 1956-os forradalom ünnepe"),
            ],
            Official,
        )?;
    }
    Ok(())
}

fn slovenia(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();

    b.new_years_day(Official)?;
    b.international_workers_day(Official)?;
    b.easter(Official)?;
    b.easter_monday(Official)?;
    b.pentecost(Official)?;
    b.assumption_of_mary(Official)?;
    b.christmas_day(Official)?;

    b.add_fixed(
        "secondNewYearsDay",
        1,
        2,
        &[("en", "Second New Year’s Day"), ("sl", "Novo leto (2. dan)")],
        Official,
    )?;
    if year >= 1991 {
        b.add_fixed(
            "preserenDay",
            2,
            8,
            &[
                ("en", "Prešeren Day, Slovenian Cultural Holiday"),
                ("sl", "Prešernov dan, slovenski kulturni praznik"),
            ],
            Official,
        )?;
    }
    if year >= 1945 {
        b.add_fixed(
            "uprisingAgainstOccupation",
            4,
            27,
            &[
                ("en", "Day of Uprising Against Occupation"),
                ("sl", "Dan upora proti okupatorju"),
            ],
            Official,
        )?;
    }
    b.add_fixed(
        "labourDay",
        5,
        2,
        &[("en", "Labour Day"), ("sl", "Praznik dela (2. dan)")],
        Official,
    )?;
    if year >= 1991 {
        b.add_fixed(
            "statehoodDay",
            6,
            25,
            &[("en", "Statehood Day"), ("sl", "Dan državnosti")],
            Official,
        )?;
    }
    if year >= 1992 {
        b.add_fixed(
            "reformationDay",
            10,
            31,
            &[("en", "Reformation Day"), ("sl", "Dan reformacije")],
            Official,
        )?;
    }
    b.add_fixed(
        "remembranceDay",
        11,
        1,
        &[
            ("en", "Day of Remembrance for the Dead"),
            ("sl", "Dan spomina na mrtve"),
        ],
        Official,
    )?;
    if year >= 1991 {
        b.add_fixed(
            "independenceDay",
            12,
            26,
            &[
                ("en", "Independence and Unity Day"),
                ("sl", "Dan samostojnosti in enotnosti"),
            ],
            Official,
        )?;
    }
    Ok(())
}

fn croatia(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    b.new_years_day(Official)?;
    b.international_workers_day(Official)?;
    b.epiphany(Official)?;
    b.easter(Official)?;
    b.easter_monday(Official)?;
    b.corpus_christi(Official)?;
    b.assumption_of_mary(Official)?;
    b.all_saints_day(Official)?;
    b.christmas_day(Official)?;
    b.st_stephens_day(Official)?;
    if year >= 1941 {
        b.add_fixed(
            "antifascistStruggleDay",
            6,
            22,
            &[
                ("en", "Day of Antifascist Struggle"),
                ("hr", "Dan antifašističke borbe"),
            ],
            Official,
        )?;
    }
    if year >= 1991 {
        let (month, day) = if year >= 2020 { (5, 30) } else { (6, 25) };
        b.add_fixed(
            "statehoodDay",
            month,
            day,
            &[("en", "Statehood Day"), ("hr", "Dan državnosti")],
            Official,
        )?;
    }
    if year >= 1995 {
        let names = if year >= 2020 {
            [
                (
                    "en",
                    "Victory and Homeland Thanksgiving Day and the Day of Croatian Defenders",
                ),
                (
                    "hr",
                    "Dan pobjede i domovinske zahvalnosti i Dan hrvatskih branitelja",
                ),
            ]
        } else {
            [
                ("en", "Homeland Thanksgiving Day"),
                ("hr", "Dan domovinske zahvalnosti"),
            ]
        };
        b.add_fixed("homelandThanksgiving", 8, 5, &names, Official)?;
    }
    if (1991..2020).contains(&year) {
        b.add_fixed(
            "independenceDay",
            10,
            8,
            &[("en", "Independence Day"), ("hr", "Dan neovisnosti")],
            Official,
        )?;
    }
    if year >= 2020 {
        b.add_fixed("remembranceDay", 11, 18, &[
            ("en", "Remembrance Day for Homeland War Victims and Remembrance Day for the Victims of Vukovar and Skabrnja"),
            ("hr", "Dan sjećanja na žrtve Domovinskog rata i Dan sjećanja na žrtvu Vukovara i Škabrnje"),
        ], Official)?;
    }
    Ok(())
}

fn bosnia(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();

    b.new_years_day(Official)?;
    b.international_workers_day(Official)?;
    b.easter(Official)?;
    b.all_saints_day(Official)?;
    b.christmas_day(Official)?;

    add_default_locale(
        b,
        "orthodoxChristmasDay",
        &[("en", "Orthodox Christmas Day"), ("bs_Latn", "Pravoslavni Božić")],
        civil_date(year, 1, 7)?,
    );

    if year >= 1992 {
        b.add_fixed(
            "independenceDay",
            3,
            1,
            &[("en", "Independence Day"), ("bs_Latn", "Dan Nezavisnosti")],
            Official,
        )?;
    }

    if year >= 1943 {
        b.add_fixed(
            "statehoodDay",
            11,
            25,
            &[("en", "Statehood Day"), ("bs_Latn", "Dan državnosti")],
            Official,
        )?;
    }

    b.add_fixed(
        "dayAfterNewYearsDay",
        1,
        2,
        &[
            ("en", "Day after New Year’s Day"),
            ("bs_Latn", "Nova godina - drugi dan"),
        ],
        Official,
    )?;

    b.add_fixed(
        "secondLabourDay",
        5,
        2,
        &[
            ("en", "Second Labour Day"),
            ("bs_Latn", "Praznik rada - drugi dan"),
        ],
        Official,
    )?;
    Ok(())
}

fn estonia(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();

    b.new_years_day(Official)?;
    if year >= 1918 {
        add_default_locale(
            b,
            "independenceDay",
            &[("en", "Independence Day"), ("et", "Iseseisvuspäev")],
            civil_date(year, 2, 24)?,
        );
    }
    b.good_friday(Official)?;
    b.easter(Official)?;
    b.international_workers_day(Official)?;
    b.pentecost(Official)?;
    if year >= 1934 {
        add_default_locale(
            b,
            "victoryDay",
            &[("en", "Victory Day"), ("et", "Võidupüha")],
            civil_date(year, 6, 23)?,
        );
    }
    b.st_johns_day(Official)?;
    if year >= 1991 {
        add_default_locale(
            b,
            "restorationOfIndependenceDay",
            &[
                ("en", "Day of Restoration of Independence"),
                ("et", "Taasiseseisvumispäev"),
            ],
            civil_date(year, 8, 20)?,
        );
    }
    b.christmas_eve(Official)?;
    b.christmas_day(Official)?;
    b.second_christmas_day(Official)?;
    Ok(())
}

fn latvia(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    b.new_years_day(Official)?;
    b.good_friday(Official)?;
    b.easter(Official)?;
    b.easter_monday(Official)?;
    b.pentecost(Official)?;
    b.international_workers_day(Official)?;

    if year >= 1990 {
        let date = latvian_holiday_date(b, civil_date(year, 5, 4)?)?;
        add_default_locale(
            b,
            "restorationOfIndependenceOfLatviaDay",
            &[
                ("en", "Restoration of Independence day"),
                ("lv", "Latvijas Republikas Neatkarības atjaunošanas diena"),
            ],
            date,
        );
    }
    if year >= 1992 {
        b.mothers_day(Official)?;
    }
    add_default_locale(
        b,
        "midsummerEveDay",
        &[("en", "Midsummer Eve"), ("lv", "Līgo Diena")],
        civil_date(year, 6, 23)?,
    );
    b.st_johns_day(Official)?;
    if year >= 1918 {
        let date = latvian_holiday_date(b, civil_date(year, 11, 18)?)?;
        add_default_locale(
            b,
            "proclamationOfTheRepublicOfLatviaDay",
            &[
                ("en", "Proclamation Day of the Republic of Latvia"),
                ("lv", "Latvijas Republikas proklamēšanas diena"),
            ],
            date,
        );
    }
    b.christmas_eve(Official)?;
    b.christmas_day(Official)?;
    b.second_christmas_day(Official)?;
    b.new_years_eve(Official)?;
    Ok(())
}

fn latvian_holiday_date(b: &ProviderBuilder, date: Date) -> Result<Date, HolidaysError> {
    if b.is_holiday(date) || weekend_days_for_iso(&b.iso_code).contains(&weekday_sun0(date)) {
        return next_weekday_after(date, MONDAY);
    }
    Ok(date)
}

fn lithuania(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();

    b.new_years_day(Official)?;
    if year >= 1918 {
        add_default_locale(
            b,
            "restorationOfTheStateOfLithuaniaDay",
            &[
                ("en", "Day of Restoration of the State of Lithuania"),
                ("lt", "Lietuvos valstybės atkūrimo diena"),
            ],
            civil_date(year, 2, 16)?,
        );
    }
    if year >= 1990 {
        add_default_locale(
            b,
            "restorationOfIndependenceOfLithuaniaDay",
            &[
                ("en", "Day of Restoration of Independence of Lithuania"),
                ("lt", "Lietuvos nepriklausomybės atkūrimo diena"),
            ],
            civil_date(year, 3, 11)?,
        );
    }
    b.easter(Official)?;
    b.easter_monday(Official)?;
    b.international_workers_day(Official)?;
    add_default_locale(b, "mothersDay", &[], nth_weekday_of_month(year, 5, SUNDAY, 1)?);
    add_default_locale(b, "fathersDay", &[], nth_weekday_of_month(year, 6, SUNDAY, 1)?);
    b.st_johns_day(Official)?;
    if year >= 1253 {
        b.add_fixed(
            "statehoodDay",
            7,
            6,
            &[
                ("en", "Statehood Day (Lithuania)"),
                ("lt", "Valstybės (Lietuvos karaliaus Mindaugo karūnavimo) diena"),
            ],
            Official,
        )?;
    }
    b.assumption_of_mary(Official)?;
    b.all_saints_day(Official)?;
    if year >= 2020 {
        b.add_fixed("allSoulsDay", 11, 2, &[], Official)?;
    }
    b.christmas_eve(Official)?;
    b.christmas_day(Official)?;
    b.second_christmas_day(Official)?;
    Ok(())
}

fn romania(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    let easter = b.orthodox_easter_date()?;
    b.new_years_day(Official)?;
    b.international_workers_day(Official)?;
    b.add_custom("easter", &[], easter, Official);
    b.add_custom("easterMonday", &[], add_days(easter, 1)?, Official);
    b.christmas_day(Official)?;
    b.second_christmas_day(Official)?;
    if year >= 2024 {
        b.epiphany(Official)?;
        b.add_fixed("stJohnsDay", 1, 7, &[], Official)?;
    }
    if year >= 2008 {
        b.add_custom("pentecost", &[], add_days(easter, 49)?, Official);
        b.add_custom("pentecostMonday", &[], add_days(easter, 50)?, Official);
        b.assumption_of_mary(Official)?;
    }
    b.add_fixed("dayAfterNewYearsDay", 1, 2, &[], Official)?;
    if year >= 2015 {
        b.add_fixed(
            "unitedPrincipalitiesDay",
            1,
            24,
            &[
                ("en", "Union Day / Small Union"),
                ("ro", "Unirea Principatelor Române / Mica Unire"),
            ],
            Official,
        )?;
    }
    if year >= 2012 {
        b.add_fixed("stAndrewsDay", 11, 30, &[], Official)?;
    }
    let national_day = match year {
        1866..=1947 => Some((5, 10)),
        1948..=1989 => Some((8, 23)),
        1990.. => Some((12, 1)),
        _ => None,
    };
    if let Some((month, day)) = national_day {
        b.add_fixed(
            "nationalDay",
            month,
            day,
            &[("en", "National Day"), ("ro", "Ziua Națională")],
            Official,
        )?;
    }
    if year >= 2016 {
        b.add_fixed(
            "constantinBrancusiDay",
            2,
            19,
            &[
                ("en", "Constantin Brâncuși day"),
                ("ro", "Ziua Constantin Brâncuși"),
            ],
            Observance,
        )?;
    }
    if year >= 1950 {
        let kind = if year >= 2017 { Official } else { Observance };
        b.add_fixed(
            "childrensDay",
            6,
            1,
            &[("en", "International Children’s Day"), ("ro", "Ziua Copilului")],
            kind,
        )?;
    }
    Ok(())
}

fn bulgaria(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    b.new_years_day(Official)?;
    b.international_workers_day(Official)?;
    b.st_georges_day(Official)?;
    b.christmas_eve(Official)?;
    b.christmas_day(Official)?;
    b.second_christmas_day(Official)?;
    if year >= 1990 {
        b.add_fixed(
            "educationCultureSlavonicLiteratureDay",
            5,
            24,
            &[
                (
                    "en",
                    "Bulgarian Education and Culture and Slavonic Literature Day",
                ),
                (
                    "bg",
                    "Ден на българската просвета и култура и на славянската писменост",
                ),
            ],
            Official,
        )?;
    }
    if year >= 1908 {
        b.add_fixed(
            "independenceDay",
            9,
            22,
            &[
                ("en", "Independence Day"),
                ("bg", "Ден на Независимостта на България"),
            ],
            Official,
        )?;
    }
    if year >= 1990 {
        b.add_fixed(
            "liberationDay",
            3,
            3,
            &[
                ("en", "Liberation Day"),
                ("bg", "Ден на Освобождението на България от османско иго"),
            ],
            Official,
        )?;
    }
    let easter = b.orthodox_easter_date()?;
    b.add_custom(
        "orthodoxEaster",
        &[("en", "Orthodox Easter"), ("bg", "Великден")],
        easter,
        Official,
    );
    b.add_custom(
        "orthodoxGoodFriday",
        &[("en", "Orthodox Good Friday"), ("bg", "Разпети петък")],
        add_days(easter, -2)?,
        Official,
    );
    b.add_custom(
        "orthodoxEasterMonday",
        &[("en", "Orthodox Easter Monday"), ("bg", "Велики понеделник")],
        add_days(easter, 1)?,
        Official,
    );
    // Replacing the April entry retains its original position for same-day ties.
    b.add_fixed(
        "stGeorgesDay",
        5,
        6,
        &[("bg", "Гергьовден, ден на храбростта и Българската армия")],
        Official,
    )?;
    if year >= 1885 {
        b.add_fixed(
            "unificationDay",
            9,
            6,
            &[("en", "Unification Day"), ("bg", "Ден на Съединението")],
            Official,
        )?;
    }
    Ok(())
}

fn greece(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    b.new_years_day(Official)?;
    b.international_workers_day(Official)?;
    b.epiphany(Official)?;
    b.annunciation(Official)?;
    let easter = b.orthodox_easter_date()?;
    for (key, offset) in [
        ("goodFriday", -2),
        ("easter", 0),
        ("easterMonday", 1),
        ("ascensionDay", 39),
        ("pentecost", 49),
        ("pentecostMonday", 50),
    ] {
        b.add_custom(key, &[], add_days(easter, offset)?, Official);
    }
    b.assumption_of_mary(Official)?;
    b.christmas_day(Official)?;
    b.add_fixed("threeHolyHierarchs", 1, 30, &[("el", "Τριών Ιεραρχών")], Other)?;
    b.add_custom(
        "cleanMonday",
        &[("el", "Καθαρά Δευτέρα")],
        add_days(easter, -48)?,
        Official,
    );
    if year >= 1821 {
        b.add_fixed(
            "independenceDay",
            3,
            25,
            &[("el", "Εικοστή Πέμπτη Μαρτίου")],
            Official,
        )?;
    }
    if year >= 1940 {
        b.add_fixed("ohiDay", 10, 28, &[("el", "Επέτειος του Όχι")], Official)?;
    }
    if year >= 1973 {
        b.add_fixed("polytechnio", 11, 17, &[("el", "Πολυτεχνείο")], Other)?;
    }
    Ok(())
}

fn ukraine(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    b.new_years_day(Official)?;
    add_ukrainian_holiday(b, "internationalWorkersDay", &[], civil_date(year, 5, 1)?)?;
    add_ukrainian_holiday(b, "internationalWomensDay", &[], civil_date(year, 3, 8)?)?;
    let easter = b.orthodox_easter_date()?;
    add_ukrainian_holiday(b, "easter", &[], easter)?;
    add_ukrainian_holiday(b, "pentecost", &[], add_days(easter, 49)?)?;
    if year < 2024 {
        add_ukrainian_holiday(b, "christmasDay", &[], civil_date(year, 1, 7)?)?;
    }
    if year < 2018 {
        add_ukrainian_holiday(
            b,
            "secondInternationalWorkersDay",
            &[
                ("uk", "День міжнародної солідарності трудящих"),
                ("ru", "День международной солидарности трудящихся"),
            ],
            civil_date(year, 5, 2)?,
        )?;
    }
    if year >= 2015 {
        let day = if year >= 2024 { 8 } else { 9 };
        add_ukrainian_holiday(
            b,
            "victoryDay",
            &[("uk", "День перемоги"), ("ru", "День победы")],
            civil_date(year, 5, day)?,
        )?;
    }
    if year >= 1996 {
        let day = if year >= 2024 { 15 } else { 28 };
        add_ukrainian_holiday(
            b,
            "constitutionDay",
            &[("uk", "День Конституції"), ("ru", "День Конституции")],
            civil_date(year, 6, day)?,
        )?;
    }
    if year >= 1991 {
        add_ukrainian_holiday(
            b,
            "independenceDay",
            &[("uk", "День Незалежності"), ("ru", "День Независимости")],
            civil_date(year, 8, 24)?,
        )?;
    }
    if year >= 2015 {
        let day = if year >= 2023 { 1 } else { 14 };
        add_ukrainian_holiday(
            b,
            "defenderOfUkraineDay",
            &[("uk", "День захисника України"), ("ru", "День Защитника Украины")],
            civil_date(year, 10, day)?,
        )?;
    }
    if year >= 2017 {
        b.add_fixed(
            "catholicChristmasDay",
            12,
            25,
            &[
                ("uk", "Католицький день Різдва"),
                ("ru", "Католическое рождество"),
            ],
            Official,
        )?;
    }
    Ok(())
}

fn add_ukrainian_holiday(
    b: &mut ProviderBuilder,
    key: &str,
    names: &[(&str, &str)],
    date: Date,
) -> Result<(), HolidaysError> {
    b.add_custom(key, names, date, Official);
    // Yasumi 2.13.0 applies weekend substitution during martial-law years too.
    if weekend_days_for_iso(&b.iso_code).contains(&weekday_sun0(date))
        && let Some(base) = b.get_holiday(key).cloned()
    {
        b.add_substitute(base, &[], next_weekday_after(date, MONDAY)?, Official)?;
    }
    Ok(())
}

fn russia(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    b.new_years_day(Official)?;
    for day in [2, 3, 4, 5, 6, 8] {
        b.add_fixed(
            &format!("newYearHolidaysDay{day}"),
            1,
            day,
            &[("en", "New Year’s holidays"), ("ru", "Новогодние каникулы")],
            Official,
        )?;
    }
    b.add_fixed(
        "orthodoxChristmasDay",
        1,
        7,
        &[("en", "Orthodox Christmas Day"), ("ru", "Рождество")],
        Official,
    )?;
    if year >= 1919 {
        b.add_fixed(
            "defenceOfTheFatherlandDay",
            2,
            23,
            &[
                ("en", "Defence of the Fatherland Day"),
                ("ru", "День защитника Отечества"),
            ],
            Official,
        )?;
    }
    b.international_womens_day(Official)?;
    b.add_fixed(
        "springAndLabourDay",
        5,
        1,
        &[("en", "Spring and Labour Day"), ("ru", "Праздник Весны и Труда")],
        Official,
    )?;
    b.add_fixed(
        "victoryDay",
        5,
        9,
        &[("en", "Victory Day"), ("ru", "День Победы")],
        Official,
    )?;
    if year >= 1990 {
        b.add_fixed(
            "russiaDay",
            6,
            12,
            &[("en", "Russia Day"), ("ru", "День России")],
            Official,
        )?;
    }
    if year >= 2005 {
        b.add_fixed(
            "unityDay",
            11,
            4,
            &[("en", "Unity Day"), ("ru", "День народного единства")],
            Official,
        )?;
    }
    Ok(())
}

fn georgia(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();

    b.new_years_day(Official)?;
    b.international_womens_day(Official)?;
    let easter = b.orthodox_easter_date()?;
    b.add_custom("easter", &[], easter, Official);

    b.add_fixed(
        "secondDayOfNewYear",
        1,
        2,
        &[("en", "Second day of the New Year"), ("ka", "ბედობა")],
        Official,
    )?;
    b.add_fixed(
        "orthodoxChristmasDay",
        1,
        7,
        &[("en", "Orthodox Christmas Day"), ("ka", "ქრისტეს შობა")],
        Official,
    )?;
    if year >= 1918 {
        b.add_fixed(
            "independenceDay",
            5,
            26,
            &[
                ("en", "Independence Day"),
                ("ka", "საქართველოს დამოუკიდებლობის დღე"),
            ],
            Official,
        )?;
    }
    b.add_fixed("mothersDay", 3, 3, &[], Official)?;
    if year >= 1989 {
        b.add_fixed(
            "unityDay",
            4,
            9,
            &[("en", "National Unity Day"), ("ka", "ეროვნული ერთიანობის დღე")],
            Official,
        )?;
    }
    b.add_fixed(
        "victoryDay",
        5,
        9,
        &[
            ("en", "Day of Victory over Fascism"),
            ("ka", "ფაშიზმზე გამარჯვების დღე"),
        ],
        Official,
    )?;
    b.add_fixed(
        "stAndrewsDay",
        5,
        12,
        &[
            ("en", "Saint Andrew the First-Called Day"),
            ("ka", "წმინდა ანდრია პირველწოდებულის ხსენების დღე"),
        ],
        Official,
    )?;
    b.add_fixed(
        "orthodoxEpiphanyDay",
        1,
        19,
        &[("en", "Orthodox Epiphany Day"), ("ka", "ნათლისღება")],
        Official,
    )?;
    b.add_fixed(
        "mtskhetobaDay",
        10,
        14,
        &[("en", "Day of Svetitskhoveli Cathedral"), ("ka", "მცხეთობა")],
        Official,
    )?;
    b.add_fixed(
        "stMarysDay",
        8,
        28,
        &[("en", "Saint Marys Day"), ("ka", "მარიამობა")],
        Official,
    )?;
    b.add_fixed(
        "stGeorgesDay",
        11,
        23,
        &[("en", "Saint Georges Day"), ("ka", "გიორგობა")],
        Official,
    )?;
    Ok(())
}

fn turkey(b: &mut ProviderBuilder) -> Result<(), HolidaysError> {
    let year = b.year();
    b.new_years_day(Official)?;
    if year >= 1922 {
        let name = if year >= 1981 {
            "Ulusal Egemenlik ve Çocuk Bayramı"
        } else {
            "Ulusal Egemenlik Bayramı"
        };
        b.add_fixed("nationalSovereigntyDay", 4, 23, &[("tr", name)], Official)?;
    }
    b.add_fixed("labourDay", 5, 1, &[("tr", "Emek ve Dayanışma Günü")], Official)?;
    if year >= 1920 {
        b.add_fixed(
            "commemorationAtaturk",
            5,
            19,
            &[("tr", "Atatürk’ü Anma, Gençlik ve Spor Bayramı")],
            Official,
        )?;
    }
    if year >= 2017 {
        b.add_fixed(
            "democracyDay",
            7,
            15,
            &[("tr", "Demokrasi ve Millî Birlik Günü")],
            Official,
        )?;
    }
    if year >= 1923 {
        let kind = if year >= 1926 { Official } else { Observance };
        b.add_fixed("victoryDay", 8, 30, &[("tr", "Zafer Bayramı")], kind)?;
    }
    if year >= 1924 {
        b.add_fixed("republicDay", 10, 29, &[("tr", "Cumhuriyet Bayramı")], Official)?;
    }
    Ok(())
}
