#!/usr/bin/env python3
"""Build eon-core's offline city database from GeoNames dumps.

Source: GeoNames (https://www.geonames.org), licensed CC BY 4.0.

Inputs (download from https://download.geonames.org/export/dump/ into one
directory):
    cities15000.zip   every city with population > 15,000 (all countries)
    cities1000.zip    every city with population > 1,000 (only KR rows used)
    KR.zip            all South Korean features (only si/gun/gu divisions used)
    admin1CodesASCII.txt
    countryInfo.txt

Outputs (in crates/eon-core/data/):
    cities.tsv      one row per city
    countries.tsv   one row per country: code and lookup keys

The 72 cities that eon-core shipped before this database (BUILTIN_CITIES in
crates/eon-core/src/location.rs) keep their coordinates, timezone, display
name and aliases, so `--city seoul` gives exactly the same chart as before.

Usage:
    python3 scripts/build_city_db.py SOURCE_DIR          # regenerate
    python3 scripts/build_city_db.py SOURCE_DIR --check  # verify committed files
    python3 scripts/build_city_db.py --check             # verify format only

Lookup keys must be normalised exactly like `normalize_key` in
crates/eon-core/src/cities.rs: ASCII letters lowercased, '-', '_', '/' and
',' turned into spaces, '.', apostrophes and backticks removed, whitespace
collapsed. Only keys made of ASCII letters, digits, spaces and Hangul are kept.
"""

import io
import math
import re
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "crates" / "eon-core" / "data"
LOCATION_RS = ROOT / "crates" / "eon-core" / "src" / "location.rs"

CITY_COLUMNS = [
    "geoname_id", "name", "country_code", "admin1_code", "latitude", "longitude",
    "timezone", "population", "legacy", "keys",
]

# Korean names for KR first-level divisions (GeoNames admin1 code -> keys).
KR_ADMIN1_HANGUL = {
    "01": ["제주", "제주도", "제주특별자치도"],
    "03": ["전북", "전라북도", "전북특별자치도"],
    "05": ["충북", "충청북도"],
    "06": ["강원", "강원도", "강원특별자치도"],
    "10": ["부산", "부산광역시"],
    "11": ["서울", "서울특별시"],
    "12": ["인천", "인천광역시"],
    "13": ["경기", "경기도"],
    "14": ["경북", "경상북도"],
    "15": ["대구", "대구광역시"],
    "16": ["전남", "전라남도"],
    "17": ["충남", "충청남도"],
    "18": ["광주", "광주광역시"],
    "19": ["대전", "대전광역시"],
    "20": ["경남", "경상남도"],
    "21": ["울산", "울산광역시"],
    "22": ["세종", "세종특별자치시"],
}

# Korean country names for a few common qualifiers ("파리, 프랑스").
COUNTRY_HANGUL = {
    "KR": ["한국", "대한민국", "남한"], "KP": ["북한", "조선"], "JP": ["일본"],
    "CN": ["중국"], "TW": ["대만", "타이완"], "HK": ["홍콩"], "US": ["미국"],
    "CA": ["캐나다"], "GB": ["영국"], "FR": ["프랑스"], "DE": ["독일"],
    "IT": ["이탈리아"], "ES": ["스페인"], "AU": ["호주"], "NZ": ["뉴질랜드"],
    "IN": ["인도"], "VN": ["베트남"], "TH": ["태국"], "PH": ["필리핀"],
    "SG": ["싱가포르"], "ID": ["인도네시아"], "MY": ["말레이시아"],
    "RU": ["러시아"], "BR": ["브라질"], "MX": ["멕시코"], "AR": ["아르헨티나"],
}

ALLOWED = re.compile(r"^[a-z0-9 가-힣ㄱ-ㆎ]+$")


def normalize_key(s: str) -> str:
    s = "".join(c.lower() if "A" <= c <= "Z" else c for c in s)
    for c in "-_/,":
        s = s.replace(c, " ")
    for c in ".'’`":
        s = s.replace(c, "")
    return " ".join(s.split())


def usable(key: str) -> bool:
    return bool(key) and ALLOWED.match(key) is not None


def is_hangul(s: str) -> bool:
    return any("가" <= c <= "힣" for c in s)


KR_SUFFIXES = (" si", " gun", " gu", "시", "군", "구")


def city_keys(name, ascii_name, alternates, cc):
    """Lookup keys of one GeoNames row.

    The name, the ASCII name and Hangul alternate names (GeoNames' other
    Latin spellings are mostly transliteration noise). In KR also the forms
    without the si/gun/gu suffix, so 'Yongin', '용인' and '용인시' all find
    Yongin-si.
    """
    alts = [a for a in alternates.split(",") if a and is_hangul(a)]
    keys = []
    for k in [name, ascii_name] + alts:
        k = normalize_key(k)
        forms = [k]
        if cc == "KR":
            for suf in KR_SUFFIXES:
                stem = k[: -len(suf)].strip() if k.endswith(suf) else ""
                if stem and (len(stem) >= 2 if is_hangul(stem) else len(stem) >= 3):
                    forms.append(stem)
        for k2 in forms:
            if usable(k2) and k2 not in keys:
                keys.append(k2)
    return keys


def read_zip_rows(path: Path):
    with zipfile.ZipFile(path) as z:
        name = path.stem + ".txt"
        with z.open(name) as f:
            for line in io.TextIOWrapper(f, encoding="utf-8"):
                yield line.rstrip("\n").split("\t")


def legacy_cities():
    """Parse BUILTIN_CITIES from location.rs."""
    src = LOCATION_RS.read_text(encoding="utf-8")
    body = src[src.index("pub static BUILTIN_CITIES"):]
    body = body[: body.index("];")]
    out = []
    for block in re.findall(r"CityInfo \{(.*?)\n    \}", body, re.S):
        def field(k):
            m = re.search(k + r':\s*"([^"]*)"', block)
            return m.group(1) if m else None

        def num(k):
            return float(re.search(k + r":\s*(-?[0-9.]+)", block).group(1))

        aliases = re.findall(r'"([^"]*)"', re.search(r"aliases:\s*&\[(.*?)\]", block, re.S).group(1))
        out.append(dict(name=field("name"), aliases=aliases, lat=num("latitude"),
                        lon=num("longitude"), tz=field("timezone"), country=field("country")))
    if len(out) < 70:
        sys.exit(f"parsed only {len(out)} legacy cities from location.rs")
    return out


def km(lat1, lon1, lat2, lon2):
    p1, p2 = math.radians(lat1), math.radians(lat2)
    dp, dl = p2 - p1, math.radians(lon2 - lon1)
    a = math.sin(dp / 2) ** 2 + math.cos(p1) * math.cos(p2) * math.sin(dl / 2) ** 2
    return 6371.0088 * 2 * math.asin(math.sqrt(a))


def build(src: Path):
    countries = {}
    for line in (src / "countryInfo.txt").read_text(encoding="utf-8").splitlines():
        if line.startswith("#") or not line.strip():
            continue
        f = line.split("\t")
        countries[f[0]] = f[4]
    admin1 = {}
    for line in (src / "admin1CodesASCII.txt").read_text(encoding="utf-8").splitlines():
        f = line.split("\t")
        admin1[f[0]] = (f[1], f[2])

    rows = {}

    def add(f):
        gid = int(f[0])
        if gid in rows:
            return
        name, ascii_name, alternates = f[1], f[2], f[3]
        cc, a1 = f[8], f[10]
        keys = city_keys(name, ascii_name, alternates, cc)
        if not keys:
            return
        a1_names = admin1.get(f"{cc}.{a1}", ("", ""))
        a1_keys = []
        for k in list(a1_names) + (KR_ADMIN1_HANGUL.get(a1, []) if cc == "KR" else []):
            k = normalize_key(k)
            if usable(k) and k not in a1_keys:
                a1_keys.append(k)
        rows[gid] = dict(
            geoname_id=gid, name=name, country_code=cc, admin1_code=a1, region=a1_names[1],
            latitude=float(f[4]), longitude=float(f[5]), timezone=f[17],
            population=int(f[14] or 0), legacy=0, keys=keys, admin1_keys=a1_keys,
        )

    for f in read_zip_rows(src / "cities15000.zip"):
        add(f)
    for f in read_zip_rows(src / "cities1000.zip"):
        if f[8] == "KR":
            add(f)

    # GeoNames lists some Korean cities only as second-level divisions
    # (Yongin-si, 1.08 M people, has no populated-place row). Add every KR
    # si/gun/gu, merging it into a populated place it shares a name with.
    kr_places = [r for r in rows.values() if r["country_code"] == "KR"]
    for f in read_zip_rows(src / "KR.zip"):
        if f[6] != "A" or f[7] != "ADM2":
            continue
        keys = city_keys(f[1], f[2], f[3], "KR")
        lat, lon = float(f[4]), float(f[5])
        twin = [r for r in kr_places if set(r["keys"]) & set(keys)
                and km(r["latitude"], r["longitude"], lat, lon) < 15]
        if twin:
            r = max(twin, key=lambda r: (r["population"], -r["geoname_id"]))
            r["keys"] += [k for k in keys if k not in r["keys"]]
            r["population"] = max(r["population"], int(f[14] or 0))
        else:
            add(f)

    # Pin the cities eon-core shipped before, so their charts do not move.
    by_country = {v: k for k, v in countries.items()}
    by_country.update({"South Korea": "KR", "North Korea": "KP", "USA": "US",
                       "UK": "GB", "United States": "US", "United Kingdom": "GB",
                       "Netherlands": "NL"})
    for legacy in legacy_cities():
        cc = by_country.get(legacy["country"])
        if cc is None:
            sys.exit(f"unknown legacy country {legacy['country']!r}")
        lkeys = [normalize_key(k) for k in [legacy["name"]] + legacy["aliases"]]
        if cc == "KR":
            lkeys += [k for a in lkeys for k in city_keys(a, a, "", cc) if k not in lkeys]
        cand = [r for r in rows.values() if r["country_code"] == cc
                and km(r["latitude"], r["longitude"], legacy["lat"], legacy["lon"]) < 40]
        named = [r for r in cand if set(r["keys"]) & set(lkeys)]
        if named:
            best = max(named, key=lambda r: (r["population"], -r["geoname_id"]))
        elif cand:
            # No shared name: take the nearest GeoNames city.
            best = min(cand, key=lambda r: (km(r["latitude"], r["longitude"],
                                               legacy["lat"], legacy["lon"]), r["geoname_id"]))
            print(f"note: legacy {legacy['name']} matched by distance to {best['name']}", file=sys.stderr)
        else:
            sys.exit(f"no GeoNames match for legacy city {legacy['name']}")
        if best["legacy"]:
            sys.exit(f"two legacy cities map to {best['name']}")
        best.update(name=legacy["name"], latitude=legacy["lat"], longitude=legacy["lon"],
                    timezone=legacy["tz"], legacy=1)
        for k in lkeys:
            if usable(k) and k not in best["keys"]:
                best["keys"].append(k)

    country_rows = []
    for cc, name in sorted(countries.items()):
        keys = []
        for k in [cc, name] + COUNTRY_HANGUL.get(cc, []):
            k = normalize_key(k)
            if usable(k) and k not in keys:
                keys.append(k)
        country_rows.append((cc, name, keys))
    return [rows[g] for g in sorted(rows)], country_rows


def render(cities, countries, sources):
    offsets = {}
    out = io.StringIO()
    out.write("# eon-core offline city database. Generated by scripts/build_city_db.py; do not edit.\n")
    out.write("# Source: GeoNames (https://www.geonames.org), CC BY 4.0. " + sources + "\n")
    out.write("# " + "\t".join(CITY_COLUMNS) + "\n")
    for r in cities:
        offsets[r["geoname_id"]] = len(out.getvalue().encode("utf-8"))
        out.write("\t".join([
            str(r["geoname_id"]), r["name"], r["country_code"], r["admin1_code"],
            f"{r['latitude']:.4f}".rstrip("0").rstrip("."),
            f"{r['longitude']:.4f}".rstrip("0").rstrip("."),
            r["timezone"], str(r["population"]), str(r["legacy"]),
            "|".join(r["keys"]),
        ]) + "\n")
    cout = io.StringIO()
    cout.write("# eon-core country keys. Generated by scripts/build_city_db.py; do not edit.\n")
    cout.write("# Source: GeoNames countryInfo.txt (https://www.geonames.org), CC BY 4.0.\n")
    cout.write("# country_code\tname\tkeys\n")
    for cc, name, keys in countries:
        cout.write(f"{cc}\t{name}\t{'|'.join(keys)}\n")
    # Lookup index: one line per key, sorted by UTF-8 bytes so the library
    # can binary-search it; each line lists the byte offsets of the rows in
    # cities.tsv carrying that key.
    index = {}
    for r in cities:
        for k in r["keys"]:
            index.setdefault(k, []).append(offsets[r["geoname_id"]])
    iout = io.StringIO()
    for k in sorted(index, key=lambda k: k.encode("utf-8")):
        iout.write(k + "\t" + ",".join(map(str, index[k])) + "\n")
    # First-level divisions used by the rows: "CC.code<TAB>name<TAB>keys",
    # sorted by bytes for binary search.
    regions = {}
    for r in cities:
        regions[f"{r['country_code']}.{r['admin1_code']}"] = (r["region"], r["admin1_keys"])
    aout = io.StringIO()
    for code in sorted(regions, key=lambda k: k.encode("utf-8")):
        name, keys = regions[code]
        aout.write(f"{code}\t{name}\t{'|'.join(keys)}\n")
    return out.getvalue(), cout.getvalue(), iout.getvalue(), aout.getvalue()


def check_format(text: str) -> int:
    n, seen, prev = 0, set(), 0
    for line in text.splitlines():
        if line.startswith("#"):
            continue
        f = line.split("\t")
        assert len(f) == len(CITY_COLUMNS), line
        gid = int(f[0])
        assert gid > prev, f"rows not sorted at {gid}"
        prev = gid
        assert -90 <= float(f[4]) <= 90 and -180 <= float(f[5]) <= 180, line
        assert f[6], f"missing timezone: {line}"
        for k in f[9].split("|"):
            assert usable(k) and normalize_key(k) == k, f"bad key {k!r} in {line}"
        n += 1
    return n


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    check = "--check" in sys.argv
    cities_path, countries_path = DATA / "cities.tsv", DATA / "countries.tsv"
    index_path = DATA / "city_index.tsv"
    admin1_path = DATA / "admin1.tsv"
    if not args:
        if not check:
            sys.exit(__doc__)
        n = check_format(cities_path.read_text(encoding="utf-8"))
        print(f"ok ({n} cities, format only)")
        return
    src = Path(args[0])
    cities, countries = build(src)
    sources = "cities15000 (all countries) + cities1000 (KR) + KR ADM2 divisions"
    stamp = src / "SOURCE_DATE"
    if stamp.exists():
        sources += ", downloaded " + stamp.read_text().strip()
    text, ctext, itext, atext = render(cities, countries, sources)
    if check:
        same = cities_path.read_text(encoding="utf-8") == text and \
            countries_path.read_text(encoding="utf-8") == ctext and \
            index_path.read_text(encoding="utf-8") == itext and \
            admin1_path.read_text(encoding="utf-8") == atext
        if not same:
            sys.exit("committed city database differs from the given sources")
        print(f"ok ({check_format(text)} cities)")
        return
    DATA.mkdir(parents=True, exist_ok=True)
    cities_path.write_text(text, encoding="utf-8")
    countries_path.write_text(ctext, encoding="utf-8")
    index_path.write_text(itext, encoding="utf-8")
    admin1_path.write_text(atext, encoding="utf-8")
    print(f"wrote {len(cities)} cities ({len(text.encode())} bytes), index {len(itext.encode())} bytes, "
          f"{len(countries)} countries; "
          f"{sum(r['legacy'] for r in cities)} legacy cities pinned")


if __name__ == "__main__":
    main()
