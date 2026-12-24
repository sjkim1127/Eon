//! Offline world city database.
//!
//! 34,520 places from [GeoNames](https://www.geonames.org) (CC BY 4.0):
//! - every city with more than 15,000 people;
//! - every South Korean place with more than 1,000 people;
//! - every South Korean si, gun and gu.
//!
//! The data lives in `data/` and is rebuilt with `scripts/build_city_db.py`.
//! The 72 cities eon-core shipped before ([`crate::BUILTIN_CITIES`]) keep
//! their coordinates and timezone, so a chart cast for `--city seoul` does not
//! move.
//!
//! Names match in English and Korean, ignoring case, hyphens, dots and Latin
//! accents: `seoul`, `서울`, `서울특별시` and `Seoul-si` are the same query.
//! When several places share a name, the most populous wins; add a country or
//! first-level division after a comma to pick another one (`Gwangju, Gyeonggi`,
//! `광주, 경기`, `Paris, US`).
//!
//! A name lookup binary-searches a sorted key index and reads only the rows it
//! needs, so it touches a few pages of the embedded data. Only
//! [`nearest_city`] and [`cities`] read the whole table.

use std::collections::HashMap;
use std::fmt;
use std::sync::{Mutex, OnceLock};

use crate::location::CityInfo;

/// One row per city: `geoname_id name country_code admin1_code latitude
/// longitude timezone population legacy keys`.
static CITIES_TSV: &str = include_str!("../data/cities.tsv");
/// `key<TAB>offset,offset,...`, sorted by UTF-8 bytes; offsets point at rows
/// of `CITIES_TSV`.
static INDEX_TSV: &str = include_str!("../data/city_index.tsv");
/// `CC.admin1<TAB>name<TAB>keys`, sorted by UTF-8 bytes.
static ADMIN1_TSV: &str = include_str!("../data/admin1.tsv");
/// `CC<TAB>name<TAB>keys`, sorted by code, after `#` header lines.
static COUNTRIES_TSV: &str = include_str!("../data/countries.tsv");

/// Above this distance from the nearest known city, the timezone of a bare
/// coordinate falls back to the nautical zone of its longitude.
const NEAREST_CITY_MAX_KM: f64 = 300.0;

// ---------------------------------------------------------------------------
// Sorted-text helpers
// ---------------------------------------------------------------------------

/// The text after any leading `#` lines.
fn body(text: &'static str) -> &'static str {
    let mut rest = text;
    while rest.starts_with('#') {
        rest = rest.find('\n').map_or("", |i| &rest[i + 1..]);
    }
    rest
}

fn line_key(line: &str) -> &str {
    line.split('\t').next().unwrap_or("")
}

/// Byte offset of the first line whose key is `>= key` in a text of lines
/// sorted by key bytes.
fn lower_bound(text: &str, key: &str) -> usize {
    let bytes = text.as_bytes();
    let (mut lo, mut hi) = (0, bytes.len());
    // `lo` and `hi` are line starts (or the end); lines before `lo` sort
    // below `key`, lines from `hi` on sort at or above it.
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let start = bytes[lo..mid]
            .iter()
            .rposition(|&b| b == b'\n')
            .map_or(lo, |i| lo + i + 1);
        let end = bytes[start..]
            .iter()
            .position(|&b| b == b'\n')
            .map_or(bytes.len(), |i| start + i);
        if line_key(&text[start..end]).as_bytes() < key.as_bytes() {
            lo = (end + 1).min(bytes.len());
        } else {
            hi = start;
        }
    }
    lo
}

/// Lines of a sorted text from `lower_bound(key)` on.
fn lines_from(text: &'static str, key: &str) -> impl Iterator<Item = &'static str> {
    text[lower_bound(text, key)..].lines()
}

/// The rest of the line (after the first tab) whose key equals `key`.
fn sorted_get(text: &'static str, key: &str) -> Option<&'static str> {
    let line = lines_from(text, key).next()?;
    match line.split_once('\t') {
        Some((k, rest)) if k == key => Some(rest),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// Rows
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Row {
    offset: usize,
    id: u32,
    name: &'static str,
    cc: &'static str,
    admin1: &'static str,
    lat: f64,
    lon: f64,
    tz: &'static str,
    population: u32,
    legacy: bool,
    keys: &'static str,
}

fn row_at(offset: usize) -> Option<Row> {
    let rest = CITIES_TSV.get(offset..)?;
    let line = rest.split('\n').next()?;
    let mut f = line.split('\t');
    let mut next = || f.next();
    Some(Row {
        offset,
        id: next()?.parse().ok()?,
        name: next()?,
        cc: next()?,
        admin1: next()?,
        lat: next()?.parse().ok()?,
        lon: next()?.parse().ok()?,
        tz: next()?,
        population: next()?.parse().unwrap_or(0),
        legacy: next()? == "1",
        keys: next()?,
    })
}

/// Rows of the whole table, in order.
fn all_rows() -> impl Iterator<Item = Row> {
    let text = body(CITIES_TSV);
    let mut pos = CITIES_TSV.len() - text.len();
    text.split_inclusive('\n').filter_map(move |line| {
        let off = pos;
        pos += line.len();
        row_at(off)
    })
}

fn region_of(cc: &str, admin1: &str) -> Option<(&'static str, &'static str)> {
    sorted_get(ADMIN1_TSV, &format!("{cc}.{admin1}"))
        .map(|rest| rest.split_once('\t').unwrap_or((rest, "")))
}

fn country_of(cc: &str) -> Option<(&'static str, &'static str)> {
    sorted_get(body(COUNTRIES_TSV), cc).map(|rest| rest.split_once('\t').unwrap_or((rest, "")))
}

/// The `&'static CityInfo` of a row, built once per row.
fn info(row: &Row) -> &'static CityInfo {
    static CACHE: OnceLock<Mutex<HashMap<usize, &'static CityInfo>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let mut cache = cache.lock().unwrap_or_else(|e| e.into_inner());
    cache.entry(row.offset).or_insert_with(|| {
        let aliases: &'static [&'static str] =
            Box::leak(row.keys.split('|').collect::<Vec<_>>().into_boxed_slice());
        Box::leak(Box::new(CityInfo {
            name: row.name,
            aliases,
            latitude: row.lat,
            longitude: row.lon,
            timezone: row.tz,
            country: country_of(row.cc).map_or(row.cc, |c| c.0),
            country_code: row.cc,
            region: region_of(row.cc, row.admin1).map_or("", |r| r.0),
            population: row.population,
            geoname_id: row.id,
        }))
    })
}

/// Every city in the database, ordered by GeoNames id. Reads the whole table.
pub fn cities() -> impl Iterator<Item = &'static CityInfo> {
    all_rows().map(|r| info(&r))
}

// ---------------------------------------------------------------------------
// Name lookup
// ---------------------------------------------------------------------------

fn fold_accent(c: char) -> Option<&'static str> {
    Some(match c {
        'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' | 'ā' | 'ă' | 'ą' => "a",
        'ç' | 'ć' | 'č' => "c",
        'ď' | 'đ' => "d",
        'é' | 'è' | 'ê' | 'ë' | 'ē' | 'ė' | 'ę' | 'ě' => "e",
        'ğ' => "g",
        'í' | 'ì' | 'î' | 'ï' | 'ī' | 'ı' => "i",
        'ł' => "l",
        'ñ' | 'ń' | 'ň' => "n",
        'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ø' | 'ō' | 'ő' => "o",
        'ř' => "r",
        'ś' | 'š' | 'ş' | 'ș' => "s",
        'ť' | 'ţ' | 'ț' => "t",
        'ú' | 'ù' | 'û' | 'ü' | 'ū' | 'ů' | 'ű' => "u",
        'ý' | 'ÿ' => "y",
        'ź' | 'ż' | 'ž' => "z",
        'ß' => "ss",
        'æ' => "ae",
        'œ' => "oe",
        _ => return None,
    })
}

/// Normalise a name for lookup. On keys this must agree with `normalize_key`
/// in `scripts/build_city_db.py` (keys never contain accented letters, so the
/// accent folding only affects queries).
pub(crate) fn normalize_key(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut pending_space = false;
    for c in s.chars() {
        let c = match c {
            '-' | '_' | '/' | ',' => ' ',
            '.' | '\'' | '\u{2019}' | '`' => continue,
            c if c.is_ascii_uppercase() => c.to_ascii_lowercase(),
            c => c,
        };
        if c.is_whitespace() {
            pending_space = !out.is_empty();
            continue;
        }
        if pending_space {
            out.push(' ');
            pending_space = false;
        }
        let lower = c.to_lowercase().next().unwrap_or(c);
        match fold_accent(lower) {
            Some(f) => out.push_str(f),
            None => out.push(c),
        }
    }
    out
}

fn has_key(keys: &str, key: &str) -> bool {
    keys.split('|').any(|k| k == key)
}

fn rank(a: &Row, b: &Row) -> std::cmp::Ordering {
    b.legacy
        .cmp(&a.legacy)
        .then(b.population.cmp(&a.population))
        .then(a.id.cmp(&b.id))
}

fn rows_at(offsets: &str) -> impl Iterator<Item = Row> + '_ {
    offsets
        .split(',')
        .filter_map(|o| o.parse().ok())
        .filter_map(row_at)
}

fn matches_qualifier(row: &Row, q: &str) -> bool {
    if q.is_empty() || row.admin1.eq_ignore_ascii_case(q) {
        return true;
    }
    let prefix = |keys: &str| q.chars().count() >= 3 && keys.split('|').any(|k| k.starts_with(q));
    if let Some((_, keys)) = region_of(row.cc, row.admin1) {
        if has_key(keys, q) || prefix(keys) {
            return true;
        }
    }
    country_of(row.cc).is_some_and(|(_, keys)| has_key(keys, q) || prefix(keys))
}

/// A city query that did not resolve.
#[derive(Debug, Clone)]
pub struct CityLookupError {
    pub query: String,
    /// Places the query may have meant, most populous first.
    pub suggestions: Vec<&'static CityInfo>,
}

impl fmt::Display for CityLookupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Unknown city '{}'.", self.query)?;
        if !self.suggestions.is_empty() {
            let list: Vec<String> = self.suggestions.iter().map(|c| describe(c)).collect();
            write!(f, " Did you mean: {}?", list.join("; "))?;
        }
        write!(
            f,
            " Add a country or region after a comma (e.g. 'Gwangju, Gyeonggi', 'Paris, US') or give --lat, --lon and --tz."
        )
    }
}

impl std::error::Error for CityLookupError {}

/// `Name (CC, Region)` for messages.
pub fn describe(city: &CityInfo) -> String {
    if city.region.is_empty() {
        format!("{} ({})", city.name, city.country_code)
    } else {
        format!("{} ({}, {})", city.name, city.country_code, city.region)
    }
}

/// Resolve a city name, optionally qualified as `name, country-or-region`.
///
/// Exact names only: a query that matches no name fails with suggestions
/// (names starting with the query) rather than picking a partial match.
pub fn resolve_city(query: &str) -> Result<&'static CityInfo, CityLookupError> {
    let (place, qualifier) = query.split_once(',').unwrap_or((query, ""));
    let key = normalize_key(place);
    let qkey = normalize_key(qualifier);
    let fail = |suggestions| CityLookupError {
        query: query.trim().to_string(),
        suggestions,
    };
    if key.is_empty() {
        return Err(fail(Vec::new()));
    }
    let mut found: Vec<Row> = sorted_get(INDEX_TSV, &key)
        .map(|offsets| rows_at(offsets).collect())
        .unwrap_or_default();
    if found.is_empty() {
        return Err(fail(suggest(&key)));
    }
    found.sort_by(rank);
    match found.iter().find(|r| matches_qualifier(r, &qkey)) {
        Some(r) => Ok(info(r)),
        None => Err(fail(found.iter().take(5).map(info).collect())),
    }
}

/// Places matching a name query, exact names first, then names that start with it; each group
/// most populous first. The second value is true when more than `limit` places matched.
///
/// The query takes the same `name, country-or-region` qualifier as [`resolve_city`].
pub fn search_cities(query: &str, limit: usize) -> (Vec<&'static CityInfo>, bool) {
    let (place, qualifier) = query.split_once(',').unwrap_or((query, ""));
    let key = normalize_key(place);
    let qkey = normalize_key(qualifier);
    if key.is_empty() {
        return (Vec::new(), false);
    }
    let mut exact: Vec<Row> = sorted_get(INDEX_TSV, &key)
        .map(|offsets| rows_at(offsets).collect())
        .unwrap_or_default();
    let mut prefixed: Vec<Row> = lines_from(INDEX_TSV, &key)
        .take_while(|l| line_key(l).starts_with(&key))
        .filter(|l| line_key(l) != key)
        .flat_map(|line| rows_at(line.split_once('\t').map_or("", |(_, o)| o)))
        .collect();
    exact.sort_by(rank);
    prefixed.sort_by(rank);
    let mut seen = std::collections::HashSet::new();
    let mut found = exact
        .into_iter()
        .chain(prefixed)
        .filter(|r| seen.insert(r.offset) && matches_qualifier(r, &qkey));
    let cities = found.by_ref().take(limit).map(|r| info(&r)).collect();
    (cities, found.next().is_some())
}

fn suggest(key: &str) -> Vec<&'static CityInfo> {
    if key.chars().count() < 2 {
        return Vec::new();
    }
    let mut hits: Vec<Row> = lines_from(INDEX_TSV, key)
        .take_while(|l| line_key(l).starts_with(key))
        .flat_map(|line| rows_at(line.split_once('\t').map_or("", |(_, o)| o)))
        .collect();
    hits.sort_by(rank);
    hits.dedup_by_key(|r| r.offset);
    hits.iter().take(5).map(info).collect()
}

// ---------------------------------------------------------------------------
// Coordinates
// ---------------------------------------------------------------------------

/// Great-circle distance in kilometres.
pub fn distance_km(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let (p1, p2) = (lat1.to_radians(), lat2.to_radians());
    let dp = p2 - p1;
    let dl = (lon2 - lon1).to_radians();
    let a = (dp / 2.0).sin().powi(2) + p1.cos() * p2.cos() * (dl / 2.0).sin().powi(2);
    6371.0088 * 2.0 * a.sqrt().min(1.0).asin()
}

/// Unit-sphere point used by the spatial KD-tree for [`nearest_city`].
struct KdNode {
    xyz: [f64; 3],
    offset: usize,
    id: u32,
    axis: u8,
    left: usize,
    right: usize,
}

const NO_NODE: usize = usize::MAX;

fn unit_vec(lat_deg: f64, lon_deg: f64) -> [f64; 3] {
    let (slat, clat) = lat_deg.to_radians().sin_cos();
    let (slon, clon) = lon_deg.to_radians().sin_cos();
    [clat * clon, clat * slon, slat]
}

fn sq_dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx * dx + dy * dy + dz * dz
}

fn build_kd(items: &mut [([f64; 3], usize, u32)], depth: usize, out: &mut Vec<KdNode>) -> usize {
    if items.is_empty() {
        return NO_NODE;
    }
    let axis = depth % 3;
    let mid = items.len() / 2;
    items.select_nth_unstable_by(mid, |a, b| a.0[axis].total_cmp(&b.0[axis]));
    let (xyz, offset, id) = items[mid];
    let node_idx = out.len();
    out.push(KdNode {
        xyz,
        offset,
        id,
        axis: axis as u8,
        left: NO_NODE,
        right: NO_NODE,
    });
    let left = build_kd(&mut items[..mid], depth + 1, out);
    let right = build_kd(&mut items[mid + 1..], depth + 1, out);
    out[node_idx].left = left;
    out[node_idx].right = right;
    node_idx
}

fn spatial_index() -> &'static [KdNode] {
    static INDEX: OnceLock<Vec<KdNode>> = OnceLock::new();
    INDEX.get_or_init(|| {
        let mut items: Vec<([f64; 3], usize, u32)> = all_rows()
            .map(|r| (unit_vec(r.lat, r.lon), r.offset, r.id))
            .collect();
        let mut nodes = Vec::with_capacity(items.len());
        build_kd(&mut items, 0, &mut nodes);
        nodes
    })
}

fn search_kd(nodes: &[KdNode], idx: usize, target: [f64; 3], best: &mut (f64, u32, usize)) {
    if idx == NO_NODE {
        return;
    }
    let node = &nodes[idx];
    let d2 = sq_dist(target, node.xyz);
    if d2 < best.0 || (d2 == best.0 && node.id < best.1) {
        *best = (d2, node.id, node.offset);
    }
    let diff = target[node.axis as usize] - node.xyz[node.axis as usize];
    let (near, far) = if diff <= 0.0 {
        (node.left, node.right)
    } else {
        (node.right, node.left)
    };
    search_kd(nodes, near, target, best);
    if diff * diff <= best.0 {
        search_kd(nodes, far, target, best);
    }
}

/// Nearest city to a coordinate and its distance in kilometres.
///
/// Backed by a lazily built unit-sphere 3D KD-tree; exact Euclidean chord
/// distance is strictly monotonic with great-circle distance.
pub fn nearest_city(latitude: f64, longitude: f64) -> Option<(&'static CityInfo, f64)> {
    let nodes = spatial_index();
    if nodes.is_empty() {
        return None;
    }
    let target = unit_vec(latitude, longitude);
    let mut best = (f64::INFINITY, u32::MAX, 0usize);
    search_kd(nodes, 0, target, &mut best);
    let row = row_at(best.2)?;
    let d = distance_km(latitude, longitude, row.lat, row.lon);
    Some((info(&row), d))
}

/// Where a coordinate's timezone came from.
#[derive(Debug, Clone, PartialEq)]
pub enum TimezoneSource {
    /// The nearest city in the database, this many kilometres away.
    NearestCity(&'static CityInfo, f64),
    /// No city within 300 km: the nautical zone of the longitude.
    NauticalZone,
}

/// IANA timezone for a bare coordinate.
///
/// Uses the nearest city within 300 km, otherwise the nautical zone
/// (`Etc/GMT±N`, N = longitude / 15 rounded). Near a timezone border the
/// nearest city can sit across it, so pass the timezone explicitly when it
/// is known.
pub fn timezone_for_coordinates(latitude: f64, longitude: f64) -> (String, TimezoneSource) {
    if let Some((city, d)) = nearest_city(latitude, longitude) {
        if d <= NEAREST_CITY_MAX_KM {
            return (
                city.timezone.to_string(),
                TimezoneSource::NearestCity(city, d),
            );
        }
    }
    let hours = (longitude / 15.0).round().clamp(-12.0, 12.0) as i32;
    let tz = match hours {
        0 => "Etc/GMT".to_string(),
        // POSIX sign convention: Etc/GMT-9 is nine hours ahead of UTC.
        h => format!("Etc/GMT{:+}", -h),
    };
    (tz, TimezoneSource::NauticalZone)
}

#[cfg(test)]
mod tests {
    #[test]
    fn search_lists_exact_names_before_prefixes_and_reports_truncation() {
        let (found, truncated) = search_cities("seoul", 5);
        assert_eq!(found[0].name, "Seoul");
        assert!(found.len() <= 5);
        assert_eq!(search_cities("서울", 5).0[0].name, "Seoul");
        let (one, truncated_one) = search_cities("san", 1);
        assert!(one.len() == 1 && truncated_one);
        let (paris, _) = search_cities("Paris, US", 10);
        assert!(!paris.is_empty() && paris.iter().all(|c| c.country_code == "US"));
        assert!(search_cities("  ", 5).0.is_empty());
        let _ = truncated;
    }

    use super::*;
    #[allow(deprecated)]
    use crate::location::BUILTIN_CITIES;

    fn city(q: &str) -> &'static CityInfo {
        resolve_city(q).unwrap_or_else(|e| panic!("{q}: {e}"))
    }

    #[test]
    fn database_loads_every_row() {
        let n = body(CITIES_TSV).lines().count();
        assert_eq!(cities().count(), n);
        assert!(n > 34_000, "{n}");
        let mut zones: Vec<&str> = all_rows().map(|r| r.tz).collect();
        zones.sort_unstable();
        zones.dedup();
        for z in zones {
            assert!(z.parse::<eon_tz::Tz>().is_ok(), "{z}");
        }
    }

    #[test]
    fn sorted_files_are_sorted_and_index_points_at_rows() {
        for text in [INDEX_TSV, ADMIN1_TSV, body(COUNTRIES_TSV)] {
            let keys: Vec<&str> = text.lines().map(line_key).collect();
            assert!(keys.windows(2).all(|w| w[0].as_bytes() < w[1].as_bytes()));
            // Every key is found by the binary search.
            for k in keys {
                assert!(sorted_get(text, k).is_some(), "{k}");
            }
        }
        let mut n = 0;
        for line in INDEX_TSV.lines() {
            let (key, offsets) = line.split_once('\t').unwrap();
            for row in rows_at(offsets) {
                assert!(has_key(row.keys, key), "{key} -> {}", row.name);
                n += 1;
            }
        }
        let keys: usize = all_rows().map(|r| r.keys.split('|').count()).sum();
        assert_eq!(n, keys, "index and rows disagree");
    }

    #[test]
    fn keys_are_normalised_like_the_build_script() {
        for r in all_rows() {
            for k in r.keys.split('|') {
                assert_eq!(normalize_key(k), k, "{}", r.name);
            }
        }
        assert_eq!(normalize_key("  Seoul-si "), "seoul si");
        assert_eq!(normalize_key("Washington, D.C."), "washington dc");
        assert_eq!(normalize_key("서울 특별시"), "서울 특별시");
        assert_eq!(normalize_key("São Paulo"), "sao paulo");
        assert_eq!(normalize_key("ZÜRICH"), "zurich");
    }

    /// Every name and alias of the 72 cities eon-core shipped before still
    /// resolves to the same coordinates and timezone.
    #[test]
    #[allow(deprecated)]
    fn legacy_cities_keep_their_coordinates() {
        for old in BUILTIN_CITIES {
            for q in std::iter::once(&old.name).chain(old.aliases.iter()) {
                let new = city(q);
                assert_eq!(
                    (new.latitude, new.longitude, new.timezone),
                    (old.latitude, old.longitude, old.timezone),
                    "{q}"
                );
                assert_eq!(new.name, old.name, "{q}");
            }
        }
    }

    #[test]
    fn korean_names_and_divisions() {
        assert_eq!(city("서울").name, "Seoul");
        assert_eq!(city("서울특별시").name, "Seoul");
        assert_eq!(city("목포").name, "Mokpo");
        assert_eq!(city("Mokpo").geoname_id, city("목포시").geoname_id);
        assert_eq!(city("안동").name, "Andong");
        // Only a si division in GeoNames, no populated-place row.
        assert_eq!(city("용인").name, "Yongin");
        assert_eq!(city("강남구").country_code, "KR");
        // Two Gwangju: the metropolitan city wins unless qualified.
        let metro = city("광주");
        assert!((metro.latitude - 35.1595).abs() < 1e-9);
        let gyeonggi = city("광주, 경기");
        assert!(
            (gyeonggi.latitude - 37.41).abs() < 0.01,
            "{}",
            gyeonggi.latitude
        );
        assert_eq!(gyeonggi.region, "Gyeonggi-do");
        assert_eq!(city("Gwangju, Gyeonggi-do").geoname_id, gyeonggi.geoname_id);
        assert_eq!(city("gwangju, gyeonggi").geoname_id, gyeonggi.geoname_id);
    }

    #[test]
    fn world_names_and_qualifiers() {
        assert_eq!(city("뉴욕").name, "New York");
        assert_eq!(city("도쿄").name, "Tokyo");
        assert_eq!(city("Paris").country_code, "FR");
        assert_eq!(city("Paris, US").country_code, "US");
        assert_eq!(city("Paris, 미국").country_code, "US");
        assert_eq!(city("São Paulo").country_code, "BR");
        assert_eq!(city("Zürich").country_code, "CH");
        assert_eq!(city("Reykjavik").country_code, "IS");
        assert_eq!(city("Lagos").country_code, "NG");
        let springfield = city("Springfield, IL");
        assert_eq!(
            (springfield.country_code, springfield.region),
            ("US", "Illinois")
        );
        // The same &'static is handed out for the same row.
        assert!(std::ptr::eq(city("Seoul"), city("서울")));
    }

    #[test]
    fn partial_names_fail_with_suggestions() {
        // A real city, not a fragment of New York.
        assert_eq!(city("york").country_code, "GB");
        let err = resolve_city("New Yor").unwrap_err();
        assert_eq!(err.suggestions.first().map(|c| c.name), Some("New York"));
        let err = resolve_city("Seou").unwrap_err();
        assert_eq!(err.suggestions.first().map(|c| c.name), Some("Seoul"));
        assert!(
            err.to_string().contains("Did you mean: Seoul (KR, Seoul)"),
            "{err}"
        );
        assert!(resolve_city("Paris, Japan").is_err());
        assert!(resolve_city("").is_err());
        assert!(resolve_city("zzzzzz").unwrap_err().suggestions.is_empty());
    }

    #[test]
    fn timezone_from_coordinates() {
        let (tz, _) = timezone_for_coordinates(48.85, 2.35);
        assert_eq!(tz, "Europe/Paris");
        let (tz, _) = timezone_for_coordinates(34.81, 126.39);
        assert_eq!(tz, "Asia/Seoul");
        let (tz, _) = timezone_for_coordinates(40.0, -105.0);
        assert_eq!(tz, "America/Denver");
        // Mid-Pacific, far from any city: nautical zone.
        let (tz, src) = timezone_for_coordinates(0.0, -140.0);
        assert_eq!(
            (tz.as_str(), src),
            ("Etc/GMT+9", TimezoneSource::NauticalZone)
        );
        assert!("Etc/GMT+9".parse::<eon_tz::Tz>().is_ok());
        assert!("Etc/GMT-12".parse::<eon_tz::Tz>().is_ok());
    }

    #[test]
    fn nearest_city_kdtree_matches_brute_force() {
        let probes = [
            (37.5665, 126.9780),
            (48.8566, 2.3522),
            (0.0, -140.0),
            (0.0, 179.99),
            (0.0, -179.99),
            (89.5, 10.0),
            (-89.5, -120.0),
            (-33.8688, 151.2093),
            (40.7128, -74.0060),
            (51.5074, -0.1278),
        ];
        for (lat, lon) in probes {
            let (kd_city, kd_dist) = nearest_city(lat, lon).unwrap();
            let (bf_dist, bf_row) = all_rows()
                .map(|r| (distance_km(lat, lon, r.lat, r.lon), r))
                .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.id.cmp(&b.1.id)))
                .unwrap();
            assert_eq!(
                kd_city.geoname_id, bf_row.id,
                "mismatch at ({lat}, {lon}): kd={} ({kd_dist:.6}) vs bf={} ({bf_dist:.6})",
                kd_city.geoname_id, bf_row.id
            );
            assert!((kd_dist - bf_dist).abs() < 1e-9);
        }
    }
}
