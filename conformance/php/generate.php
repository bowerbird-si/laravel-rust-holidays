<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Composer\InstalledVersions;
use Yasumi\Exception\HolidayNotFoundException;
use Yasumi\Exception\InvalidYearException;
use Yasumi\Exception\MissingTranslationException;
use Yasumi\Exception\ProviderNotFoundException;
use Yasumi\Exception\UnknownLocaleException;
use Yasumi\Filters\BankHolidaysFilter;
use Yasumi\Filters\BetweenFilter;
use Yasumi\Filters\ObservedHolidaysFilter;
use Yasumi\Filters\OfficialHolidaysFilter;
use Yasumi\Filters\OnFilter;
use Yasumi\Filters\OtherHolidaysFilter;
use Yasumi\Filters\SeasonalHolidaysFilter;
use Yasumi\Holiday;
use Yasumi\Provider\AbstractProvider;
use Yasumi\Provider\ChristianHolidays;
use Yasumi\Provider\CommonHolidays;
use Yasumi\SubstituteHoliday;
use Yasumi\Translations;
use Yasumi\Yasumi;

date_default_timezone_set('UTC');

$root = dirname(__DIR__, 2);
$casesPath = $root . '/conformance/cases/suite.json';
$fixturesDir = $root . '/conformance/fixtures';

if (!is_dir($fixturesDir)) {
    mkdir($fixturesDir, 0777, true);
}

/** @var array<string, mixed> $suite */
$suite = json_decode((string) file_get_contents($casesPath), true, 512, JSON_THROW_ON_ERROR);

function writeJson(string $path, mixed $data, bool $pretty = true): void
{
    $flags = JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES;
    if ($pretty) {
        $flags |= JSON_PRETTY_PRINT;
    }
    $encoded = json_encode($data, $flags | JSON_THROW_ON_ERROR);
    file_put_contents($path, $encoded . "\n");
}

/**
 * Helper provider exposing protected ChristianHolidays and CommonHolidays helpers
 * for direct oracle sampling.
 */
final class HelperProbe extends AbstractProvider
{
    use ChristianHolidays;
    use CommonHolidays;

    public const ID = 'ZZ';

    public function initialize(): void
    {
    }

    public function getSources(): array
    {
        return [];
    }

    public function probeEaster(int $year): string
    {
        return $this->calculateEaster($year, 'UTC')->format('Y-m-d');
    }

    public function probeOrthodoxEaster(int $year): string
    {
        return $this->calculateOrthodoxEaster($year, 'UTC')->format('Y-m-d');
    }

    /** @return array<string, array{date: string, type: string}> */
    public function probeChristianHelpers(int $year): array
    {
        $methods = [
            'corpusChristi',
            'allSaintsDay',
            'assumptionOfMary',
            'goodFriday',
            'epiphany',
            'stJosephsDay',
            'stGeorgesDay',
            'reformationDay',
            'easter',
            'pentecost',
            'easterMonday',
            'ascensionDay',
            'pentecostMonday',
            'christmasEve',
            'christmasDay',
            'secondChristmasDay',
            'ashWednesday',
            'immaculateConception',
            'stStephensDay',
            'maundyThursday',
            'stJohnsDay',
            'annunciation',
        ];
        $out = [];
        foreach ($methods as $m) {
            /** @var Holiday $h */
            $h = $this->{$m}($year, 'UTC', 'en_US');
            $out[$h->getKey()] = [
                'date' => (string) $h,
                'type' => $h->getType(),
            ];
        }
        return $out;
    }

    /** @return array<string, array{date: string, type: string}> */
    public function probeCommonHelpers(int $year): array
    {
        $methods = [
            'newYearsDay',
            'internationalWorkersDay',
            'stMartinsDay',
            'internationalWomensDay',
            'newYearsEve',
            'valentinesDay',
            'worldAnimalDay',
            'fathersDay',
            'mothersDay',
            'victoryInEuropeDay',
            'armisticeDay',
        ];
        $out = [];
        foreach ($methods as $m) {
            /** @var Holiday $h */
            $h = $this->{$m}($year, 'UTC', 'en_US');
            $out[$h->getKey()] = [
                'date' => (string) $h,
                'type' => $h->getType(),
            ];
        }
        return $out;
    }

    /** @return array{summer: ?string, winter: ?string} */
    public function probeDst(int $year, string $timezone): array
    {
        $summer = $this->summerTime($year, $timezone, 'en_US');
        $winter = $this->winterTime($year, $timezone, 'en_US');
        return [
            'summer' => $summer instanceof Holiday ? (string) $summer : null,
            'winter' => $winter instanceof Holiday ? (string) $winter : null,
        ];
    }
}

/**
 * Compact holiday tuple: [key, date, type, substituted_key_or_null]
 *
 * @return list<array{0: string, 1: string, 2: string, 3: ?string}>
 */
function serializeHolidays(iterable $holidays): array
{
    $rows = [];
    foreach ($holidays as $h) {
        /** @var Holiday $h */
        $sub = $h instanceof SubstituteHoliday ? $h->getSubstitutedHoliday()->getKey() : null;
        $rows[] = [$h->getKey(), (string) $h, $h->getType(), $sub];
    }
    return $rows;
}

// ---------------------------------------------------------------------------
// 1. factory.json
// ---------------------------------------------------------------------------
$providersMap = Yasumi::getProviders();
ksort($providersMap);
$availableLocales = Yasumi::getAvailableLocales();
sort($availableLocales);

$factoryCases = [
    [
        'id' => 'factory-providers-map',
        'kind' => 'providers_map',
        'count' => count($providersMap),
        'providers' => $providersMap,
    ],
    [
        'id' => 'factory-available-locales',
        'kind' => 'available_locales',
        'count' => count($availableLocales),
        'locales' => $availableLocales,
    ],
    [
        'id' => 'factory-year-bounds',
        'kind' => 'constants',
        'default_locale' => Yasumi::DEFAULT_LOCALE,
        'year_lower_bound' => Yasumi::YEAR_LOWER_BOUND,
        'year_upper_bound' => Yasumi::YEAR_UPPER_BOUND,
    ],
];

$createChecks = [
    ['id' => 'factory-create-belgium-2026', 'method' => 'create', 'arg' => 'Belgium', 'year' => 2026, 'locale' => 'en_US'],
    ['id' => 'factory-create-slash-subregion', 'method' => 'create', 'arg' => 'Germany/Bavaria', 'year' => 2026, 'locale' => 'de_DE'],
    ['id' => 'factory-create-backslash-subregion', 'method' => 'create', 'arg' => 'Germany\\Bavaria', 'year' => 2026, 'locale' => 'de_DE'],
    ['id' => 'factory-create-czechia-alias', 'method' => 'create', 'arg' => 'Czechia', 'year' => 2026, 'locale' => 'cs_CZ'],
    ['id' => 'factory-create-iso-be', 'method' => 'createByISO3166_2', 'arg' => 'BE', 'year' => 2026, 'locale' => 'nl_BE'],
    ['id' => 'factory-create-iso-au-tas-nw-ch', 'method' => 'createByISO3166_2', 'arg' => 'AU-TAS-NW-CH', 'year' => 2026, 'locale' => 'en_AU'],
    ['id' => 'factory-create-iso-us-nyse', 'method' => 'createByISO3166_2', 'arg' => 'US-NYSE', 'year' => 2026, 'locale' => 'en_US'],
    ['id' => 'factory-create-lower-bound-1000', 'method' => 'create', 'arg' => 'Belgium', 'year' => 1000, 'locale' => 'en_US'],
    ['id' => 'factory-create-upper-bound-9999', 'method' => 'create', 'arg' => 'Belgium', 'year' => 9999, 'locale' => 'en_US'],
];
foreach ($createChecks as $chk) {
    $cal = $chk['method'] === 'create'
        ? Yasumi::create($chk['arg'], $chk['year'], $chk['locale'])
        : Yasumi::createByISO3166_2($chk['arg'], $chk['year'], $chk['locale']);
    $factoryCases[] = [
        'id' => $chk['id'],
        'kind' => 'create_ok',
        'method' => $chk['method'],
        'arg' => $chk['arg'],
        'year' => $chk['year'],
        'locale' => $chk['locale'],
        'resolved_year' => $cal->getYear(),
        'count' => count($cal),
        'holidays' => serializeHolidays($cal->getHolidays()),
    ];
}

$errorChecks = [
    ['id' => 'factory-err-unknown-provider', 'fn' => static fn () => Yasumi::create('Atlantis', 2026)],
    ['id' => 'factory-err-abstract-provider', 'fn' => static fn () => Yasumi::create('AbstractProvider', 2026)],
    ['id' => 'factory-err-unknown-iso', 'fn' => static fn () => Yasumi::createByISO3166_2('ZZ', 2026)],
    ['id' => 'factory-err-year-too-low', 'fn' => static fn () => Yasumi::create('Belgium', 999)],
    ['id' => 'factory-err-year-too-high', 'fn' => static fn () => Yasumi::create('Belgium', 10000)],
    ['id' => 'factory-err-unknown-locale', 'fn' => static fn () => Yasumi::create('Belgium', 2026, 'xx_YY')],
    ['id' => 'factory-err-holiday-blank-key', 'fn' => static fn () => new Holiday('', [], new DateTimeImmutable('2026-01-01'))],
    ['id' => 'factory-err-substitute-same-date', 'fn' => static function () {
        $h = new Holiday('newYearsDay', [], new DateTimeImmutable('2026-01-01'));
        return new SubstituteHoliday($h, [], new DateTimeImmutable('2026-01-01'));
    }],
    ['id' => 'factory-err-when-is-missing', 'fn' => static fn () => Yasumi::create('Belgium', 2026)->whenIs('doesNotExist')],
    ['id' => 'factory-err-when-is-blank', 'fn' => static fn () => Yasumi::create('Belgium', 2026)->whenIs('')],
    ['id' => 'factory-err-between-inverted', 'fn' => static fn () => Yasumi::create('Belgium', 2026)->between(
        new DateTimeImmutable('2026-12-31'),
        new DateTimeImmutable('2026-01-01')
    )],
    ['id' => 'factory-err-missing-translation', 'fn' => static function () {
        $h = Yasumi::create('Belgium', 2026)->getHoliday('nationalDay');
        return $h?->getName(['ja_JP']);
    }],
];

foreach ($errorChecks as $chk) {
    $exceptionClass = null;
    $message = null;
    try {
        ($chk['fn'])();
    } catch (Throwable $e) {
        $exceptionClass = get_class($e);
        $message = $e->getMessage();
    }
    if ($exceptionClass === null) {
        fwrite(STDERR, "Expected exception for {$chk['id']}\n");
        exit(1);
    }
    $factoryCases[] = [
        'id' => $chk['id'],
        'kind' => 'error',
        'exception' => $exceptionClass,
        'message' => $message,
    ];
}

writeJson($fixturesDir . '/factory.json', ['cases' => $factoryCases]);

// ---------------------------------------------------------------------------
// 2. calendar.json (Easter, Orthodox Easter, Christian/Common helpers, Equinox/Lunar)
// ---------------------------------------------------------------------------
$probe = new HelperProbe(2026, 'en_US');
$easterYears = array_unique(array_merge(range(1900, 2100), $suite['easter_extra_years']));
sort($easterYears);

$westernEaster = [];
$orthodoxEaster = [];
foreach ($easterYears as $y) {
    $westernEaster[(string) $y] = $probe->probeEaster($y);
    $orthodoxEaster[(string) $y] = $probe->probeOrthodoxEaster($y);
}

$calendarCases = [
    [
        'id' => 'calendar-western-easter-range',
        'kind' => 'western_easter',
        'dates' => $westernEaster,
    ],
    [
        'id' => 'calendar-orthodox-easter-range',
        'kind' => 'orthodox_easter',
        'dates' => $orthodoxEaster,
    ],
];

foreach ([2024, 2025, 2026] as $y) {
    $calendarCases[] = [
        'id' => "calendar-christian-helpers-{$y}",
        'kind' => 'christian_helpers',
        'year' => $y,
        'holidays' => $probe->probeChristianHelpers($y),
    ];
    $calendarCases[] = [
        'id' => "calendar-common-helpers-{$y}",
        'kind' => 'common_helpers',
        'year' => $y,
        'holidays' => $probe->probeCommonHelpers($y),
    ];
}

foreach ($suite['dst_cases'] as $dc) {
    $res = $probe->probeDst((int) $dc['year'], (string) $dc['timezone']);
    $calendarCases[] = [
        'id' => $dc['id'],
        'kind' => 'dst_transitions',
        'timezone' => $dc['timezone'],
        'year' => $dc['year'],
        'summer' => $res['summer'],
        'winter' => $res['winter'],
    ];
}

// Japan equinox 1900..2150
$jpEquinox = [];
for ($y = 1900; $y <= 2150; $y++) {
    $jp = Yasumi::create('Japan', $y);
    $vernal = $jp->getHoliday('vernalEquinoxDay');
    $autumnal = $jp->getHoliday('autumnalEquinoxDay');
    if ($vernal !== null || $autumnal !== null) {
        $jpEquinox[(string) $y] = [
            'vernal' => $vernal !== null ? (string) $vernal : null,
            'autumnal' => $autumnal !== null ? (string) $autumnal : null,
        ];
    }
}
$calendarCases[] = [
    'id' => 'calendar-japan-equinox-1900-2150',
    'kind' => 'japan_equinox',
    'dates' => $jpEquinox,
];

// South Korea lunar holidays 1949..2050
$krLunar = [];
for ($y = 1949; $y <= 2050; $y++) {
    $kr = Yasumi::create('SouthKorea', $y);
    $entry = [];
    foreach (['seollal', 'buddhasBirthday', 'chuseok'] as $k) {
        $h = $kr->getHoliday($k);
        if ($h !== null) {
            $entry[$k] = (string) $h;
        }
    }
    if ($entry !== []) {
        $krLunar[(string) $y] = $entry;
    }
}
$calendarCases[] = [
    'id' => 'calendar-south-korea-lunar-1949-2050',
    'kind' => 'south_korea_lunar',
    'dates' => $krLunar,
];

// New Zealand Matariki 2022..2052
$nzMatariki = [];
for ($y = 2020; $y <= 2055; $y++) {
    $nz = Yasumi::create('NewZealand', $y);
    $h = $nz->getHoliday('matariki');
    if ($h !== null) {
        $nzMatariki[(string) $y] = (string) $h;
    }
}
$calendarCases[] = [
    'id' => 'calendar-new-zealand-matariki-2020-2055',
    'kind' => 'new_zealand_matariki',
    'dates' => $nzMatariki,
];

writeJson($fixturesDir . '/calendar.json', ['cases' => $calendarCases]);

// ---------------------------------------------------------------------------
// 3. providers-grid.json (all 160 providers across 46 curated years)
// ---------------------------------------------------------------------------
/** @var array<string, string> $providerToIso */
$providerToIso = [];
foreach ($providersMap as $iso => $provName) {
    $providerToIso[$provName] = $iso;
}
$allProviders = array_values($providersMap);
$allProviders[] = 'Czechia';
sort($allProviders);
$providerToIso['Czechia'] = 'CZ';

$gridCases = [];
foreach ($allProviders as $provName) {
    $iso = $providerToIso[$provName];
    $slug = str_replace('/', '-', $provName);
    $yearsData = [];
    foreach ($suite['grid_years'] as $year) {
        $cal = Yasumi::create($provName, (int) $year, 'en_US');
        $yearsData[(string) $year] = [
            'count' => count($cal),
            'holidays' => serializeHolidays($cal->getHolidays()),
        ];
    }
    $gridCases[] = [
        'id' => "provider-grid-{$slug}",
        'provider' => $provName,
        'iso' => $iso,
        'sources' => Yasumi::create($provName, 2026, 'en_US')->getSources(),
        'years' => $yearsData,
    ];
}
writeJson($fixturesDir . '/providers-grid.json', ['cases' => $gridCases], false);

// ---------------------------------------------------------------------------
// 4. providers-full-range.json (22 flagship providers across 1900..2100)
// ---------------------------------------------------------------------------
$fullRangeCases = [];
$rangeStart = (int) $suite['full_range_start'];
$rangeEnd = (int) $suite['full_range_end'];
foreach ($suite['full_range_providers'] as $provName) {
    $slug = str_replace('/', '-', $provName);
    $yearsData = [];
    for ($year = $rangeStart; $year <= $rangeEnd; $year++) {
        $cal = Yasumi::create($provName, $year, 'en_US');
        $yearsData[(string) $year] = [
            'count' => count($cal),
            'holidays' => serializeHolidays($cal->getHolidays()),
        ];
    }
    $fullRangeCases[] = [
        'id' => "provider-full-{$slug}-{$rangeStart}-{$rangeEnd}",
        'provider' => $provName,
        'start_year' => $rangeStart,
        'end_year' => $rangeEnd,
        'years' => $yearsData,
    ];
}
writeJson($fixturesDir . '/providers-full-range.json', ['cases' => $fullRangeCases], false);

// ---------------------------------------------------------------------------
// 5. filters-and-methods.json
// ---------------------------------------------------------------------------
$filterAndMethodCases = [];

foreach ($suite['filter_cases'] as $fc) {
    $cal = Yasumi::create((string) $fc['provider'], (int) $fc['year'], 'en_US');
    $official = new OfficialHolidaysFilter($cal->getIterator());
    $observed = new ObservedHolidaysFilter($cal->getIterator());
    $seasonal = new SeasonalHolidaysFilter($cal->getIterator());
    $bank = new BankHolidaysFilter($cal->getIterator());
    $other = new OtherHolidaysFilter($cal->getIterator());

    $start = new DateTimeImmutable((string) $fc['between_start']);
    $end = new DateTimeImmutable((string) $fc['between_end']);
    $betweenInc = $cal->between($start, $end, true);
    $betweenExc = $cal->between($start, $end, false);
    $on = $cal->on(new DateTimeImmutable((string) $fc['on_date']));

    $filterAndMethodCases[] = [
        'id' => $fc['id'],
        'kind' => 'filters',
        'provider' => $fc['provider'],
        'year' => $fc['year'],
        'total_count' => count($cal),
        'holiday_names' => $cal->getHolidayNames(),
        'holiday_dates' => $cal->getHolidayDates(),
        'official' => ['count' => count($official), 'holidays' => serializeHolidays($official)],
        'observed' => ['count' => count($observed), 'holidays' => serializeHolidays($observed)],
        'seasonal' => ['count' => count($seasonal), 'holidays' => serializeHolidays($seasonal)],
        'bank' => ['count' => count($bank), 'holidays' => serializeHolidays($bank)],
        'other' => ['count' => count($other), 'holidays' => serializeHolidays($other)],
        'between_start' => $fc['between_start'],
        'between_end' => $fc['between_end'],
        'between_inclusive' => ['count' => count($betweenInc), 'holidays' => serializeHolidays($betweenInc)],
        'between_exclusive' => ['count' => count($betweenExc), 'holidays' => serializeHolidays($betweenExc)],
        'on_date' => $fc['on_date'],
        'on' => ['count' => count($on), 'holidays' => serializeHolidays($on)],
    ];
}

// Working day cases
foreach ($suite['working_day_cases'] as $wc) {
    $start = new DateTimeImmutable((string) $wc['start']);
    $res = $wc['direction'] === 'next'
        ? Yasumi::nextWorkingDay((string) $wc['provider'], $start, (int) $wc['days'])
        : Yasumi::prevWorkingDay((string) $wc['provider'], $start, (int) $wc['days']);
    $filterAndMethodCases[] = [
        'id' => $wc['id'],
        'kind' => 'working_day',
        'provider' => $wc['provider'],
        'direction' => $wc['direction'],
        'start' => $wc['start'],
        'days' => $wc['days'],
        'result' => $res->format('Y-m-d'),
    ];
}

// Weekend and day-query checks (including non-Sat/Sun weekend countries)
$weekendChecks = [
    ['id' => 'day-queries-belgium-2026', 'provider' => 'Belgium', 'year' => 2026, 'dates' => [
        '2026-01-01', '2026-01-02', '2026-01-03', '2026-01-04', '2026-07-21', '2026-07-22',
    ]],
    ['id' => 'day-queries-iran-2026', 'provider' => 'Iran', 'year' => 2026, 'dates' => [
        '2026-03-19', '2026-03-20', '2026-03-21', '2026-03-22', '2026-03-25', '2026-03-26', '2026-03-27', '2026-03-28',
    ]],
];
foreach ($weekendChecks as $wk) {
    $cal = Yasumi::create($wk['provider'], $wk['year'], 'en_US');
    $entries = [];
    foreach ($wk['dates'] as $d) {
        $dt = new DateTimeImmutable($d);
        $entries[$d] = [
            'is_holiday' => $cal->isHoliday($dt),
            'is_weekend' => $cal->isWeekendDay($dt),
            'is_working_day' => $cal->isWorkingDay($dt),
        ];
    }
    $filterAndMethodCases[] = [
        'id' => $wk['id'],
        'kind' => 'day_queries',
        'provider' => $wk['provider'],
        'year' => $wk['year'],
        'results' => $entries,
    ];
}

// WEEKEND_DATA table snapshot
$weekendData = AbstractProvider::WEEKEND_DATA;
ksort($weekendData);
$filterAndMethodCases[] = [
    'id' => 'day-queries-weekend-data-table',
    'kind' => 'weekend_data',
    'table' => $weekendData,
];

// Provider whenIs, whatWeekDayIs, next, previous, addHoliday, removeHoliday
$be2026 = Yasumi::create('Belgium', 2026, 'en_US');
$nextEaster = $be2026->next('easter');
$prevEaster = $be2026->previous('easter');
$filterAndMethodCases[] = [
    'id' => 'methods-belgium-2026',
    'kind' => 'provider_methods',
    'provider' => 'Belgium',
    'year' => 2026,
    'when_is' => [
        'newYearsDay' => $be2026->whenIs('newYearsDay'),
        'easter' => $be2026->whenIs('easter'),
        'nationalDay' => $be2026->whenIs('nationalDay'),
    ],
    'what_weekday_is' => [
        'newYearsDay' => $be2026->whatWeekDayIs('newYearsDay'),
        'easter' => $be2026->whatWeekDayIs('easter'),
        'nationalDay' => $be2026->whatWeekDayIs('nationalDay'),
    ],
    'next_easter' => $nextEaster !== null ? (string) $nextEaster : null,
    'previous_easter' => $prevEaster !== null ? (string) $prevEaster : null,
    'sources' => $be2026->getSources(),
];

// Mutation: addHoliday + removeHoliday re-sorting and count update
$beMut = Yasumi::create('Belgium', 2026, 'en_US');
$beMut->removeHoliday('nationalDay');
$beMut->addHoliday(new Holiday('customCompanyDay', ['en' => 'Company Day'], new DateTimeImmutable('2026-06-15'), 'en_US', Holiday::TYPE_OTHER));
$filterAndMethodCases[] = [
    'id' => 'methods-mutate-belgium-2026',
    'kind' => 'mutate',
    'provider' => 'Belgium',
    'year' => 2026,
    'removed' => 'nationalDay',
    'added' => ['key' => 'customCompanyDay', 'date' => '2026-06-15', 'type' => Holiday::TYPE_OTHER],
    'count' => count($beMut),
    'holiday_names' => $beMut->getHolidayNames(),
    'holiday_dates' => $beMut->getHolidayDates(),
];

// Synthetic seasonal filter positive case: add summerTime & winterTime (TYPE_SEASON) onto Belgium 2026
$beSeasonal = Yasumi::create('Belgium', 2026, 'en_US');
$summerHoliday = new Holiday('summerTime', [], new DateTimeImmutable('2026-03-29'), 'en_US', Holiday::TYPE_SEASON);
$winterHoliday = new Holiday('winterTime', [], new DateTimeImmutable('2026-10-25'), 'en_US', Holiday::TYPE_SEASON);
$beSeasonal->addHoliday($summerHoliday);
$beSeasonal->addHoliday($winterHoliday);
$seasonalPos = new SeasonalHolidaysFilter($beSeasonal->getIterator());
$officialExcl = new OfficialHolidaysFilter($beSeasonal->getIterator());
$filterAndMethodCases[] = [
    'id' => 'filter-seasonal-synthetic-2026',
    'kind' => 'seasonal_positive',
    'provider' => 'Belgium',
    'year' => 2026,
    'added_seasonal' => [
        ['key' => 'summerTime', 'date' => '2026-03-29'],
        ['key' => 'winterTime', 'date' => '2026-10-25'],
    ],
    'seasonal' => ['count' => count($seasonalPos), 'holidays' => serializeHolidays($seasonalPos)],
    'official_count' => count($officialExcl),
];

writeJson($fixturesDir . '/filters-and-methods.json', ['cases' => $filterAndMethodCases]);

// ---------------------------------------------------------------------------
// 6. translations.json
// ---------------------------------------------------------------------------
$globalTrans = new Translations($availableLocales);
$globalTrans->loadTranslations(__DIR__ . '/vendor/azuyalabs/yasumi/src/Yasumi/data/translations');
$allGlobal = $globalTrans->translations;
ksort($allGlobal);
foreach ($allGlobal as $k => $map) {
    ksort($map);
    $allGlobal[$k] = $map;
}

$translationCases = [
    [
        'id' => 'translations-global-bundle',
        'kind' => 'global_bundle',
        'key_count' => count($allGlobal),
        'translations' => $allGlobal,
    ],
];

foreach ($suite['translation_provider_cases'] as $tc) {
    $byLocale = [];
    foreach ($tc['locales'] as $loc) {
        $cal = Yasumi::create((string) $tc['provider'], (int) $tc['year'], (string) $loc);
        $names = [];
        foreach ($cal->getHolidays() as $h) {
            $names[$h->getKey()] = $h->getName();
        }
        $byLocale[(string) $loc] = $names;
    }
    $translationCases[] = [
        'id' => $tc['id'],
        'kind' => 'provider_translations',
        'provider' => $tc['provider'],
        'year' => $tc['year'],
        'locales' => $byLocale,
    ];
}

// Explicit locale fallback and SubstituteHoliday name resolution edge cases
$beHoliday = Yasumi::create('Belgium', 2026, 'nl_BE')->getHoliday('nationalDay');
$usSub = Yasumi::create('USA', 2026, 'en_US')->getHoliday('substituteHoliday:independenceDay');
$customSub = new SubstituteHoliday(
    new Holiday('customBase', ['en' => 'Base Day', 'fr' => 'Jour de Base'], new DateTimeImmutable('2026-08-01'), 'en_US'),
    ['en' => 'Custom Observed'],
    new DateTimeImmutable('2026-08-03'),
    'en_US'
);
$customSub->mergeGlobalTranslations($globalTrans);

$customSubFr = new SubstituteHoliday(
    new Holiday('customBase', ['en' => 'Base Day', 'fr' => 'Jour de Base'], new DateTimeImmutable('2026-08-01'), 'fr_FR'),
    ['en' => 'Custom Observed', 'fr' => 'Observé personnalisé'],
    new DateTimeImmutable('2026-08-03'),
    'fr_FR'
);
$customSubFr->mergeGlobalTranslations($globalTrans);

$translationCases[] = [
    'id' => 'translations-fallback-resolution',
    'kind' => 'fallback_resolution',
    'be_national_default_nl_be' => $beHoliday?->getName(),
    'be_national_empty_array' => $beHoliday?->getName([]),
    'be_national_explicit_fr_be' => $beHoliday?->getName(['fr_BE']),
    'be_national_explicit_list_fallback' => $beHoliday?->getName(['ja_JP', 'de_DE']),
    'be_national_key_pseudo_locale' => $beHoliday?->getName([Holiday::LOCALE_KEY]),
    'us_sub_default' => $usSub?->getName(),
    'us_sub_fr' => $usSub?->getName(['fr_FR']),
    'us_sub_nl' => $usSub?->getName(['nl_NL']),
    'us_sub_unknown_explicit' => $usSub?->getName(['zz']),
    'custom_sub_override_en' => $customSub->getName(),
    'custom_sub_override_fr' => $customSub->getName(['fr']),
    'custom_sub_fr_default' => $customSubFr->getName(),
    'custom_sub_fr_empty_array' => $customSubFr->getName([]),
];

writeJson($fixturesDir . '/translations.json', ['cases' => $translationCases]);

// ---------------------------------------------------------------------------
// 7. manifest.json
// ---------------------------------------------------------------------------
$fileCounts = [
    'calendar.json' => count($calendarCases),
    'factory.json' => count($factoryCases),
    'filters-and-methods.json' => count($filterAndMethodCases),
    'providers-full-range.json' => count($fullRangeCases),
    'providers-grid.json' => count($gridCases),
    'translations.json' => count($translationCases),
];
ksort($fileCounts);

$manifest = [
    'format_version' => 1,
    'generator' => 'conformance/php/generate.php',
    'php' => PHP_VERSION,
    'packages' => [
        'azuyalabs/yasumi' => InstalledVersions::getPrettyVersion('azuyalabs/yasumi'),
    ],
    'files' => $fileCounts,
    'total_cases' => array_sum($fileCounts),
];
writeJson($fixturesDir . '/manifest.json', $manifest);

echo "Generated {$manifest['total_cases']} conformance cases across " . count($fileCounts) . " fixture files.\n";
