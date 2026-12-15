#!/usr/bin/env python3
"""Reproducibly generate static Rust data tables from pinned azuyalabs/yasumi 2.13.0."""

from __future__ import annotations

import argparse
import json
import pathlib
import subprocess
import sys

UPSTREAM_PACKAGE = "azuyalabs/yasumi"
UPSTREAM_VERSION = "2.13.0"
UPSTREAM_COMMIT = "d2fa2136388e068b9501fb0a55ffcb11293af468"

HEADER = f"""// Generated from {UPSTREAM_PACKAGE} {UPSTREAM_VERSION} (commit {UPSTREAM_COMMIT}).
// Upstream licence: MIT (Copyright (c) 2015 - 2026 AzuyaLabs).
// Generator: scripts/generate_data.py
//
// Do not edit by hand; regenerate with `python3 scripts/generate_data.py`.

"""

PHP_EXTRACT = r"""
$yasumiRoot = $argv[1];
spl_autoload_register(function ($class) use ($yasumiRoot) {
    $prefix = 'Yasumi\\';
    if (strncmp($prefix, $class, strlen($prefix)) === 0) {
        $rel = str_replace('\\', '/', substr($class, strlen($prefix)));
        $file = $yasumiRoot . '/src/Yasumi/' . $rel . '.php';
        if (file_exists($file)) {
            require $file;
        }
    }
});

use Yasumi\Provider\AbstractProvider;
use Yasumi\Provider\SouthKorea;
use Yasumi\Translations;
use Yasumi\Yasumi;

date_default_timezone_set('UTC');

$locales = Yasumi::getAvailableLocales();
sort($locales);

$providers = Yasumi::getProviders();
ksort($providers);

$weekendData = AbstractProvider::WEEKEND_DATA;
ksort($weekendData);

$allProviders = array_values($providers);
$allProviders[] = 'Czechia';
sort($allProviders);

$sources = [];
foreach ($allProviders as $prov) {
    $cal = Yasumi::create($prov, 2026, 'en_US');
    $sources[$prov] = $cal->getSources();
}

$trans = new Translations($locales);
$trans->loadTranslations($yasumiRoot . '/src/Yasumi/data/translations');
$globalTranslations = $trans->translations;
ksort($globalTranslations);
foreach ($globalTranslations as $k => $map) {
    ksort($map);
    $globalTranslations[$k] = $map;
}

$koreanNames = SouthKorea::HOLIDAY_NAMES;
ksort($koreanNames);
foreach ($koreanNames as $k => $map) {
    ksort($map);
    $koreanNames[$k] = $map;
}

// Parse NewZealand Matariki dates by probing 2022..2052
$matariki = [];
for ($y = 2022; $y <= 2052; $y++) {
    $nz = Yasumi::create('NewZealand', $y, 'en_US');
    $h = $nz->getHoliday('matariki');
    if ($h !== null) {
        $matariki[$y] = [(int) $h->format('n'), (int) $h->format('j')];
    }
}

$parseYmd = static function (array $entries): array {
    $out = [];
    ksort($entries);
    foreach ($entries as $y => $s) {
        [$yy, $mm, $dd] = array_map('intval', explode('-', $s));
        $out[] = [$yy, $mm, $dd];
    }
    return $out;
};

echo json_encode([
    'locales' => $locales,
    'providers' => $providers,
    'weekend_data' => $weekendData,
    'sources' => $sources,
    'global_translations' => $globalTranslations,
    'korean_seollal' => $parseYmd(SouthKorea::LUNAR_HOLIDAY['seollal']),
    'korean_buddhas_birthday' => $parseYmd(SouthKorea::LUNAR_HOLIDAY['buddhasBirthday']),
    'korean_chuseok' => $parseYmd(SouthKorea::LUNAR_HOLIDAY['chuseok']),
    'korean_holiday_names' => $koreanNames,
    'new_zealand_matariki' => array_map(
        static fn (int $y, array $md): array => [$y, $md[0], $md[1]],
        array_keys($matariki),
        array_values($matariki)
    ),
], JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR);
"""


def rs_str(s: str) -> str:
    return json.dumps(s, ensure_ascii=False)


def write_locales(out_dir: pathlib.Path, locales: list[str]) -> None:
    lines = [HEADER, "/// All supported Yasumi locale identifiers (sorted for binary search).\n"]
    lines.append("pub(crate) const AVAILABLE_LOCALES: &[&str] = &[\n")
    for loc in locales:
        lines.append(f"    {rs_str(loc)},\n")
    lines.append("];\n")
    (out_dir / "locales.rs").write_text("".join(lines), encoding="utf-8")


def write_providers(
    out_dir: pathlib.Path,
    providers: dict[str, str],
    weekend_data: dict[str, list[int]],
    sources: dict[str, list[str]],
) -> None:
    lines = [HEADER]
    lines.append("/// ISO 3166-2 code to canonical provider name (sorted by ISO code).\n")
    lines.append("pub(crate) const PROVIDERS: &[(&str, &str)] = &[\n")
    for iso, name in sorted(providers.items()):
        lines.append(f"    ({rs_str(iso)}, {rs_str(name)}),\n")
    lines.append("];\n\n")

    lines.append("/// Country-specific weekend weekday indices (0 = Sunday .. 6 = Saturday).\n")
    lines.append("pub(crate) const WEEKEND_DATA: &[(&str, &[u8])] = &[\n")
    for iso, days in sorted(weekend_data.items()):
        days_lit = ", ".join(str(d) for d in days)
        lines.append(f"    ({rs_str(iso)}, &[{days_lit}]),\n")
    lines.append("];\n\n")

    lines.append("/// Reference source URLs per canonical provider name.\n")
    lines.append("pub(crate) const PROVIDER_SOURCES: &[(&str, &[&str])] = &[\n")
    for name, urls in sorted(sources.items()):
        if not urls:
            lines.append(f"    ({rs_str(name)}, &[]),\n")
        else:
            lines.append(f"    ({rs_str(name)}, &[\n")
            for u in urls:
                lines.append(f"        {rs_str(u)},\n")
            lines.append("    ]),\n")
    lines.append("];\n")
    (out_dir / "providers.rs").write_text("".join(lines), encoding="utf-8")


def write_translations(out_dir: pathlib.Path, translations: dict[str, dict[str, str]]) -> None:
    lines = [HEADER]
    lines.append("/// Global holiday translations sorted by holiday key, then locale.\n")
    lines.append("pub(crate) const GLOBAL_TRANSLATIONS: &[(&str, &[(&str, &str)])] = &[\n")
    for key, entries in sorted(translations.items()):
        lines.append(f"    ({rs_str(key)}, &[\n")
        for loc, text in sorted(entries.items()):
            lines.append(f"        ({rs_str(loc)}, {rs_str(text)}),\n")
        lines.append("    ]),\n")
    lines.append("];\n")
    (out_dir / "translations.rs").write_text("".join(lines), encoding="utf-8")


def write_lunar(out_dir: pathlib.Path, data: dict) -> None:
    lines = [HEADER]

    def emit_ymd_table(doc: str, name: str, rows: list[list[int]]) -> None:
        lines.append(f"/// {doc}\n")
        lines.append(f"pub(crate) const {name}: &[(i32, u8, u8)] = &[\n")
        for y, m, d in rows:
            lines.append(f"    ({y}, {m}, {d}),\n")
        lines.append("];\n\n")

    emit_ymd_table(
        "South Korea Seollal dates from KASI lunar conversion table (1985-2050).",
        "KOREAN_SEOLLAL",
        data["korean_seollal"],
    )
    emit_ymd_table(
        "South Korea Buddha's Birthday dates from KASI lunar conversion table (1975-2050).",
        "KOREAN_BUDDHAS_BIRTHDAY",
        data["korean_buddhas_birthday"],
    )
    emit_ymd_table(
        "South Korea Chuseok dates from KASI lunar conversion table (1949-2050).",
        "KOREAN_CHUSEOK",
        data["korean_chuseok"],
    )
    emit_ymd_table(
        "New Zealand Matariki dates from the Matariki Advisory Committee (2022-2052).",
        "NEW_ZEALAND_MATARIKI",
        data["new_zealand_matariki"],
    )

    lines.append("/// South Korea holiday names table (`SouthKorea::HOLIDAY_NAMES`).\n")
    lines.append("pub(crate) const KOREAN_HOLIDAY_NAMES: &[(&str, &[(&str, &str)])] = &[\n")
    for key, entries in sorted(data["korean_holiday_names"].items()):
        if not entries:
            lines.append(f"    ({rs_str(key)}, &[]),\n")
        else:
            lines.append(f"    ({rs_str(key)}, &[\n")
            for loc, text in sorted(entries.items()):
                lines.append(f"        ({rs_str(loc)}, {rs_str(text)}),\n")
            lines.append("    ]),\n")
    lines.append("];\n")

    (out_dir / "lunar.rs").write_text("".join(lines), encoding="utf-8")


def main() -> int:
    repo_root = pathlib.Path(__file__).resolve().parent.parent
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--yasumi-dir",
        type=pathlib.Path,
        default=repo_root / "conformance/php/vendor/azuyalabs/yasumi",
        help="Path to the pinned azuyalabs/yasumi 2.13.0 directory",
    )
    parser.add_argument(
        "--out-dir",
        type=pathlib.Path,
        default=repo_root / "crates/laravel-rust-holidays-core/src/data",
        help="Output directory for generated Rust data modules",
    )
    args = parser.parse_args()

    if not args.yasumi_dir.is_dir():
        print(f"error: Yasumi directory not found: {args.yasumi_dir}", file=sys.stderr)
        return 1

    proc = subprocess.run(
        ["php", "-r", PHP_EXTRACT, str(args.yasumi_dir)],
        capture_output=True,
        text=True,
        check=True,
    )
    data = json.loads(proc.stdout)

    args.out_dir.mkdir(parents=True, exist_ok=True)
    write_locales(args.out_dir, data["locales"])
    write_providers(args.out_dir, data["providers"], data["weekend_data"], data["sources"])
    write_translations(args.out_dir, data["global_translations"])
    write_lunar(args.out_dir, data)

    print(
        f"Generated data modules in {args.out_dir}: "
        f"{len(data['locales'])} locales, "
        f"{len(data['providers'])} ISO providers, "
        f"{len(data['global_translations'])} global translation keys."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
