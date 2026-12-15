// Generated from azuyalabs/yasumi 2.13.0 (commit d2fa2136388e068b9501fb0a55ffcb11293af468).
// Upstream licence: MIT (Copyright (c) 2015 - 2026 AzuyaLabs).
// Generator: scripts/generate_data.py
//
// Do not edit by hand; regenerate with `python3 scripts/generate_data.py`.

/// ISO 3166-2 code to canonical provider name (sorted by ISO code).
pub(crate) const PROVIDERS: &[(&str, &str)] = &[
    ("AD", "Andorra"),
    ("AR", "Argentina"),
    ("AT", "Austria"),
    ("AT-1", "Austria/Burgenland"),
    ("AT-2", "Austria/Carinthia"),
    ("AT-3", "Austria/LowerAustria"),
    ("AT-4", "Austria/UpperAustria"),
    ("AT-5", "Austria/Salzburg"),
    ("AT-6", "Austria/Styria"),
    ("AT-7", "Austria/Tyrol"),
    ("AT-8", "Austria/Vorarlberg"),
    ("AT-9", "Austria/Vienna"),
    ("AU", "Australia"),
    ("AU-ACT", "Australia/AustralianCapitalTerritory"),
    ("AU-NSW", "Australia/NewSouthWales"),
    ("AU-NT", "Australia/NorthernTerritory"),
    ("AU-QLD", "Australia/Queensland"),
    ("AU-QLD-BRI", "Australia/Queensland/Brisbane"),
    ("AU-SA", "Australia/SouthAustralia"),
    ("AU-TAS", "Australia/Tasmania"),
    ("AU-TAS-CN", "Australia/Tasmania/CentralNorth"),
    ("AU-TAS-FI", "Australia/Tasmania/FlindersIsland"),
    ("AU-TAS-KI", "Australia/Tasmania/KingIsland"),
    ("AU-TAS-NE", "Australia/Tasmania/Northeast"),
    ("AU-TAS-NW", "Australia/Tasmania/Northwest"),
    ("AU-TAS-NW-CH", "Australia/Tasmania/Northwest/CircularHead"),
    ("AU-TAS-SOU", "Australia/Tasmania/South"),
    ("AU-TAS-SOU-SE", "Australia/Tasmania/South/Southeast"),
    ("AU-VIC", "Australia/Victoria"),
    ("AU-WA", "Australia/WesternAustralia"),
    ("BA", "Bosnia"),
    ("BE", "Belgium"),
    ("BG", "Bulgaria"),
    ("BR", "Brazil"),
    ("CA", "Canada"),
    ("CA-AB", "Canada/Alberta"),
    ("CA-BC", "Canada/BritishColumbia"),
    ("CA-MB", "Canada/Manitoba"),
    ("CA-NB", "Canada/NewBrunswick"),
    ("CA-NL", "Canada/NewfoundlandAndLabrador"),
    ("CA-NS", "Canada/NovaScotia"),
    ("CA-NT", "Canada/NorthwestTerritories"),
    ("CA-NU", "Canada/Nunavut"),
    ("CA-ON", "Canada/Ontario"),
    ("CA-PE", "Canada/PrinceEdwardIsland"),
    ("CA-QC", "Canada/Quebec"),
    ("CA-SK", "Canada/Saskatchewan"),
    ("CA-YT", "Canada/Yukon"),
    ("CH", "Switzerland"),
    ("CH-AG", "Switzerland/Aargau"),
    ("CH-AI", "Switzerland/AppenzellInnerrhoden"),
    ("CH-AR", "Switzerland/AppenzellAusserrhoden"),
    ("CH-BE", "Switzerland/Bern"),
    ("CH-BL", "Switzerland/BaselLandschaft"),
    ("CH-BS", "Switzerland/BaselStadt"),
    ("CH-FR", "Switzerland/Fribourg"),
    ("CH-GE", "Switzerland/Geneva"),
    ("CH-GL", "Switzerland/Glarus"),
    ("CH-GR", "Switzerland/Grisons"),
    ("CH-JU", "Switzerland/Jura"),
    ("CH-LU", "Switzerland/Lucerne"),
    ("CH-NE", "Switzerland/Neuchatel"),
    ("CH-NW", "Switzerland/Nidwalden"),
    ("CH-OW", "Switzerland/Obwalden"),
    ("CH-SG", "Switzerland/StGallen"),
    ("CH-SH", "Switzerland/Schaffhausen"),
    ("CH-SO", "Switzerland/Solothurn"),
    ("CH-SZ", "Switzerland/Schwyz"),
    ("CH-TG", "Switzerland/Thurgau"),
    ("CH-TI", "Switzerland/Ticino"),
    ("CH-UR", "Switzerland/Uri"),
    ("CH-VD", "Switzerland/Vaud"),
    ("CH-VS", "Switzerland/Valais"),
    ("CH-ZG", "Switzerland/Zug"),
    ("CH-ZH", "Switzerland/Zurich"),
    ("CO", "Colombia"),
    ("CZ", "CzechRepublic"),
    ("DE", "Germany"),
    ("DE-BB", "Germany/Brandenburg"),
    ("DE-BE", "Germany/Berlin"),
    ("DE-BW", "Germany/BadenWurttemberg"),
    ("DE-BY", "Germany/Bavaria"),
    ("DE-HB", "Germany/Bremen"),
    ("DE-HE", "Germany/Hesse"),
    ("DE-HH", "Germany/Hamburg"),
    ("DE-MV", "Germany/MecklenburgWesternPomerania"),
    ("DE-NI", "Germany/LowerSaxony"),
    ("DE-NW", "Germany/NorthRhineWestphalia"),
    ("DE-RP", "Germany/RhinelandPalatinate"),
    ("DE-SH", "Germany/SchleswigHolstein"),
    ("DE-SL", "Germany/Saarland"),
    ("DE-SN", "Germany/Saxony"),
    ("DE-ST", "Germany/SaxonyAnhalt"),
    ("DE-TH", "Germany/Thuringia"),
    ("DK", "Denmark"),
    ("EC", "Ecuador"),
    ("EE", "Estonia"),
    ("ES", "Spain"),
    ("ES-AN", "Spain/Andalusia"),
    ("ES-AR", "Spain/Aragon"),
    ("ES-AS", "Spain/Asturias"),
    ("ES-CB", "Spain/Cantabria"),
    ("ES-CE", "Spain/Ceuta"),
    ("ES-CL", "Spain/CastileAndLeon"),
    ("ES-CM", "Spain/CastillaLaMancha"),
    ("ES-CN", "Spain/CanaryIslands"),
    ("ES-CT", "Spain/Catalonia"),
    ("ES-EX", "Spain/Extremadura"),
    ("ES-GA", "Spain/Galicia"),
    ("ES-IB", "Spain/BalearicIslands"),
    ("ES-MC", "Spain/RegionOfMurcia"),
    ("ES-MD", "Spain/CommunityOfMadrid"),
    ("ES-ML", "Spain/Melilla"),
    ("ES-NC", "Spain/Navarre"),
    ("ES-PV", "Spain/BasqueCountry"),
    ("ES-RI", "Spain/LaRioja"),
    ("ES-VC", "Spain/ValencianCommunity"),
    ("FI", "Finland"),
    ("FR", "France"),
    ("FR-57", "France/Moselle"),
    ("FR-67", "France/BasRhin"),
    ("FR-68", "France/HautRhin"),
    ("GB", "UnitedKingdom"),
    ("GB-ENG", "UnitedKingdom/England"),
    ("GB-NIR", "UnitedKingdom/NorthernIreland"),
    ("GB-SCT", "UnitedKingdom/Scotland"),
    ("GB-WLS", "UnitedKingdom/Wales"),
    ("GE", "Georgia"),
    ("GR", "Greece"),
    ("HR", "Croatia"),
    ("HU", "Hungary"),
    ("IE", "Ireland"),
    ("IR", "Iran"),
    ("IT", "Italy"),
    ("JP", "Japan"),
    ("KE", "Kenya"),
    ("KR", "SouthKorea"),
    ("LT", "Lithuania"),
    ("LU", "Luxembourg"),
    ("LV", "Latvia"),
    ("MX", "Mexico"),
    ("NL", "Netherlands"),
    ("NO", "Norway"),
    ("NZ", "NewZealand"),
    ("PL", "Poland"),
    ("PT", "Portugal"),
    ("RO", "Romania"),
    ("RU", "Russia"),
    ("SE", "Sweden"),
    ("SI", "Slovenia"),
    ("SK", "Slovakia"),
    ("SM", "SanMarino"),
    ("TR", "Turkey"),
    ("UA", "Ukraine"),
    ("US", "USA"),
    ("US-NYSE", "USA/NYSE"),
    ("UZ", "Uzbekistan"),
    ("VE", "Venezuela"),
    ("ZA", "SouthAfrica"),
];

/// Country-specific weekend weekday indices (0 = Sunday .. 6 = Saturday).
pub(crate) const WEEKEND_DATA: &[(&str, &[u8])] = &[
    ("AE", &[5, 6]),
    ("AF", &[4, 5]),
    ("BH", &[5, 6]),
    ("DZ", &[5, 6]),
    ("EG", &[5, 6]),
    ("IL", &[5, 6]),
    ("IN", &[0]),
    ("IQ", &[5, 6]),
    ("IR", &[5]),
    ("JO", &[5, 6]),
    ("KW", &[5, 6]),
    ("LY", &[5, 6]),
    ("MA", &[5, 6]),
    ("OM", &[5, 6]),
    ("QA", &[5, 6]),
    ("SA", &[5, 6]),
    ("SD", &[5, 6]),
    ("SY", &[5, 6]),
    ("TN", &[5, 6]),
    ("YE", &[5, 6]),
];

/// Reference source URLs per canonical provider name.
pub(crate) const PROVIDER_SOURCES: &[(&str, &[&str])] = &[
    (
        "Andorra",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Andorra",
            "https://wit.ad/en/calendar-public-holidays-in-andorra/",
        ],
    ),
    (
        "Argentina",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Argentina",
            "https://www.argentina.gob.ar/interior/feriados-nacionales-2025",
            "https://www.argentina.gob.ar/normativa/nacional/ley-27399-281835/texto",
            "https://www.argentina.gob.ar/normativa/nacional/decreto-789-2021-356678/texto",
        ],
    ),
    (
        "Australia",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Australia"],
    ),
    (
        "Australia/AustralianCapitalTerritory",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Australia"],
    ),
    (
        "Australia/NewSouthWales",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Australia"],
    ),
    (
        "Australia/NorthernTerritory",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Australia"],
    ),
    (
        "Australia/Queensland",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Australia"],
    ),
    (
        "Australia/Queensland/Brisbane",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Australia"],
    ),
    (
        "Australia/SouthAustralia",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Australia"],
    ),
    (
        "Australia/Tasmania",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Australia"],
    ),
    (
        "Australia/Tasmania/CentralNorth",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Australia"],
    ),
    (
        "Australia/Tasmania/FlindersIsland",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Australia"],
    ),
    (
        "Australia/Tasmania/KingIsland",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Australia"],
    ),
    (
        "Australia/Tasmania/Northeast",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Australia"],
    ),
    (
        "Australia/Tasmania/Northwest",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Australia"],
    ),
    (
        "Australia/Tasmania/Northwest/CircularHead",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Australia"],
    ),
    (
        "Australia/Tasmania/South",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Australia"],
    ),
    (
        "Australia/Tasmania/South/Southeast",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Australia"],
    ),
    (
        "Australia/Victoria",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Australia"],
    ),
    (
        "Australia/WesternAustralia",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Australia"],
    ),
    (
        "Austria",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Austria",
            "https://de.wikipedia.org/wiki/Feiertage_in_%C3%96sterreich",
        ],
    ),
    (
        "Austria/Burgenland",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Austria",
            "https://de.wikipedia.org/wiki/Feiertage_in_%C3%96sterreich",
        ],
    ),
    (
        "Austria/Carinthia",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Austria",
            "https://de.wikipedia.org/wiki/Feiertage_in_%C3%96sterreich",
        ],
    ),
    (
        "Austria/LowerAustria",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Austria",
            "https://de.wikipedia.org/wiki/Feiertage_in_%C3%96sterreich",
        ],
    ),
    (
        "Austria/Salzburg",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Austria",
            "https://de.wikipedia.org/wiki/Feiertage_in_%C3%96sterreich",
        ],
    ),
    (
        "Austria/Styria",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Austria",
            "https://de.wikipedia.org/wiki/Feiertage_in_%C3%96sterreich",
        ],
    ),
    (
        "Austria/Tyrol",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Austria",
            "https://de.wikipedia.org/wiki/Feiertage_in_%C3%96sterreich",
        ],
    ),
    (
        "Austria/UpperAustria",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Austria",
            "https://de.wikipedia.org/wiki/Feiertage_in_%C3%96sterreich",
        ],
    ),
    (
        "Austria/Vienna",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Austria",
            "https://de.wikipedia.org/wiki/Feiertage_in_%C3%96sterreich",
        ],
    ),
    (
        "Austria/Vorarlberg",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Austria",
            "https://de.wikipedia.org/wiki/Feiertage_in_%C3%96sterreich",
        ],
    ),
    (
        "Belgium",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Belgium"],
    ),
    (
        "Bosnia",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Bosnia_and_Herzegovina",
            "https://bs.wikipedia.org/wiki/Praznici_i_blagdani_u_Bosni_i_Hercegovini",
        ],
    ),
    (
        "Brazil",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Brazil"],
    ),
    (
        "Bulgaria",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Bulgaria",
            "https://bg.wikipedia.org/wiki/%D0%9E%D1%84%D0%B8%D1%86%D0%B8%D0%B0%D0%BB%D0%BD%D0%B8_%D0%BF%D1%80%D0%B0%D0%B7%D0%BD%D0%B8%D1%86%D0%B8_%D0%B2_%D0%91%D1%8A%D0%BB%D0%B3%D0%B0%D1%80%D0%B8%D1%8F",
        ],
    ),
    (
        "Canada",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Canada",
            "https://www.canada.ca/en/services/jobs/workplace/federal-labour-standards/vacations-holidays.html",
        ],
    ),
    (
        "Canada/Alberta",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Canada",
            "https://www.canada.ca/en/services/jobs/workplace/federal-labour-standards/vacations-holidays.html",
        ],
    ),
    (
        "Canada/BritishColumbia",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Canada",
            "https://www.canada.ca/en/services/jobs/workplace/federal-labour-standards/vacations-holidays.html",
        ],
    ),
    (
        "Canada/Manitoba",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Canada",
            "https://www.canada.ca/en/services/jobs/workplace/federal-labour-standards/vacations-holidays.html",
        ],
    ),
    (
        "Canada/NewBrunswick",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Canada",
            "https://www.canada.ca/en/services/jobs/workplace/federal-labour-standards/vacations-holidays.html",
        ],
    ),
    (
        "Canada/NewfoundlandAndLabrador",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Canada",
            "https://www.canada.ca/en/services/jobs/workplace/federal-labour-standards/vacations-holidays.html",
        ],
    ),
    (
        "Canada/NorthwestTerritories",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Canada",
            "https://www.canada.ca/en/services/jobs/workplace/federal-labour-standards/vacations-holidays.html",
        ],
    ),
    (
        "Canada/NovaScotia",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Canada",
            "https://www.canada.ca/en/services/jobs/workplace/federal-labour-standards/vacations-holidays.html",
        ],
    ),
    (
        "Canada/Nunavut",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Canada",
            "https://www.canada.ca/en/services/jobs/workplace/federal-labour-standards/vacations-holidays.html",
        ],
    ),
    (
        "Canada/Ontario",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Canada",
            "https://www.canada.ca/en/services/jobs/workplace/federal-labour-standards/vacations-holidays.html",
        ],
    ),
    (
        "Canada/PrinceEdwardIsland",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Canada",
            "https://www.canada.ca/en/services/jobs/workplace/federal-labour-standards/vacations-holidays.html",
        ],
    ),
    (
        "Canada/Quebec",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Canada",
            "https://www.canada.ca/en/services/jobs/workplace/federal-labour-standards/vacations-holidays.html",
        ],
    ),
    (
        "Canada/Saskatchewan",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Canada",
            "https://www.canada.ca/en/services/jobs/workplace/federal-labour-standards/vacations-holidays.html",
        ],
    ),
    (
        "Canada/Yukon",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Canada",
            "https://www.canada.ca/en/services/jobs/workplace/federal-labour-standards/vacations-holidays.html",
        ],
    ),
    (
        "Colombia",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Colombia",
            "https://www.funcionpublica.gov.co/eva/gestornormativo/norma.php?i=4954",
            "https://www.secretariasenado.gov.co/senado/basedoc/ley_0051_1983.html",
            "https://www.dian.gov.co/dian/entidad/Paginas/Calendario-Tributario.aspx",
        ],
    ),
    (
        "Croatia",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Croatia",
            "https://sh.wikipedia.org/wiki/Praznici_u_Hrvatskoj",
            "https://hr.wikipedia.org/wiki/Blagdani_i_spomendani_u_Hrvatskoj",
        ],
    ),
    (
        "CzechRepublic",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_the_Czech_Republic",
            "https://cs.wikipedia.org/wiki/%C4%8Cesk%C3%BD_st%C3%A1tn%C3%AD_sv%C3%A1tek",
            "https://www.e-sbirka.cz/sb/2000/245/0000-00-00?zalozka=text#par_2",
        ],
    ),
    (
        "Czechia",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_the_Czech_Republic",
            "https://cs.wikipedia.org/wiki/%C4%8Cesk%C3%BD_st%C3%A1tn%C3%AD_sv%C3%A1tek",
            "https://www.e-sbirka.cz/sb/2000/245/0000-00-00?zalozka=text#par_2",
        ],
    ),
    (
        "Denmark",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Denmark"],
    ),
    (
        "Ecuador",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Ecuador",
            "https://www.ccq.ec/wp-content/uploads/2017/06/Consulta-Laboral-Diciembre-2016.pdf",
            "https://boletincontable.com/2016/12/21/ley-organica-reformatoria-a-la-ley-organica-del-servicio-publico-y-al-codigo-del-trabajo/",
            "https://www.turismo.gob.ec/wp-content/uploads/2025/08/Calendario-feriados-nacionales-2025-2030.pdf",
        ],
    ),
    (
        "Estonia",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Estonia",
            "https://et.wikipedia.org/wiki/Eesti_riigip%C3%BChad",
        ],
    ),
    (
        "Finland",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Finland",
            "https://fi.wikipedia.org/wiki/Suomen_juhlap%C3%A4iv%C3%A4t",
        ],
    ),
    (
        "France",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_France",
            "https://fr.wikipedia.org/wiki/F%C3%AAtes_et_jours_f%C3%A9ri%C3%A9s_en_France",
        ],
    ),
    (
        "France/BasRhin",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_France",
            "https://fr.wikipedia.org/wiki/F%C3%AAtes_et_jours_f%C3%A9ri%C3%A9s_en_France",
        ],
    ),
    (
        "France/HautRhin",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_France",
            "https://fr.wikipedia.org/wiki/F%C3%AAtes_et_jours_f%C3%A9ri%C3%A9s_en_France",
        ],
    ),
    (
        "France/Moselle",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_France",
            "https://fr.wikipedia.org/wiki/F%C3%AAtes_et_jours_f%C3%A9ri%C3%A9s_en_France",
        ],
    ),
    (
        "Georgia",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Georgia_(country)",
            "https://ka.wikipedia.org/wiki/%E1%83%A3%E1%83%A5%E1%83%9B%E1%83%94_%E1%83%93%E1%83%A6%E1%83%94%E1%83%94%E1%83%91%E1%83%98_%E1%83%A1%E1%83%90%E1%83%A5%E1%83%90%E1%83%A0%E1%83%97%E1%83%95%E1%83%94%E1%83%9A%E1%83%9D%E1%83%A8%E1%83%98",
            "https://xmf.wikipedia.org/wiki/%E1%83%9D%E1%83%A4%E1%83%98%E1%83%AA%E1%83%98%E1%83%90%E1%83%9A%E1%83%A3%E1%83%A0%E1%83%98_%E1%83%A3%E1%83%A5%E1%83%95%E1%83%98_%E1%83%93%E1%83%A6%E1%83%90%E1%83%9A%E1%83%94%E1%83%A4%E1%83%98_%E1%83%A1%E1%83%90%E1%83%A5%E1%83%9D%E1%83%A0%E1%83%97%E1%83%A3%E1%83%9D%E1%83%A1",
        ],
    ),
    (
        "Germany",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Germany",
            "https://de.wikipedia.org/wiki/Gesetzliche_Feiertage_in_Deutschland",
        ],
    ),
    (
        "Germany/BadenWurttemberg",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Germany",
            "https://de.wikipedia.org/wiki/Gesetzliche_Feiertage_in_Deutschland",
        ],
    ),
    (
        "Germany/Bavaria",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Germany",
            "https://de.wikipedia.org/wiki/Gesetzliche_Feiertage_in_Deutschland",
        ],
    ),
    (
        "Germany/Berlin",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Germany",
            "https://de.wikipedia.org/wiki/Gesetzliche_Feiertage_in_Deutschland",
        ],
    ),
    (
        "Germany/Brandenburg",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Germany",
            "https://de.wikipedia.org/wiki/Gesetzliche_Feiertage_in_Deutschland",
        ],
    ),
    (
        "Germany/Bremen",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Germany",
            "https://de.wikipedia.org/wiki/Gesetzliche_Feiertage_in_Deutschland",
        ],
    ),
    (
        "Germany/Hamburg",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Germany",
            "https://de.wikipedia.org/wiki/Gesetzliche_Feiertage_in_Deutschland",
        ],
    ),
    (
        "Germany/Hesse",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Germany",
            "https://de.wikipedia.org/wiki/Gesetzliche_Feiertage_in_Deutschland",
        ],
    ),
    (
        "Germany/LowerSaxony",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Germany",
            "https://de.wikipedia.org/wiki/Gesetzliche_Feiertage_in_Deutschland",
        ],
    ),
    (
        "Germany/MecklenburgWesternPomerania",
        &[
            "https://www.ndr.de/nachrichten/mecklenburg-vorpommern/Frauentag-in-MV-Landtag-beschliesst-neuen-Feiertag,frauentag370.html",
            "https://en.wikipedia.org/wiki/Public_holidays_in_Germany",
            "https://de.wikipedia.org/wiki/Gesetzliche_Feiertage_in_Deutschland",
        ],
    ),
    (
        "Germany/NorthRhineWestphalia",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Germany",
            "https://de.wikipedia.org/wiki/Gesetzliche_Feiertage_in_Deutschland",
        ],
    ),
    (
        "Germany/RhinelandPalatinate",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Germany",
            "https://de.wikipedia.org/wiki/Gesetzliche_Feiertage_in_Deutschland",
        ],
    ),
    (
        "Germany/Saarland",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Germany",
            "https://de.wikipedia.org/wiki/Gesetzliche_Feiertage_in_Deutschland",
        ],
    ),
    (
        "Germany/Saxony",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Germany",
            "https://de.wikipedia.org/wiki/Gesetzliche_Feiertage_in_Deutschland",
        ],
    ),
    (
        "Germany/SaxonyAnhalt",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Germany",
            "https://de.wikipedia.org/wiki/Gesetzliche_Feiertage_in_Deutschland",
        ],
    ),
    (
        "Germany/SchleswigHolstein",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Germany",
            "https://de.wikipedia.org/wiki/Gesetzliche_Feiertage_in_Deutschland",
        ],
    ),
    (
        "Germany/Thuringia",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Germany",
            "https://de.wikipedia.org/wiki/Gesetzliche_Feiertage_in_Deutschland",
        ],
    ),
    (
        "Greece",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Greece",
            "https://el.wikipedia.org/wiki/%CE%95%CF%80%CE%AF%CF%83%CE%B7%CE%BC%CE%B5%CF%82_%CE%B1%CF%81%CE%B3%CE%AF%CE%B5%CF%82_%CF%83%CF%84%CE%B7%CE%BD_%CE%95%CE%BB%CE%BB%CE%AC%CE%B4%CE%B1",
        ],
    ),
    (
        "Hungary",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Hungary",
            "https://hu.wikipedia.org/wiki/Magyarorsz%C3%A1gi_%C3%BCnnepek_%C3%A9s_eml%C3%A9knapok_list%C3%A1ja",
            "https://njt.jog.gov.hu/jogszabaly/2026-72-00-00",
        ],
    ),
    (
        "Iran",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Iran",
            "https://fa.wikipedia.org/wiki/%D8%AA%D8%B9%D8%B7%DB%8C%D9%84%D8%A7%D8%AA_%D8%B1%D8%B3%D9%85%DB%8C_%D8%AF%D8%B1_%D8%A7%DB%8C%D8%B1%D8%A7%D9%86",
        ],
    ),
    (
        "Ireland",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Ireland",
            "https://www.irishstatutebook.ie/eli/1997/act/20/schedule/2/enacted/en/html",
            "https://www.irishstatutebook.ie/eli/2022/si/50/made/en/html",
        ],
    ),
    (
        "Italy",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Italy",
            "https://it.wikipedia.org/wiki/Festivit%C3%A0_in_Italia",
            "https://www.normattiva.it/uri-res/N2Ls?urn:nir:stato:legge:2025-10-08;151",
        ],
    ),
    (
        "Japan",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Japan",
            "https://ja.wikipedia.org/wiki/%E5%9B%BD%E6%B0%91%E3%81%AE%E7%A5%9D%E6%97%A5",
        ],
    ),
    (
        "Kenya",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Kenya",
            "https://new.kenyalaw.org/akn/ke/act/1912/21/",
        ],
    ),
    (
        "Latvia",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Latvia",
            "https://lt.wikipedia.org/wiki/S%C4%85ra%C5%A1as:Latvijos_%C5%A1vent%C4%97s",
            "https://www.mfa.gov.lv/en/11-national-hollidays-and-remembrance-days",
            "https://likumi.lv/ta/id/72608-par-svetku-atceres-un-atzimejamam-dienam",
        ],
    ),
    (
        "Lithuania",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Lithuania",
            "https://lt.wikipedia.org/wiki/S%C4%85ra%C5%A1as:Lietuvos_%C5%A1vent%C4%97s",
            "https://e-seimas.lrs.lt/portal/legalAct/lt/TAD/10c6bfd07bd511e6a0f68fd135e6f40c/asr",
        ],
    ),
    (
        "Luxembourg",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Luxembourg",
            "https://lb.wikipedia.org/wiki/Gesetzlech_Feierdeeg_zu_L%C3%ABtzebuerg",
        ],
    ),
    (
        "Mexico",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Mexico"],
    ),
    (
        "Netherlands",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_the_Netherlands",
            "https://nl.wikipedia.org/wiki/Feestdagen_in_Nederland",
        ],
    ),
    (
        "NewZealand",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_New_Zealand"],
    ),
    (
        "Norway",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Norway",
            "https://no.wikipedia.org/wiki/Helligdager_i_Norge",
        ],
    ),
    (
        "Poland",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Poland",
            "https://pl.wikipedia.org/wiki/Dni_wolne_od_pracy_w_Polsce",
        ],
    ),
    (
        "Portugal",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Portugal",
            "https://pt.wikipedia.org/wiki/Feriados_em_Portugal",
            "https://diariodarepublica.pt/dr/legislacao-consolidada/lei/2009-34546475-73982045",
        ],
    ),
    (
        "Romania",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Romania",
            "https://ro.wikipedia.org/wiki/S%C4%83rb%C4%83tori_publice_%C3%AEn_Rom%C3%A2nia",
        ],
    ),
    (
        "Russia",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Russia",
            "https://ru.wikipedia.org/wiki/%D0%9F%D1%80%D0%B0%D0%B7%D0%B4%D0%BD%D0%B8%D0%BA%D0%B8_%D0%A0%D0%BE%D1%81%D1%81%D0%B8%D0%B8",
        ],
    ),
    (
        "SanMarino",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_San_Marino",
            "https://it.wikipedia.org/wiki/Festivit%C3%A0_di_San_Marino",
        ],
    ),
    (
        "Slovakia",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Slovakia",
            "https://cs.wikipedia.org/wiki/St%C3%A1tn%C3%AD_sv%C3%A1tky_Slovenska",
        ],
    ),
    (
        "Slovenia",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Slovenia",
            "https://www.gov.si/en/topics/public-holidays/",
        ],
    ),
    (
        "SouthAfrica",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_South_Africa",
            "https://af.wikipedia.org/wiki/Lys_van_openbare_vakansiedae_in_Suid-Afrika",
            "https://zu.wikipedia.org/wiki/Amaholide_omphakathi_eNingizimu_Afrika",
        ],
    ),
    (
        "SouthKorea",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_South_Korea",
            "https://ko.wikipedia.org/wiki/%EB%8C%80%ED%95%9C%EB%AF%BC%EA%B5%AD%EC%9D%98_%EA%B3%B5%ED%9C%B4%EC%9D%BC",
            "https://english.visitkorea.or.kr/svc/contents/contentsView.do?vcontsId=140038",
        ],
    ),
    (
        "Spain",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Spain"],
    ),
    (
        "Spain/Andalusia",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Spain"],
    ),
    (
        "Spain/Aragon",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Spain"],
    ),
    (
        "Spain/Asturias",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Spain"],
    ),
    (
        "Spain/BalearicIslands",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Spain"],
    ),
    (
        "Spain/BasqueCountry",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Spain"],
    ),
    (
        "Spain/CanaryIslands",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Spain"],
    ),
    (
        "Spain/Cantabria",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Spain"],
    ),
    (
        "Spain/CastileAndLeon",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Spain"],
    ),
    (
        "Spain/CastillaLaMancha",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Spain"],
    ),
    (
        "Spain/Catalonia",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Spain"],
    ),
    (
        "Spain/Ceuta",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Spain"],
    ),
    (
        "Spain/CommunityOfMadrid",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Spain"],
    ),
    (
        "Spain/Extremadura",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Spain"],
    ),
    (
        "Spain/Galicia",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Spain"],
    ),
    (
        "Spain/LaRioja",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Spain"],
    ),
    (
        "Spain/Melilla",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Spain"],
    ),
    (
        "Spain/Navarre",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Spain"],
    ),
    (
        "Spain/RegionOfMurcia",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Spain"],
    ),
    (
        "Spain/ValencianCommunity",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_Spain"],
    ),
    (
        "Sweden",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Sweden",
            "https://sv.wikipedia.org/wiki/Helgdagar_i_Sverige",
        ],
    ),
    (
        "Switzerland",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Switzerland",
            "https://fr.wikipedia.org/wiki/Jours_f%C3%A9ri%C3%A9s_en_Suisse",
            "https://it.wikipedia.org/wiki/Festivit%C3%A0_in_Svizzera",
        ],
    ),
    (
        "Switzerland/Aargau",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Switzerland",
            "https://fr.wikipedia.org/wiki/Jours_f%C3%A9ri%C3%A9s_en_Suisse",
            "https://it.wikipedia.org/wiki/Festivit%C3%A0_in_Svizzera",
        ],
    ),
    (
        "Switzerland/AppenzellAusserrhoden",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Switzerland",
            "https://fr.wikipedia.org/wiki/Jours_f%C3%A9ri%C3%A9s_en_Suisse",
            "https://it.wikipedia.org/wiki/Festivit%C3%A0_in_Svizzera",
        ],
    ),
    (
        "Switzerland/AppenzellInnerrhoden",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Switzerland",
            "https://fr.wikipedia.org/wiki/Jours_f%C3%A9ri%C3%A9s_en_Suisse",
            "https://it.wikipedia.org/wiki/Festivit%C3%A0_in_Svizzera",
        ],
    ),
    (
        "Switzerland/BaselLandschaft",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Switzerland",
            "https://fr.wikipedia.org/wiki/Jours_f%C3%A9ri%C3%A9s_en_Suisse",
            "https://it.wikipedia.org/wiki/Festivit%C3%A0_in_Svizzera",
        ],
    ),
    (
        "Switzerland/BaselStadt",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Switzerland",
            "https://fr.wikipedia.org/wiki/Jours_f%C3%A9ri%C3%A9s_en_Suisse",
            "https://it.wikipedia.org/wiki/Festivit%C3%A0_in_Svizzera",
        ],
    ),
    (
        "Switzerland/Bern",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Switzerland",
            "https://fr.wikipedia.org/wiki/Jours_f%C3%A9ri%C3%A9s_en_Suisse",
            "https://it.wikipedia.org/wiki/Festivit%C3%A0_in_Svizzera",
        ],
    ),
    (
        "Switzerland/Fribourg",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Switzerland",
            "https://fr.wikipedia.org/wiki/Jours_f%C3%A9ri%C3%A9s_en_Suisse",
            "https://it.wikipedia.org/wiki/Festivit%C3%A0_in_Svizzera",
        ],
    ),
    (
        "Switzerland/Geneva",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Switzerland",
            "https://fr.wikipedia.org/wiki/Jours_f%C3%A9ri%C3%A9s_en_Suisse",
            "https://it.wikipedia.org/wiki/Festivit%C3%A0_in_Svizzera",
        ],
    ),
    (
        "Switzerland/Glarus",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Switzerland",
            "https://fr.wikipedia.org/wiki/Jours_f%C3%A9ri%C3%A9s_en_Suisse",
            "https://it.wikipedia.org/wiki/Festivit%C3%A0_in_Svizzera",
        ],
    ),
    (
        "Switzerland/Grisons",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Switzerland",
            "https://fr.wikipedia.org/wiki/Jours_f%C3%A9ri%C3%A9s_en_Suisse",
            "https://it.wikipedia.org/wiki/Festivit%C3%A0_in_Svizzera",
        ],
    ),
    (
        "Switzerland/Jura",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Switzerland",
            "https://fr.wikipedia.org/wiki/Jours_f%C3%A9ri%C3%A9s_en_Suisse",
            "https://it.wikipedia.org/wiki/Festivit%C3%A0_in_Svizzera",
        ],
    ),
    (
        "Switzerland/Lucerne",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Switzerland",
            "https://fr.wikipedia.org/wiki/Jours_f%C3%A9ri%C3%A9s_en_Suisse",
            "https://it.wikipedia.org/wiki/Festivit%C3%A0_in_Svizzera",
        ],
    ),
    (
        "Switzerland/Neuchatel",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Switzerland",
            "https://fr.wikipedia.org/wiki/Jours_f%C3%A9ri%C3%A9s_en_Suisse",
            "https://it.wikipedia.org/wiki/Festivit%C3%A0_in_Svizzera",
        ],
    ),
    (
        "Switzerland/Nidwalden",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Switzerland",
            "https://fr.wikipedia.org/wiki/Jours_f%C3%A9ri%C3%A9s_en_Suisse",
            "https://it.wikipedia.org/wiki/Festivit%C3%A0_in_Svizzera",
        ],
    ),
    (
        "Switzerland/Obwalden",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Switzerland",
            "https://fr.wikipedia.org/wiki/Jours_f%C3%A9ri%C3%A9s_en_Suisse",
            "https://it.wikipedia.org/wiki/Festivit%C3%A0_in_Svizzera",
        ],
    ),
    (
        "Switzerland/Schaffhausen",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Switzerland",
            "https://fr.wikipedia.org/wiki/Jours_f%C3%A9ri%C3%A9s_en_Suisse",
            "https://it.wikipedia.org/wiki/Festivit%C3%A0_in_Svizzera",
        ],
    ),
    (
        "Switzerland/Schwyz",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Switzerland",
            "https://fr.wikipedia.org/wiki/Jours_f%C3%A9ri%C3%A9s_en_Suisse",
            "https://it.wikipedia.org/wiki/Festivit%C3%A0_in_Svizzera",
        ],
    ),
    (
        "Switzerland/Solothurn",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Switzerland",
            "https://fr.wikipedia.org/wiki/Jours_f%C3%A9ri%C3%A9s_en_Suisse",
            "https://it.wikipedia.org/wiki/Festivit%C3%A0_in_Svizzera",
        ],
    ),
    (
        "Switzerland/StGallen",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Switzerland",
            "https://fr.wikipedia.org/wiki/Jours_f%C3%A9ri%C3%A9s_en_Suisse",
            "https://it.wikipedia.org/wiki/Festivit%C3%A0_in_Svizzera",
        ],
    ),
    (
        "Switzerland/Thurgau",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Switzerland",
            "https://fr.wikipedia.org/wiki/Jours_f%C3%A9ri%C3%A9s_en_Suisse",
            "https://it.wikipedia.org/wiki/Festivit%C3%A0_in_Svizzera",
        ],
    ),
    (
        "Switzerland/Ticino",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Switzerland",
            "https://fr.wikipedia.org/wiki/Jours_f%C3%A9ri%C3%A9s_en_Suisse",
            "https://it.wikipedia.org/wiki/Festivit%C3%A0_in_Svizzera",
        ],
    ),
    (
        "Switzerland/Uri",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Switzerland",
            "https://fr.wikipedia.org/wiki/Jours_f%C3%A9ri%C3%A9s_en_Suisse",
            "https://it.wikipedia.org/wiki/Festivit%C3%A0_in_Svizzera",
        ],
    ),
    (
        "Switzerland/Valais",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Switzerland",
            "https://fr.wikipedia.org/wiki/Jours_f%C3%A9ri%C3%A9s_en_Suisse",
            "https://it.wikipedia.org/wiki/Festivit%C3%A0_in_Svizzera",
        ],
    ),
    (
        "Switzerland/Vaud",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Switzerland",
            "https://fr.wikipedia.org/wiki/Jours_f%C3%A9ri%C3%A9s_en_Suisse",
            "https://it.wikipedia.org/wiki/Festivit%C3%A0_in_Svizzera",
        ],
    ),
    (
        "Switzerland/Zug",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Switzerland",
            "https://fr.wikipedia.org/wiki/Jours_f%C3%A9ri%C3%A9s_en_Suisse",
            "https://it.wikipedia.org/wiki/Festivit%C3%A0_in_Svizzera",
        ],
    ),
    (
        "Switzerland/Zurich",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Switzerland",
            "https://fr.wikipedia.org/wiki/Jours_f%C3%A9ri%C3%A9s_en_Suisse",
            "https://it.wikipedia.org/wiki/Festivit%C3%A0_in_Svizzera",
        ],
    ),
    (
        "Turkey",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Turkey",
            "https://tr.wikipedia.org/wiki/T%C3%BCrkiye%27deki_resm%C3%AE_tatiller",
        ],
    ),
    (
        "USA",
        &["https://en.wikipedia.org/wiki/Public_holidays_in_the_United_States"],
    ),
    (
        "USA/NYSE",
        &[
            "https://www.nyse.com/trader-update/history#11507",
            "https://s3.amazonaws.com/armstrongeconomics-wp/2013/07/NYSE-Closings.pdf",
            "https://ir.theice.com/press/news-details/2018/New-York-Stock-Exchange-to-Honor-President-George-H-W-Bush/default.aspx",
            "https://ir.theice.com/press/news-details/2024/The-New-York-Stock-Exchange-Will-Close-Markets-on-January-9-to-Honor-the-Passing-of-Former-President-Jimmy-Carter-on-National-Day-of-Mourning/default.aspx",
            "https://www.thecorporatecounsel.net/blog/2021/10/nyse-makes-juneteenth-a-new-market-holiday.html",
        ],
    ),
    (
        "Ukraine",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Ukraine",
            "https://uk.wikipedia.org/wiki/%D0%9D%D0%B5%D1%80%D0%BE%D0%B1%D0%BE%D1%87%D1%96_%D0%B4%D0%BD%D1%96_%D0%B2_%D0%A3%D0%BA%D1%80%D0%B0%D1%97%D0%BD%D1%96",
            "https://zakon.rada.gov.ua/laws/show/322-08",
        ],
    ),
    (
        "UnitedKingdom",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_the_United_Kingdom",
            "https://bank-holidays.uk/history-of-bank-holidays/",
        ],
    ),
    (
        "UnitedKingdom/England",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_the_United_Kingdom",
            "https://bank-holidays.uk/history-of-bank-holidays/",
        ],
    ),
    (
        "UnitedKingdom/NorthernIreland",
        &["https://nextbankholidays.co.uk/guides/battle-of-the-boyne/"],
    ),
    (
        "UnitedKingdom/Scotland",
        &[
            "https://en.wikipedia.org/wiki/Public_and_bank_holidays_in_Scotland",
            "https://bank-holidays.uk/history-of-bank-holidays/",
        ],
    ),
    (
        "UnitedKingdom/Wales",
        &["https://en.wikipedia.org/wiki/Holidays_in_Wales"],
    ),
    (
        "Uzbekistan",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Uzbekistan",
            "https://lex.uz/docs/6257288",
            "https://lex.uz/docs/-142859",
            "https://lex.uz/docs/102240",
        ],
    ),
    (
        "Venezuela",
        &[
            "https://en.wikipedia.org/wiki/Public_holidays_in_Venezuela",
            "https://www.timeanddate.com/holidays/venezuela/",
            "https://www.officeholidays.com/countries/venezuela",
        ],
    ),
];
