// Taiwan Water Hub — unified water-resources GIS / 台灣統一水資源 GIS 圖台
// Creator: HHHuang. License: MIT.
//
// Sixteen categories: reservoir storage, water rights, river level,
// groundwater, subsurface flow, effluent, reclaimed water, desalination,
// sewer (public wastewater treatment plants), plus the v1.3.0 water-use
// group: industrial water, domestic water, tap water, desalination
// plants (operation), river flow stations, tap-water plants,
// plus live cameras (v1.9.0, official links only).
// Live keyless sources probed 2026-12-27 (curl):
//   - WRA open data reservoir status + daily operations (opendata.wra.gov.tw
//     api/v2) HTTP 200; ArcGIS GIC_WMS layer 86 reservoir points HTTP 200.
//   - WRA open data central-authority water rights (monthly snapshot,
//     aggregate only, no holder personal data) HTTP 200.
//   - WRA IoW river stations (1712) and groundwater stations (782)
//     HTTP 200 keyless; IoW uswg HTTP 401 (auth required).
//   - MOENV open data requires an API key (invalid-key message probed).
//   - v1.1.0 (2026-12-27): wastewater discharge sensors via NCHC CKAN
//     wra04 resource -> STA SensorThings (sta.colife.org.tw) keyless
//     HTTP 200, 17 stations with coordinates/latest m3; the CKAN URL
//     filter authority_type=營建署 returns 0 (renamed 國土管理署).
//     Desalination annual snapshot (data.gov.tw 139023 via Twinkle Hub
//     catalogue -> WRA opendata JSON) keyless HTTP 200, latest year
//     2025, 25 plants, designed capacity, NO coordinates in dataset
//     (list/search only, never fabricated points). WRA open-data
//     landing https://www.wra.gov.tw/cl.aspx?n=4027 links
//     opendata.wra.gov.tw + data.gov.tw (probed HTTP 200).
//   - v1.2.0 (2026-12-27): NLMA sewer cloud scloud.nlma.gov.tw/web
//     (public wastewater treatment plant smart-management platform)
//     probed live keyless/no-login: GET /api/StatisticsWeb (latest
//     month: 85 plants, 368 x10k t/day treated, 429 x10k receiver
//     households, ROC 115/11), list_nos monthly series, list_ghgi
//     GHG inventory, POST SewageInfoWeb/list (85 plants city/name/
//     guide) and detail (address, lon/lat, design CMD, process).
//     The public pages set a CSRF cookie (epoch millis) mirrored in
//     X-CSRFToken; login/reCAPTCHA is only for member functions and
//     is never used. Plant detail coordinates/CMD are a dated
//     snapshot (85 detail calls once, not per request); the roster
//     and national statistics are fetched live with cache. County
//     sewer coverage rate is NOT in the public API (national receiver
//     households only): shown cannot-judge, never derived.
//   - v1.3.0 (2026-12-27): water-use group. Reference page
//     maoredman.github.io/water_alliance_data_platform (data_resource_use)
//     old data.wra.gov.tw JSON links probed HTTP 000 (host dead); modern
//     equivalents traced via data.gov.tw metadata (keyless, HTTP 200):
//     industrial source 58691 (latest approved ROC109=2020, 5 regions;
//     58692 county/area payload returned identical to 58691 upstream,
//     county breakdown cannot judge), domestic 58694 (latest approved
//     2020, 22 rows, 2 duplicated county codes upstream), tap-water
//     domestic 8316 (2025, 22 counties; DD019 coverage has no keyless
//     dataset found = cannot judge), desalination plant operation
//     62990 (2025, 26 plants, actual production, no coordinates),
//     river-flow station registry 22223 (188 rows, 100 existing,
//     TWD97 coords + English names; no keyless realtime flow found:
//     IoW flow/riverflow/discharge endpoints return HTML, river
//     measurements are water level only, so flow = cannot judge),
//     Taiwan Water Corp plant list 36602 supp7.csv (487 plants, TWD97)
//     + realtime plant quality openapi (48 plants, pH/turbidity/
//     residual chlorine, no timestamp; ADTS.json probed HTTP 502).
//     District English names: Chunghwa Post county/town table
//     (data.gov.tw 5949, 371 rows) embedded as towns_en.json.
//   - v1.4.0: OGC API - Features landing/conformance/collections/items
//     (GeoJSON), WFS 2.0 GetCapabilities/DescribeFeatureType/GetFeature
//     (GeoJSON + GML), WMS 1.3 GetCapabilities/GetMap (SVG/BMP point
//     rendering)/GetFeatureInfo. Layers = the categories (sixteen since v1.9.0);
//     cannot-judge categories publish empty collections, never faked.
//   - v1.5.0: time series /api/timeseries (+ .csv) and chart UI.
//     Reservoir hourly status (24 timestamps probed), STA effluent
//     observation history, NLMA sewer monthly + GHG annual, and
//     multi-year annual series (industrial/domestic/tap/desal).
//     River/groundwater IoW feeds expose only the latest measurement
//     keyless, so their history is cannot-judge, never interpolated.
//   - v1.6.0: drought/flood indicator dashboard /api/indicators.
//     Reservoir storage-rate reference bands (unofficial, labelled),
//     lowest reservoirs, 24h mean change, data completeness, effluent
//     staleness.
//   - v1.7.0: SPI-1/3/6 from Open-Meteo ERA5 archive daily
//     precipitation_sum (keyless, probed 2026-12-27): five
//     representative points (Taipei/Taichung/Tainan/Kaohsiung/
//     Hualien), 1991-2020 same-window baseline, gamma fit (Thom
//     approximation to MLE, zero-rain probability mixed in) ->
//     standard-normal SPI for the latest complete months. ERA5 is
//     reanalysis, not CWA official observation, and SPI here is not
//     an official drought warning. Flood: WRA warning-level dataset
//     (opendata.wra.gov.tw 39ad439a, 200 stations, keyless) matched
//     to IoW river stations by normalised name + basin/river
//     disambiguation (same-name stations in other basins are
//     ambiguous = cannot judge, never an alert); level1/2/3/none
//     from the latest plausible non-forecast measurement; unmatched,
//     ambiguous, missing/implausible or >24h-stale = cannot judge,
//     never "safe". English-mode CJK scan fixes (title, district,
//     timeseries names, ROC month labels).
//   - v1.8.0: WRA official water pages /api/wra-water (probed live
//     2026-12-27, keyless): reservoir hydrographs for Xinshan/Feitsui/
//     Shihmen/Baoshan/Baoshan II (+combined storage) from
//     www.wra.gov.tw/main_data/*His.json + *Avg*His.json (365 daily
//     points: this year, last year, five-year average; level m,
//     storage converted 10k m3 -> million m3; isFake flags kept and
//     latest non-fake reported separately); drought early-warning
//     page (published ROC date + official map image; per-region
//     lights exist only in the image, so structured regional status
//     is cannot_judge, never OCR-guessed); river warning page via
//     getRiverCity/getRiverBasin fragments by county (station,
//     current level, level1/2/3 thresholds; fragment has no
//     timestamp); latest-water index page official subpage links.
//   - v1.9.0: live cameras. tw.live/wra (WRA disaster-prevention live
//     imagery: rivers, sluice gates, detention ponds) and tw.live
//     probed HTTP 200 on 2026-12-27. No structured camera points,
//     coordinates or stream URLs are ingested: the category is
//     cannot_judge with count 0 (not a camera count) and only the
//     official entry links are published (/api/live-cameras + panel).
//   - Subsurface flow / reclaimed water: no keyless feed found, shown
//     as "cannot judge" with official entry links — never fabricated,
//     never marked safe/normal/compliant.
//   - Unified collector (tw-collector/1, src/collector.rs): every
//     point/source carries evidence (observed/satellite/model/
//     registry/statistics/cannot_judge), datum, unit_meta and
//     quality fields; GET /api/collector publishes the schema +
//     declared source catalog. Satellite has no integrated source
//     yet and is declared cannot_judge, never fabricated.
// Upstream fetch uses the system curl subprocess (WAF blocks some TLS
// fingerprints); cache 600s with stale fallback. Binds 127.0.0.1:8936
// by default, systemd socket activation (fd 3), IDLE_TIMEOUT_SECS idle
// exit, BIND_ADDR/PORT overrides, graceful exit(1) on bind failure.

#[cfg(feature = "mimalloc")]
service_core::define_global_allocator!();

use taiwan_water_hub::{scenario, telemetry};

mod ai_feature;
mod ai_status;
mod collector;
mod drought;
mod geo_formats;
mod pmtiles;
mod source_catalog;

use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{Html, IntoResponse, Json, Response},
    routing::{get, post},
    Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const INDEX: &str = include_str!("index.html");
const RES_STATUS: &str = "https://opendata.wra.gov.tw/api/v2/2be9044c-6e44-4856-aad5-dd108c2e6679?format=JSON";
const RES_OPS: &str = "https://opendata.wra.gov.tw/api/v2/51023e88-4c76-4dbc-bbb9-470da690d539?format=JSON&size=1000";
const RES_POINTS: &str = "https://maps.wra.gov.tw/arcgis/rest/services/WMS/GIC_WMS/MapServer/86/query?where=1%3D1&outFields=RES_NAME,COMPARE_ID,COUNTY,TOWN_NA,ORG_MNG,ENG_NAME&returnGeometry=true&outSR=4326&f=geojson";
const WATER_RIGHTS: &str = "https://opendata.wra.gov.tw/api/v2/03be73eb-5da8-45d4-87d9-4e78d476a843?format=JSON&size=100000";
const IOW_RIVER: &str = "https://iot.wra.gov.tw/river/stations";
const IOW_GW: &str = "https://iot.wra.gov.tw/groundwaterlevel/stations";
// STA SensorThings wastewater discharge sensors (NCHC CKAN wra04 resource
// 87a52ef4; authority renamed 營建署 -> 國土管理署, original filter = 0 rows)
const STA_EFFLUENT: &str = "https://sta.colife.org.tw/STA_WaterResource_v2/v1.0/Datastreams?$expand=Thing,Thing/Locations,Observations($orderby=phenomenonTime%20desc;$top=1)&$filter=Thing/properties/authority_type%20eq%20%27%E5%9C%8B%E5%9C%9F%E7%AE%A1%E7%90%86%E7%BD%B2%27%20and%20substringof(%27Datastream_Category_type=%E6%B1%A1%E6%B0%B4%E6%94%BE%E6%B0%B4%E9%87%8F%E6%84%9F%E6%B8%AC%E5%99%A8%27,description)&$count=true&$top=100";
// Desalination plants annual snapshot (data.gov.tw 139023 / Twinkle Hub
// tw/139023 catalogue -> WRA opendata JSON; no coordinates in dataset)
const DESAL: &str = "https://opendata.wra.gov.tw/api/v2/b3c70ebc-53b6-495e-8df2-540316cb3bac?format=JSON&size=100000";
const SEWER_STATS: &str = "https://scloud.nlma.gov.tw/api/StatisticsWeb";
const SEWER_NOS: &str = "https://scloud.nlma.gov.tw/api/StatisticsWeb/list_nos";
const SEWER_GHGI: &str = "https://scloud.nlma.gov.tw/api/StatisticsWeb/list_ghgi?year=";
const SEWER_LIST: &str = "https://scloud.nlma.gov.tw/api/SewageInfoWeb/list";
const SEWER_SNAPSHOT: &str = include_str!("sewer_snapshot.json");
const SEWER_SNAPSHOT_DATE: &str = "2026-12-27";
const INDUSTRIAL: &str = "https://opendata.wra.gov.tw/api/v2/e197b9f7-240b-44b6-bcf3-60997f966147?format=JSON&size=100000";
const DOMESTIC: &str = "https://opendata.wra.gov.tw/api/v2/a6f34dee-05f3-48e9-9fb1-94c688609018?format=JSON&size=100000";
const TAP_WATER: &str = "https://opendata.wra.gov.tw/api/v2/76249361-736b-449d-9d96-2c74b5013b93?format=JSON&size=100000";
const DESAL_PLANT: &str = "https://opendata.wra.gov.tw/api/v2/0e62d2e9-e2d0-4c7d-a178-2d6a03e4ae1c?format=JSON&size=100000";
const RIVER_FLOW: &str = "https://opendata.wra.gov.tw/api/v2/9332bd66-0213-4380-a5d5-a43e7be49255?format=JSON&size=100000";
const TAP_PLANT_CSV: &str = "https://www.water.gov.tw/opendata/supp7.csv";
const TAP_PLANT_RT: &str = "https://www.water.gov.tw/openapi/water-quality/realtime-plant";
const TOWNS_EN: &str = include_str!("towns_en.json");
// WRA river warning levels (200 stations, keyless JSON, probed v1.7.0)
const WRA_HYDROGRAPH_PAGE: &str = "https://www.wra.gov.tw/wranb/wranb/chart_zh.html";
const WRA_EARLY_WARNING: &str = "https://www.wra.gov.tw/EarlyWarning.aspx?n=18804&sms=9114";
const WRA_RIVER_WARNING: &str = "https://www.wra.gov.tw/RiverWarning.aspx?n=46048";
const WRA_LATEST_WATER: &str = "https://www.wra.gov.tw/cl.aspx?n=46044";
const TW_LIVE_WRA: &str = "https://tw.live/wra/";
const TW_LIVE: &str = "https://tw.live/";
const FLOOD_THRESHOLDS: &str = "https://opendata.wra.gov.tw/api/v2/39ad439a-f7aa-4fd4-b1a7-e4622852cc69?format=JSON&size=1000";
/// SPI representative points: (id, zh, en, region zh, region en, lat, lon)
const SPI_POINTS: &[(&str, &str, &str, &str, &str, f64, f64)] = &[
    ("taipei", "台北", "Taipei", "北部", "North", 25.04, 121.56),
    ("taichung", "台中", "Taichung", "中部", "Central", 24.14, 120.68),
    ("tainan", "台南", "Tainan", "南部", "South", 23.00, 120.21),
    ("kaohsiung", "高雄", "Kaohsiung", "南部", "South", 22.62, 120.31),
    ("hualien", "花蓮", "Hualien", "東部", "East", 23.99, 121.60),
];
/// Canonical category order (stats / All interleaving / UI).
const CATEGORIES: &[&str] = &["reservoir","water_rights","river","groundwater",
    "subsurface","effluent","reclaimed","desalination","sewer",
    "industrial_water","domestic_water","tap_water","desalination_plant",
    "river_flow","tap_plant","live_camera"];
const CACHE_TTL_SECS: u64 = 600;

fn now_epoch() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

/// (county zh, en, approx centre lat, lon) — water-rights aggregate marker
/// only, never a withdrawal location.
const COUNTIES: &[(&str, &str, f64, f64)] = &[
    ("基隆市","Keelung",25.128,121.742),("臺北市","Taipei",25.038,121.564),
    ("新北市","New Taipei",25.012,121.465),("桃園市","Taoyuan",24.993,121.301),
    ("新竹市","Hsinchu City",24.804,120.971),("新竹縣","Hsinchu County",24.839,121.012),
    ("苗栗縣","Miaoli",24.560,120.821),("臺中市","Taichung",24.138,120.687),
    ("彰化縣","Changhua",24.078,120.540),("南投縣","Nantou",23.961,120.972),
    ("雲林縣","Yunlin",23.709,120.431),("嘉義市","Chiayi City",23.480,120.449),
    ("嘉義縣","Chiayi County",23.452,120.255),("臺南市","Tainan",22.999,120.227),
    ("高雄市","Kaohsiung",22.620,120.312),("屏東縣","Pingtung",22.676,120.493),
    ("宜蘭縣","Yilan",24.702,121.738),("花蓮縣","Hualien",23.987,121.601),
    ("臺東縣","Taitung",22.758,121.144),("澎湖縣","Penghu",23.571,119.579),
    ("金門縣","Kinmen",24.432,118.318),("連江縣","Lienchiang",26.160,119.951),
];

fn norm_county(s: &str) -> String {
    let mut t = s.trim().replace("臺灣省", "").replace("福建省", "").replace('台', "臺");
    // pre-upgrade county names still present in some upstream feeds
    t = match t.as_str() {
        "桃園縣" => "桃園市".into(), "臺北縣" => "新北市".into(),
        "臺中縣" => "臺中市".into(), "臺南縣" => "臺南市".into(),
        "高雄縣" => "高雄市".into(), _ => t,
    };
    if t.is_empty() { t = "未知".into(); }
    t
}
fn county_en(county: &str) -> &'static str {
    if county == "未知" { return "Unknown"; }
    COUNTIES.iter().find(|c| c.0 == county).map(|c| c.1).unwrap_or("")
}
fn county_centre(county: &str) -> Option<(f64, f64)> {
    COUNTIES.iter().find(|c| c.0 == county).map(|c| (c.2, c.3))
}
/// District English name from the Chunghwa Post table (data.gov.tw
/// 5949). Tries the exact county+district key, then upgraded-city
/// suffix variants (鎮/鄉/市 -> 區). Empty when unknown (proper noun
/// then stays in zh; never guessed).
fn district_en(county: &str, district: &str) -> String {
    use std::sync::OnceLock;
    static MAP: OnceLock<HashMap<String, String>> = OnceLock::new();
    let map = MAP.get_or_init(|| serde_json::from_str(TOWNS_EN).unwrap_or_default());
    let district = district.trim();
    if district.is_empty() { return String::new(); }
    if district == county { return county_en(county).to_string(); }
    // Muzha is a sub-area of Wenshan Dist., absent from the town table.
    if district == "木柵區" { return "Muzha Dist.".into(); }
    let district = &district.replace('台', "臺");
    if let Some(v) = map.get(&format!("{county}{district}")) { return v.clone(); }
    for suf in ["鎮", "鄉", "市"] {
        if let Some(stem) = district.strip_suffix(suf) {
            if let Some(v) = map.get(&format!("{county}{stem}區")) { return v.clone(); }
        }
    }
    String::new()
}
fn unit_en(unit: &str) -> String {
    match unit {
        "件" => "cases".into(),
        "萬m³" => "10k m3".into(),
        "萬m³/年" => "10k m3/year".into(),
        "百萬m³" => "million m3".into(),
        "公升/人/日" => "L/person/day".into(),
        u if u.is_ascii() => u.into(),
        _ => String::new(),
    }
}
/// TWD97 (TM2, lon0=121E, k0=0.9999, dx=250000, GRS80) -> WGS84 lat/lon.
fn twd97_to_latlon(x: f64, y: f64) -> (f64, f64) {
    let (a, f, k0, dx): (f64, f64, f64, f64) = (6378137.0, 1.0 / 298.257222101, 0.9999, 250000.0);
    let lon0 = 121.0f64.to_radians();
    let e2 = f * (2.0 - f);
    let ep2 = e2 / (1.0 - e2);
    let m = y / k0;
    let mu = m / (a * (1.0 - e2 / 4.0 - 3.0 * e2.powi(2) / 64.0 - 5.0 * e2.powi(3) / 256.0));
    let e1 = (1.0 - (1.0 - e2).sqrt()) / (1.0 + (1.0 - e2).sqrt());
    let fp = mu + (3.0 * e1 / 2.0 - 27.0 * e1.powi(3) / 32.0) * (2.0 * mu).sin()
        + (21.0 * e1.powi(2) / 16.0 - 55.0 * e1.powi(4) / 32.0) * (4.0 * mu).sin()
        + (151.0 * e1.powi(3) / 96.0) * (6.0 * mu).sin()
        + (1097.0 * e1.powi(4) / 512.0) * (8.0 * mu).sin();
    let (sinfp, cosfp, tanfp) = (fp.sin(), fp.cos(), fp.tan());
    let c1 = ep2 * cosfp.powi(2);
    let t1 = tanfp.powi(2);
    let n1 = a / (1.0 - e2 * sinfp.powi(2)).sqrt();
    let r1 = a * (1.0 - e2) / (1.0 - e2 * sinfp.powi(2)).powf(1.5);
    let d = (x - dx) / (n1 * k0);
    let lat = fp - (n1 * tanfp / r1) * (d.powi(2) / 2.0
        - (5.0 + 3.0 * t1 + 10.0 * c1 - 4.0 * c1.powi(2) - 9.0 * ep2) * d.powi(4) / 24.0
        + (61.0 + 90.0 * t1 + 298.0 * c1 + 45.0 * t1.powi(2) - 252.0 * ep2
            - 3.0 * c1.powi(2)) * d.powi(6) / 720.0);
    let lon = lon0 + (d - (1.0 + 2.0 * t1 + c1) * d.powi(3) / 6.0
        + (5.0 - 2.0 * c1 + 28.0 * t1 - 8.0 * c1.powi(2) + 8.0 * ep2
            + 24.0 * t1.powi(2)) * d.powi(5) / 120.0) / cosfp;
    (lat.to_degrees(), lon.to_degrees())
}
fn fnum(v: &Value) -> Option<f64> {
    v.as_f64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok()))
}

#[derive(Clone)]
struct App {
    cache: Arc<Mutex<HashMap<String, (Instant, String)>>>,
    built: Arc<Mutex<Option<(Instant, Vec<Value>, Vec<Value>)>>>,
    /// SPI result cache (24h): avoids refetching 1991-2026 daily
    /// ERA5 series (5 points) on every indicators request.
    spi_cache: Arc<Mutex<Option<(Instant, Value)>>>,
    last_activity: Arc<Mutex<Instant>>,
    ai_enabled: Arc<AtomicBool>,
}

async fn curl_text(url: &str) -> Result<String, String> {
    // Upstream WAF occasionally returns an empty body under parallel
    // fetch (probed 2026-12-27): retry twice before giving up.
    let mut last_err = String::new();
    for attempt in 0..3 {
        if attempt > 0 { tokio::time::sleep(Duration::from_secs(1)).await; }
        let out = tokio::process::Command::new("curl")
            .args(["-sS", "-m", "30", "-A", "taiwan-water-hub/1.3 (open source; contact via GitHub)", url])
            .output().await.map_err(|e| format!("curl spawn failed: {e}"))?;
        if out.stdout.is_empty() {
            last_err = format!("upstream empty response (curl exit {:?})", out.status.code());
            continue;
        }
        let body = String::from_utf8(out.stdout)
            .map_err(|e| format!("upstream not utf8: {e}"))?;
        // WAF sometimes returns a non-JSON body with HTTP 200 for JSON
        // endpoints (probed 2026-12-27, tap-water dataset): retry
        // instead of caching/parsing it as zero rows.
        let expects_array = url.contains("format=JSON") || url.contains("iot.wra.gov.tw")
            || url.contains("openapi");
        let expects_json = expects_array || url.contains("sta.colife.org.tw")
            || url.contains("archive-api.open-meteo.com");
        let trimmed = body.trim_start();
        if expects_array && !trimmed.starts_with('[') {
            last_err = "upstream returned non-array body for a JSON array endpoint".into();
            continue;
        }
        if expects_json && !trimmed.starts_with('[') && !trimmed.starts_with('{') {
            last_err = "upstream returned non-JSON body for a JSON endpoint".into();
            continue;
        }
        return Ok(body);
    }
    Err(last_err)
}

/// Returns (body, stale, age_secs).
async fn fetch_cached(app: &App, url: &str) -> Result<(String, bool, u64), String> {
    {
        let c = app.cache.lock().unwrap();
        if let Some((t, body)) = c.get(url) {
            let age = t.elapsed().as_secs();
            if age < CACHE_TTL_SECS { return Ok((body.clone(), false, age)); }
        }
    }
    match curl_text(url).await {
        Ok(body) => {
            app.cache.lock().unwrap().insert(url.to_string(), (Instant::now(), body.clone()));
            Ok((body, false, 0))
        }
        Err(e) => {
            let c = app.cache.lock().unwrap();
            if let Some((t, body)) = c.get(url) {
                return Ok((body.clone(), true, t.elapsed().as_secs()));
            }
            Err(e)
        }
    }
}

/// NLMA sewer-cloud public API: the public web pages set a CSRF cookie
/// (epoch millis) and mirror it in X-CSRFToken (webApi-custom.js).
/// No login, no reCAPTCHA (member-only), no key.
async fn curl_sewer(url: &str, form: Option<&str>) -> Result<String, String> {
    let tok = (now_epoch() * 1000).to_string();
    let mut cmd = tokio::process::Command::new("curl");
    cmd.args(["-sS", "-m", "40",
        "-A", "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 Chrome/120 Safari/537.36",
        "-H", "Referer: https://scloud.nlma.gov.tw/web/Intro/Info",
        "-H", &format!("X-CSRFToken: {tok}"),
        "-H", &format!("Cookie: __RequestVerificationToken={tok}"),
        "-H", "X-Requested-With: XMLHttpRequest"]);
    if let Some(body) = form { cmd.args(["-X", "POST", "--data", body]); }
    let out = cmd.arg(url).output().await
        .map_err(|e| format!("curl spawn failed: {e}"))?;
    if out.stdout.is_empty() {
        return Err(format!("upstream empty response (curl exit {:?})", out.status.code()));
    }
    String::from_utf8(out.stdout).map_err(|e| format!("upstream not utf8: {e}"))
}

async fn fetch_cached_sewer(app: &App, url: &str, form: Option<&str>)
    -> Result<(String, bool, u64), String> {
    let key = format!("sewer:{url}:{}", form.unwrap_or(""));
    {
        let c = app.cache.lock().unwrap();
        if let Some((t, body)) = c.get(&key) {
            let age = t.elapsed().as_secs();
            if age < CACHE_TTL_SECS { return Ok((body.clone(), false, age)); }
        }
    }
    match curl_sewer(url, form).await {
        Ok(body) => {
            app.cache.lock().unwrap().insert(key, (Instant::now(), body.clone()));
            Ok((body, false, 0))
        }
        Err(e) => {
            let c = app.cache.lock().unwrap();
            if let Some((t, body)) = c.get(&key) {
                return Ok((body.clone(), true, t.elapsed().as_secs()));
            }
            Err(e)
        }
    }
}

fn point(id: &str, cat: &str, name: &str, county: &str, district_in: &str,
         lat: Option<f64>, lon: Option<f64>, value: Option<f64>, unit: &str,
         detail: String, observed: &str, source: &str) -> Value {
    let district = district_in.trim();
    let mut p = json!({"id":id,"category":cat,"name":name,"county":county,"district":district,
        "lat":lat,"lon":lon,"value":value,"unit":unit,
        "status": if value.is_some() {"ok"} else {"cannot_judge"},
        "detail":detail,"observed_at":observed,"source":source,
        "name_en":"","county_en":county_en(county),
        "district_en":district_en(county, district),
        "detail_en":"","source_en":"","unit_en":unit_en(unit)});
    collector::annotate_point(&mut p);
    p
}
/// Attach English fields. name_en stays empty for proper nouns
/// (plant/station names), which the UI then shows as-is in EN mode.
fn en(mut p: Value, name_en: &str, detail_en: String, source_en: &str) -> Value {
    p["name_en"] = json!(name_en);
    p["detail_en"] = json!(detail_en);
    p["source_en"] = json!(source_en);
    p
}

/// Parse STA SensorThings wastewater-discharge Datastreams into points.
/// County/district are not provided by the feed: left empty, never guessed.
fn parse_effluent(body: &str) -> Vec<Value> {
    let mut out = Vec::new();
    let Ok(v) = serde_json::from_str::<Value>(body) else { return out };
    let Some(rows) = v["value"].as_array() else { return out };
    for r in rows {
        let props = &r["Thing"]["properties"];
        let name = props["stationName"].as_str().unwrap_or("");
        if name.is_empty() { continue; }
        let coords = &r["observedArea"]["coordinates"];
        let (lon, lat) = (coords[0].as_f64(), coords[1].as_f64());
        let obs = r["Observations"].as_array().and_then(|a| a.first());
        let val = obs.and_then(|o| fnum(&o["result"]));
        let when = obs.and_then(|o| o["phenomenonTime"].as_str()).unwrap_or("");
        let unit = r["unitOfMeasurement"]["symbol"].as_str().unwrap_or("m3");
        out.push(en(point(
            &format!("eff-{}", r["@iot.id"].as_i64().unwrap_or(0)),
            "effluent", name, "", "", lat, lon, val, unit,
            format!("污水放水量感測器最新值（量測時間見 observed_at，部分測站較舊）；{} {}；縣市/區未提供，不推測；放水量不等於放流水水質合格",
                props["authority_type"].as_str().unwrap_or(""),
                props["authority"].as_str().unwrap_or("")),
            when,
            "國網中心 CKAN wra04 污水放水量感測器 / STA 水資源物聯網（國土管理署）"), "",
            "Latest wastewater-discharge sensor value (see observed_at; some stations are older); authority names are proper nouns shown in zh mode; county/district not provided, not guessed; discharge volume is not effluent-quality compliance".into(),
            "NCHC CKAN wra04 wastewater-discharge sensors / STA SensorThings (NLMA)"));
    }
    out
}

/// Parse desalination annual snapshot: latest year only. The dataset has
/// no coordinates and no stated capacity unit: lat/lon stay null (list /
/// search only, no fabricated map point) and the unit is not asserted.
fn parse_desal(body: &str) -> (Vec<Value>, String) {
    let mut out = Vec::new();
    let Ok(Value::Array(rows)) = serde_json::from_str::<Value>(body) else {
        return (out, String::new());
    };
    let latest = rows.iter().filter_map(|r| r["year"].as_str()).max().unwrap_or("").to_string();
    for r in &rows {
        if r["year"].as_str() != Some(latest.as_str()) { continue; }
        let name = r["productionplant"].as_str().unwrap_or("");
        if name.is_empty() { continue; }
        out.push(en(point(
            &format!("desal-{latest}-{name}"), "desalination", name, "", "",
            None, None, fnum(&r["designedcapacity"]), "",
            format!("設計出水量（資料集未標單位；部分廠名標示 CMD 且數值一致）；{}年報，非即時產水；技術 {}；營運 {}；完工 {}；用水標的 {}；備註 {}；無座標欄位，無法上圖，僅清單搜尋",
                latest,
                r["seawaterdesalinationtechnology"].as_str().unwrap_or(""),
                r["operationandmanagementunit"].as_str().unwrap_or(""),
                r["completionyear"].as_str().unwrap_or(""),
                r["waterconsumption"].as_str().unwrap_or(""),
                r["remarks"].as_str().unwrap_or("")),
            &latest,
            "水利署開放資料 現有海水淡化廠概況（data.gov.tw 139023 年報）"), "",
            format!("Designed capacity (unit not stated in the dataset; some plant names state CMD with matching values); {latest} annual report, not realtime production; technology/operator/completion/purpose/remarks are proper nouns shown in zh mode; no coordinate field, cannot be mapped, list/search only"),
            "WRA open data: existing desalination plants (data.gov.tw 139023, annual)"));
    }
    (out, latest)
}

fn fmt_num(v: &Value) -> String {
    match v.as_f64() {
        Some(f) if f.fract() == 0.0 => format!("{}", f as i64),
        Some(f) => format!("{f}"),
        None => v.to_string(),
    }
}
fn snum(v: &Value) -> Option<f64> {
    v.as_f64().or_else(|| v.as_str().and_then(|s| s.trim().replace(',', "").parse().ok()))
}

/// National sewer statistics (StatisticsWeb): values are strings in
/// 10k units as labelled by the official page; keep units explicit.
fn parse_sewer_stats(body: &str) -> Option<Value> {
    let v: Value = serde_json::from_str(body).ok()?;
    if v["STASewageCount"].is_null() { return None; }
    Some(json!({
        "roc_year": v["Year"], "month": v["Month"],
        "plant_count": snum(&v["STASewageCount"]),
        "treated_10k_t_per_day": snum(&v["STATotalTreatedVolume"]),
        "receiver_10k_households": snum(&v["STAReceiver"]),
        "power_10k_kwh_per_month": snum(&v["STAPowerUse"]),
        "bod_t_per_month": snum(&v["STABOD"]),
        "cod_t_per_month": snum(&v["STACOD"]),
        "ss_t_per_month": snum(&v["STASS"]),
        "tan_t_per_month": snum(&v["STATAN"]),
        "ghg_roc_year": v["GHGIYear"],
        "ghg_10k_tco2e_per_year": snum(&v["STATotalEmissions"]),
        "ghg_kgco2e_per_m3": snum(&v["STACEtWwt"]),
    }))
}

/// Sewer plant points: live roster (SewageInfoWeb/list) joined by name
/// to the dated detail snapshot (coordinates/design CMD/process).
/// Without a live roster the snapshot roster is used and labelled.
/// A plant missing from the snapshot gets no coordinates (never
/// fabricated) and cannot-judge status if it has no design CMD.
fn parse_sewer(list_body: Option<&str>) -> (Vec<Value>, bool) {
    let snap: Vec<Value> = serde_json::from_str(SEWER_SNAPSHOT).unwrap_or_default();
    let by_name: HashMap<&str, &Value> = snap.iter()
        .filter_map(|r| r["name"].as_str().map(|n| (n, r))).collect();
    let mut roster: Vec<(String, String, bool)> = Vec::new();
    let mut live = false;
    if let Some(b) = list_body {
        if let Ok(v) = serde_json::from_str::<Value>(b) {
            if let Some(rows) = v["data"].as_array() {
                for r in rows {
                    if let (Some(c), Some(n)) = (r[0].as_str(), r[1].as_str()) {
                        roster.push((c.into(), n.into(), r[2].as_str() == Some("True")));
                    }
                }
                live = !roster.is_empty();
            }
        }
    }
    if roster.is_empty() {
        roster = snap.iter().filter_map(|r| Some((
            r["county"].as_str()?.into(), r["name"].as_str()?.into(),
            r["guide"].as_bool().unwrap_or(false)))).collect();
    }
    let mut out = Vec::new();
    for (county, name, guide) in &roster {
        let d = by_name.get(name.as_str());
        let get = |k: &str| d.and_then(|r| r[k].as_str()).unwrap_or("");
        let cmd = d.and_then(|r| snum(&r["cmd"]));
        // one official detail (Hemei) swaps lat/lon fields; normalize
        let (mut lat, mut lon) = (d.and_then(|r| snum(&r["lat"])),
                                  d.and_then(|r| snum(&r["lon"])));
        let swapped = matches!((lat, lon), (Some(a), Some(b)) if a > 90.0 && b < 90.0);
        if swapped { std::mem::swap(&mut lat, &mut lon); }
        out.push(en(point(
            &format!("sewer-{}", d.and_then(|r| r["id"].as_str()).unwrap_or(name)),
            "sewer", name, &norm_county(county), get("district"),
            lat, lon,
            cmd, "CMD",
            format!("公共污水處理廠；地址 {}；生物處理程序 {}；環境教育導覽 {}；值為（全期）設計平均水量 CMD，非實際處理量/放流水質；座標與設計值為 {} 快照，清單與全國統計即時取得；縣市普及率官方公開 API 未提供，無法判讀",
                if get("address").is_empty() { "未提供" } else { get("address") },
                if get("process").is_empty() { "未提供" } else { get("process") },
                if *guide { "有" } else { "無/未標示" },
                SEWER_SNAPSHOT_DATE) + if swapped { "；官方經緯度欄位互換，已正規化" } else { "" },
            SEWER_SNAPSHOT_DATE,
            "國土管理署公共污水處理廠智慧管理雲平台 scloud.nlma.gov.tw"), "",
            format!("Public wastewater treatment plant; value is the (full build-out) design average flow in CMD, not actual flow or effluent quality; coordinates/design values are the {SEWER_SNAPSHOT_DATE} snapshot, roster and national statistics are live; county coverage rate is not in the public API = cannot judge; address/process/guide are proper nouns shown in zh mode"),
            "NLMA public wastewater plant smart-management cloud scloud.nlma.gov.tw"));
    }
    (out, live)
}

// ---- v1.3.0 water-use group parsers ----

fn latest_approved(rows: &[Value]) -> Option<i64> {
    rows.iter().filter(|r| r["status"].as_str() == Some("2"))
        .filter_map(|r| r["year"].as_str().and_then(|y| y.parse::<i64>().ok())).max()
}

/// Industrial water by region (data.gov.tw 58691): latest approved
/// year only. Markers are approximate region centres, never plants.
/// The county/area dataset 58692 returned an identical payload to
/// 58691 when probed 2026-12-27, so no county breakdown is shown.
fn parse_industrial(body: &str) -> (Vec<Value>, String) {
    let mut out = Vec::new();
    let Ok(Value::Array(rows)) = serde_json::from_str::<Value>(body) else {
        return (out, String::new());
    };
    let Some(roc) = latest_approved(&rows) else { return (out, String::new()) };
    let greg = (roc + 1911).to_string();
    for r in &rows {
        if r["status"].as_str() != Some("2")
            || r["year"].as_str().and_then(|y| y.parse::<i64>().ok()) != Some(roc) { continue; }
        let (zh, en_name, lat, lon) = match r["area"].as_str().unwrap_or("") {
            "1" => ("北部", "Northern", 25.05, 121.35),
            "2" => ("中部", "Central", 24.15, 120.85),
            "3" => ("南部", "Southern", 23.05, 120.35),
            "4" => ("東部", "Eastern", 23.90, 121.35),
            _ => ("其他（含離島）", "Other (incl. offshore islands)", 24.20, 119.60),
        };
        out.push(en(point(&format!("ind-{greg}-{}", r["area"].as_str().unwrap_or("")),
            "industrial_water", &format!("{zh}工業用水（區域彙總）"), "", "",
            Some(lat), Some(lon), fnum(&r["totalconsumptionofwater"]), "百萬m³",
            format!("{greg} 年（民國{roc}年）工業用水總量；自行取水 {} 百萬m³、自來水 {} 百萬m³；年度統計估算、非即時；標記為區域約略中心，非工廠位置；縣市別工業用水/面積資料集（58692）實測回傳與來源統計相同內容，縣市拆分無法判讀",
                r["selfintakeconsumptionofwater"].as_str().unwrap_or("無法判讀"),
                r["tapconsumptionofwater"].as_str().unwrap_or("無法判讀")),
            &greg, "水利署開放資料 工業用水量來源統計（data.gov.tw 58691 年報）"),
            &format!("{en_name} industrial water use (regional aggregate)"),
            format!("{greg} (ROC {roc}) total industrial water use; self-intake {} million m3, tap water {} million m3; annual statistical estimate, not realtime; marker is an approximate region centre, not a factory; the county/area dataset (58692) returned a payload identical to the source dataset when probed, so the county breakdown cannot be judged",
                r["selfintakeconsumptionofwater"].as_str().unwrap_or("cannot judge"),
                r["tapconsumptionofwater"].as_str().unwrap_or("cannot judge")),
            "WRA open data: industrial water use by source (data.gov.tw 58691, annual)"));
    }
    (out, greg)
}

const COUNTY_CODES: &[(&str, &str)] = &[
    ("10017","基隆市"),("63000","臺北市"),("65000","新北市"),("68000","桃園市"),
    ("10018","新竹市"),("10004","新竹縣"),("10005","苗栗縣"),("66000","臺中市"),
    ("10007","彰化縣"),("10008","南投縣"),("10009","雲林縣"),("10020","嘉義市"),
    ("10010","嘉義縣"),("67000","臺南市"),("64000","高雄市"),("10013","屏東縣"),
    ("10002","宜蘭縣"),("10015","花蓮縣"),("10014","臺東縣"),("10016","澎湖縣"),
    ("09020","金門縣"),("09007","連江縣"),
];

/// Domestic water by county (data.gov.tw 58694): latest approved
/// year. Two county codes are duplicated upstream in that year
/// (10015 and 09020 each appear twice): those rows keep an empty
/// county and no marker — the county is cannot-judge, not inferred
/// from population.
fn parse_domestic(body: &str) -> (Vec<Value>, String) {
    let mut out = Vec::new();
    let Ok(Value::Array(rows)) = serde_json::from_str::<Value>(body) else {
        return (out, String::new());
    };
    let Some(roc) = latest_approved(&rows) else { return (out, String::new()) };
    let greg = (roc + 1911).to_string();
    let sel: Vec<&Value> = rows.iter().filter(|r| r["status"].as_str() == Some("2")
        && r["year"].as_str().and_then(|y| y.parse::<i64>().ok()) == Some(roc)).collect();
    let mut code_count: HashMap<&str, usize> = HashMap::new();
    for r in &sel { *code_count.entry(r["countycode"].as_str().unwrap_or("")).or_default() += 1; }
    for r in sel {
        let code = r["countycode"].as_str().unwrap_or("");
        let dup = code_count.get(code).copied().unwrap_or(0) > 1;
        let county = if dup { "" } else {
            COUNTY_CODES.iter().find(|c| c.0 == code).map(|c| c.1).unwrap_or("")
        };
        let (lat, lon) = county_centre(county).map(|(a, b)| (Some(a), Some(b)))
            .unwrap_or((None, None));
        let daily = fnum(&r["thedailydomesticconsumptionofwaterperpersonn"]);
        let name = if county.is_empty() {
            format!("生活用水彙總（縣市代碼 {code} 上游重複，縣市無法判讀）")
        } else { format!("{county}生活用水") };
        let name_en = if county.is_empty() {
            format!("Domestic water aggregate (duplicate upstream county code {code}; county cannot be judged)")
        } else { format!("{} domestic water", county_en(county)) };
        out.push(en(point(&format!("dom-{greg}-{}-{}", code,
                r["serialnumber"].as_str().unwrap_or("")),
            "domestic_water", &name, county, "", lat, lon, daily, "公升/人/日",
            format!("{greg} 年（民國{roc}年）每人每日生活總用水量；自來水年用水量 {} 千m³、自行取水 {} 千m³；自來水供水人口 {}、總生活用水人口 {}；年度統計估算、非即時；標記為縣市約略中心{}",
                r["tapconsumptionofwater"].as_str().unwrap_or("無法判讀"),
                r["selfintakeconsumptionofwater"].as_str().unwrap_or("無法判讀"),
                r["tapwaterpopulationserved"].as_str().unwrap_or("無法判讀"),
                r["totalpopulation"].as_str().unwrap_or("無法判讀"),
                if dup { "；本列縣市代碼與另一列重複（上游資料），縣市無法判讀、不上圖" } else { "" }),
            &greg, "水利署開放資料 生活用水量統計（data.gov.tw 58694 年報）"),
            &name_en,
            format!("{greg} (ROC {roc}) total domestic water use per person per day; tap-water use {} x1000 m3/year, self-intake {} x1000 m3/year; tap-water population served {}, total domestic population {}; annual statistical estimate, not realtime; marker is an approximate county centre{}",
                r["tapconsumptionofwater"].as_str().unwrap_or("cannot judge"),
                r["selfintakeconsumptionofwater"].as_str().unwrap_or("cannot judge"),
                r["tapwaterpopulationserved"].as_str().unwrap_or("cannot judge"),
                r["totalpopulation"].as_str().unwrap_or("cannot judge"),
                if dup { "; this row's county code duplicates another row upstream, so the county cannot be judged and it is not mapped" } else { "" }),
            "WRA open data: domestic water use statistics (data.gov.tw 58694, annual)"));
    }
    (out, greg)
}

/// Tap water by county (data.gov.tw 8316, DD018): latest year,
/// per-capita daily domestic tap-water use. Supply coverage
/// (DD019) has no keyless dataset found: cannot judge, noted.
fn parse_tap_water(body: &str) -> (Vec<Value>, String) {
    let mut out = Vec::new();
    let Ok(Value::Array(rows)) = serde_json::from_str::<Value>(body) else {
        return (out, String::new());
    };
    let latest = rows.iter().filter_map(|r| r["year"].as_str()).max().unwrap_or("").to_string();
    for r in &rows {
        if r["year"].as_str() != Some(latest.as_str()) { continue; }
        let county = norm_county(r["executingunit"].as_str().unwrap_or(""));
        let (lat, lon) = county_centre(&county).map(|(a, b)| (Some(a), Some(b)))
            .unwrap_or((None, None));
        let daily = fnum(&r["thedailydomesticconsumptionofwaterperperson"])
            .map(|v| (v * 10.0).round() / 10.0);
        out.push(en(point(&format!("tap-{latest}-{county}"), "tap_water",
            &format!("{county}自來水生活用水"), &county, "", lat, lon,
            daily, "公升/人/日",
            format!("{latest} 年每人每日自來水生活用水量；年生活用水量 {} m³、年中供水人數 {}；年報、非即時；標記為縣市約略中心；自來水供水普及率（DD019）未找到免金鑰資料集，普及率無法判讀",
                r["consumptionofwater"].as_str().unwrap_or("無法判讀"),
                r["populationserved"].as_str().unwrap_or("無法判讀")),
            &latest, "水利署開放資料 自來水生活用水量統計（data.gov.tw 8316 年報）"),
            &format!("{} tap-water domestic use", county_en(&county)),
            format!("{latest} tap-water domestic use per person per day; annual domestic consumption {} m3, mid-year population served {}; annual report, not realtime; marker is an approximate county centre; tap-water supply coverage (DD019) has no keyless dataset found, so coverage cannot be judged",
                r["consumptionofwater"].as_str().unwrap_or("cannot judge"),
                r["populationserved"].as_str().unwrap_or("cannot judge")),
            "WRA open data: tap-water domestic consumption (data.gov.tw 8316, annual)"));
    }
    (out, latest)
}

/// Desalination plant operation (data.gov.tw 62990, DD020): latest
/// year actual production. No coordinates: list/search only.
fn parse_desal_plant(body: &str) -> (Vec<Value>, String) {
    let mut out = Vec::new();
    let Ok(Value::Array(rows)) = serde_json::from_str::<Value>(body) else {
        return (out, String::new());
    };
    let latest = rows.iter().filter_map(|r| r["year"].as_str()).max().unwrap_or("").to_string();
    for r in &rows {
        if r["year"].as_str() != Some(latest.as_str()) { continue; }
        let name = r["produntionplant"].as_str().unwrap_or("");
        if name.is_empty() { continue; }
        out.push(en(point(&format!("desalp-{latest}-{name}"), "desalination_plant",
            name, "", "", None, None, fnum(&r["actualwaterrelease"]), "萬m³/年",
            format!("{latest} 年實際造水量；實際營運 {} 日、海水取水量 {} 萬m³、濃鹽水排放量 {} 萬m³；年報實際值（與海淡水類別之設計出水量不同）、非即時；無座標欄位，無法上圖，僅清單搜尋；備註 {}",
                r["actualoperationtime"].as_str().unwrap_or("無法判讀"),
                r["seawaterintakecapacity"].as_str().unwrap_or("無法判讀"),
                r["outletcapacityofdensesalinewater"].as_str().unwrap_or("無法判讀"),
                r["remarks"].as_str().unwrap_or("")),
            &latest, "水利署開放資料 海水淡化廠營運概況（data.gov.tw 62990 年報）"), "",
            format!("{latest} actual water production; operated {} days, seawater intake {} x10k m3, brine discharge {} x10k m3; annual actuals (different from the designed capacity in the desalination category), not realtime; no coordinate field, cannot be mapped, list/search only; remarks are proper nouns shown in zh mode",
                r["actualoperationtime"].as_str().unwrap_or("cannot judge"),
                r["seawaterintakecapacity"].as_str().unwrap_or("cannot judge"),
                r["outletcapacityofdensesalinewater"].as_str().unwrap_or("cannot judge")),
            "WRA open data: desalination plant operation (data.gov.tw 62990, annual)"));
    }
    (out, latest)
}

/// River-flow station registry (data.gov.tw 22223, DD026): existing
/// stations only (abolished excluded and counted in the source
/// note). The registry has locations (TWD97) and English names but
/// no flow values, and no keyless realtime flow feed was found:
/// flow itself is cannot-judge (value null), never derived from
/// water level.
fn parse_river_flow(body: &str) -> (Vec<Value>, usize) {
    let mut out = Vec::new();
    let mut abolished = 0usize;
    let Ok(Value::Array(rows)) = serde_json::from_str::<Value>(body) else {
        return (out, 0);
    };
    for r in &rows {
        if r["observationstatus"].as_str() != Some("現存") { abolished += 1; continue; }
        let name = r["observatoryname"].as_str().unwrap_or("");
        if name.is_empty() { continue; }
        let xy: Vec<f64> = r["locationbytwd97_xy"].as_str().unwrap_or("")
            .split_whitespace().filter_map(|v| v.parse().ok()).collect();
        let (lat, lon) = if xy.len() == 2 {
            let (a, b) = twd97_to_latlon(xy[0], xy[1]); (Some(a), Some(b))
        } else { (None, None) };
        // county/district from the station address prefix, if present
        let addr = norm_county(r["locationaddress"].as_str().unwrap_or(""));
        let mut county = ""; let mut district = String::new();
        for (zh, _, _, _) in COUNTIES {
            if let Some(rest) = addr.strip_prefix(zh) {
                county = zh;
                let end = rest.find(['區', '鄉', '鎮', '市'])
                    .map(|i| i + '區'.len_utf8()).unwrap_or(0);
                if end > 0 && end <= 12 { district = rest[..end].to_string(); }
                break;
            }
        }
        out.push(en(point(
            &format!("flow-{}", r["observatoryidentifier"].as_str().unwrap_or(name)),
            "river_flow", name, county, &district, lat, lon, None, "m3/s",
            format!("河川流量測站（現存站）；即時流量未找到免金鑰資料，流量無法判讀（不由水位推算）；河川 {}；集水區面積 {} km²；觀測項目代碼 {}；站址 {}；座標由 TWD97 轉換",
                r["rivername"].as_str().unwrap_or("未提供"),
                r["watershedarea"].as_str().unwrap_or("未提供"),
                r["obervationitems"].as_str().unwrap_or(""),
                r["locationaddress"].as_str().unwrap_or("未提供")),
            "", "水利署開放資料 河川流量測站站況（data.gov.tw 22223）"),
            r["englishname"].as_str().unwrap_or(""),
            format!("River-flow station (existing); no keyless realtime flow feed found, so flow cannot be judged (not derived from water level); river {}; watershed area {} km2; observation-item codes {}; address {}; coordinates converted from TWD97",
                r["englishrivername"].as_str().unwrap_or("not provided"),
                r["watershedarea"].as_str().unwrap_or("not provided"),
                r["obervationitems"].as_str().unwrap_or(""),
                r["englishaddress"].as_str().unwrap_or("not provided")),
            "WRA open data: river-flow station registry (data.gov.tw 22223)"));
    }
    (out, abolished)
}

/// Minimal RFC4180 CSV parser (quoted fields may contain commas
/// and newlines — supp7.csv has multiline service-area fields).
fn parse_csv(text: &str) -> Vec<Vec<String>> {
    tw_data_utils::parse_csv(text)
}

/// Tap-water plants: Taiwan Water Corp plant list (data.gov.tw
/// 36602, supp7.csv, TWD97) union realtime plant quality (48
/// plants, no timestamp in feed). Value = turbidity (NTU) where
/// the realtime feed covers the plant; otherwise cannot-judge
/// quality (plant location is still shown). County/district are
/// not in either feed and are not inferred from coordinates.
fn parse_tap_plant(csv: &str, realtime: Option<&str>) -> Vec<Value> {
    let mut rt: HashMap<String, Value> = HashMap::new();
    if let Some(b) = realtime {
        if let Ok(Value::Array(rows)) = serde_json::from_str::<Value>(b) {
            for r in rows {
                if let Some(n) = r["station_name"].as_str() {
                    rt.insert(n.to_string(), r.clone());
                }
            }
        }
    }
    let rows = parse_csv(csv);
    let mut name_count: HashMap<String, usize> = HashMap::new();
    for parts in rows.iter().skip(1) {
        if parts.len() >= 6 { *name_count.entry(parts[1].trim().to_string()).or_default() += 1; }
    }
    let mut out = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for (i, parts) in rows.into_iter().enumerate() {
        if i == 0 || parts.len() < 6 { continue; }
        let (zone, name) = (parts[0].trim(), parts[1].trim());
        if name.is_empty() { continue; }
        let (x, y) = (parts[2].trim().parse::<f64>(), parts[3].trim().parse::<f64>());
        let (lat, lon) = match (x, y) {
            (Ok(x), Ok(y)) => { let (a, b) = twd97_to_latlon(x, y); (Some(a), Some(b)) }
            _ => (None, None),
        };
        let area = parts[4..parts.len() - 1].join(",");
        let raw = parts[parts.len() - 1].trim();
        // Same plant name in two district offices: a name-only
        // realtime join would be ambiguous, so do not attach it.
        let unique = name_count.get(name).copied().unwrap_or(0) == 1;
        if unique { seen.push(name.to_string()); }
        out.push(tap_plant_point(name, zone, lat, lon, &area, raw,
            if unique { rt.get(name) } else { None }));
    }
    // realtime-only plants (not in the plant list): use feed coords
    for (name, r) in &rt {
        if seen.iter().any(|n| n == name) { continue; }
        out.push(tap_plant_point(name, "", fnum(&r["latitude"]), fnum(&r["longitude"]),
            "", "", Some(r)));
    }
    out
}

fn tap_plant_point(name: &str, zone: &str, lat: Option<f64>, lon: Option<f64>,
                   area: &str, raw: &str, rt: Option<&Value>) -> Value {
    let turb = rt.and_then(|r| fnum(&r["turbidity(NTU)"]));
    let coord_zh = if lat.is_some() { "座標由 TWD97 轉換或即時 feed 提供" }
        else { "座標未提供，無法上圖，僅清單搜尋" };
    let coord_en = if lat.is_some() { "coordinates converted from TWD97 or from the realtime feed" }
        else { "no coordinates provided, cannot be mapped, list/search only" };
    let (detail, detail_en) = match rt {
        Some(r) => (
            format!("自來水淨水場{}；即時產水水質：濁度 {} NTU、pH {}、自由有效餘氯 {} mg/L（台水即時 feed 未附時間戳，無法判讀新鮮度；水質值非出水量）；主要供水轄區 {}；原水來源 {}；{coord_zh}；縣市/區欄位未提供，不由座標推測",
                if zone.is_empty() { String::new() } else { format!("（第{zone}區處）") },
                r["turbidity(NTU)"].as_str().unwrap_or("無法判讀"),
                r["pH_value"].as_str().unwrap_or("無法判讀"),
                r["residual_chlorine(mg/L)"].as_str().unwrap_or("無法判讀"),
                if area.is_empty() { "未提供" } else { area },
                if raw.is_empty() { "未提供" } else { raw }),
            format!("Tap-water treatment plant{}; realtime produced-water quality: turbidity {} NTU, pH {}, residual chlorine {} mg/L (the realtime feed carries no timestamp, so freshness cannot be judged; quality values are not output volume); service area and raw-water source are proper nouns shown in zh mode; {coord_en}; county/district not provided and not inferred from coordinates",
                if zone.is_empty() { String::new() } else { format!(" (district office {zone})") },
                r["turbidity(NTU)"].as_str().unwrap_or("cannot judge"),
                r["pH_value"].as_str().unwrap_or("cannot judge"),
                r["residual_chlorine(mg/L)"].as_str().unwrap_or("cannot judge"))),
        None => (
            format!("自來水淨水場{}；主要供水轄區 {}；原水來源 {}；{coord_zh}；本廠不在台水即時水質 feed（48 廠）內，或同名廠重複致即時值對應無法判讀；即時水質無法判讀；縣市/區欄位未提供，不由座標推測",
                if zone.is_empty() { String::new() } else { format!("（第{zone}區處）") },
                if area.is_empty() { "未提供" } else { area },
                if raw.is_empty() { "未提供" } else { raw }),
            format!("Tap-water treatment plant{}; service area and raw-water source are proper nouns shown in zh mode; {coord_en}; this plant is not in the realtime quality feed (48 plants), or its name duplicates another plant so the realtime match cannot be judged; realtime quality cannot be judged; county/district not provided and not inferred from coordinates",
                if zone.is_empty() { String::new() } else { format!(" (district office {zone})") })),
    };
    en(point(&format!("tplant-{zone}-{name}"), "tap_plant", name, "", "",
        lat, lon, turb, "NTU", detail, "",
        "台灣自來水公司供水轄區資訊（data.gov.tw 36602）+ 產水監控即時水質"),
        "", detail_en,
        "Taiwan Water Corp supply-area plant list (data.gov.tw 36602) + realtime produced-water quality")
}

async fn build_points(app: &App) -> (Vec<Value>, Vec<Value>) {
    let mut pts: Vec<Value> = Vec::new();
    let mut sources: Vec<Value> = Vec::new();
    let mut src = |cat: &str, zh: &str, en: &str, status: &str, n: usize,
                   url: &str, note_zh: &str, note_en: &str, err: Option<String>| {
        let mut row = json!({"category":cat,"name_zh":zh,"name_en":en,"status":status,
            "count":n,"official_url":url,"note_zh":note_zh,"note_en":note_en,"error":err});
        collector::annotate_source(&mut row);
        sources.push(row);
    };

    // 1 reservoir: ArcGIS points + status + ops capacity
    let (arc, res, ops) = tokio::join!(
        fetch_cached(app, RES_POINTS), fetch_cached(app, RES_STATUS), fetch_cached(app, RES_OPS));
    let mut latest: HashMap<String, Value> = HashMap::new();
    if let Ok((b, _, _)) = &res {
        if let Ok(Value::Array(a)) = serde_json::from_str::<Value>(b) {
            for r in a {
                if let Some(id) = r["reservoiridentifier"].as_str() {
                    let t = r["observationtime"].as_str().unwrap_or("").to_string();
                    let rep = latest.get(id).map(|o: &Value|
                        t > o["observationtime"].as_str().unwrap_or("").to_string()).unwrap_or(true);
                    if rep { latest.insert(id.to_string(), r); }
                }
            }
        }
    }
    let mut cap: HashMap<String, f64> = HashMap::new();
    if let Ok((b, _, _)) = &ops {
        if let Ok(Value::Array(a)) = serde_json::from_str::<Value>(b) {
            for r in &a {
                if let (Some(id), Some(c)) = (r["reservoiridentifier"].as_str(), fnum(&r["capacity"])) {
                    cap.insert(id.to_string(), c);
                }
            }
        }
    }
    let mut n = 0usize; let mut err = None;
    match &arc {
        Ok((b, _, _)) => {
            if let Ok(v) = serde_json::from_str::<Value>(b) {
                if let Some(feats) = v["features"].as_array() {
                    for f in feats {
                        let p = &f["properties"]; let g = &f["geometry"]["coordinates"];
                        if p["RES_NAME"].as_str().unwrap_or("").trim().is_empty() { continue; }
                        let id = p["COMPARE_ID"].as_i64().map(|i| i.to_string()).unwrap_or_default();
                        let st = latest.get(&id);
                        let eff = st.and_then(|r| fnum(&r["effectivewaterstoragecapacity"]));
                        let pct = match (eff, cap.get(&id)) {
                            (Some(e), Some(c)) if *c > 0.0 => Some((e / c * 1000.0).round() / 10.0),
                            _ => None,
                        };
                        let lvl = st.and_then(|r| fnum(&r["waterlevel"]));
                        pts.push(en(point(&format!("res-{id}"), "reservoir",
                            p["RES_NAME"].as_str().unwrap_or(""),
                            &norm_county(p["COUNTY"].as_str().unwrap_or("")),
                            p["TOWN_NA"].as_str().unwrap_or(""),
                            g[1].as_f64(), g[0].as_f64(), pct, "%",
                            format!("管理單位 {}；水位 {} m；有效蓄水量 {} 萬m³；容量 {} 萬m³",
                                p["ORG_MNG"].as_str().unwrap_or(""),
                                lvl.map(|x| x.to_string()).unwrap_or_else(|| "無法判讀".into()),
                                eff.map(|x| x.to_string()).unwrap_or_else(|| "無法判讀".into()),
                                cap.get(&id).map(|x| x.to_string()).unwrap_or_else(|| "無法判讀".into())),
                            st.and_then(|r| r["observationtime"].as_str()).unwrap_or(""),
                            "水利署開放資料水庫水情/營運 + ArcGIS GIC_WMS 圖層86"),
                            p["ENG_NAME"].as_str().unwrap_or(""),
                            format!("Storage rate = effective storage / capacity; water level {} m; effective storage {} x10k m3; capacity {} x10k m3; managing agency is a proper noun shown in zh mode; missing rate = cannot judge",
                                lvl.map(|x| x.to_string()).unwrap_or_else(|| "cannot judge".into()),
                                eff.map(|x| x.to_string()).unwrap_or_else(|| "cannot judge".into()),
                                cap.get(&id).map(|x| x.to_string()).unwrap_or_else(|| "cannot judge".into())),
                            "WRA open-data reservoir status/operations + ArcGIS GIC_WMS layer 86"));
                        n += 1;
                    }
                }
            }
        }
        Err(e) => err = Some(e.clone()),
    }
    src("reservoir","水庫蓄水","Reservoir storage", if n>0 {"live"} else {"cannot_judge"}, n,
        "https://opendata.wra.gov.tw/datasets",
        "即時水情與每日營運容量對接 ArcGIS 水庫點位；無蓄水率者標無法判讀",
        "Realtime status + daily capacity joined to ArcGIS reservoir points; missing rate = cannot judge", err);

    // 2 water rights: county aggregate snapshot (no personal data)
    let mut n = 0usize; let mut err = None; let mut snap = String::new();
    match fetch_cached(app, WATER_RIGHTS).await {
        Ok((b, _, _)) => {
            if let Ok(Value::Array(a)) = serde_json::from_str::<Value>(&b) {
                let mut agg: HashMap<String, (usize, f64)> = HashMap::new();
                let months = ["january","february","march","april","may","june","july",
                              "august","september","october","november","december"];
                for r in &a {
                    let c = norm_county(r["countyofchanneledwaterloation"].as_str().unwrap_or(""));
                    let e = agg.entry(c).or_default(); e.0 += 1;
                    for m in months {
                        e.1 += fnum(&r[format!("quantityofchanneledwaterinmonth{m}")]).unwrap_or(0.0);
                    }
                    snap = format!("{}-{}", r["statisticsyear"].as_str().unwrap_or(""),
                                   r["statisticsmonth"].as_str().unwrap_or(""));
                }
                for (zh, cen, lat, lon) in COUNTIES {
                    if let Some((cnt, vol)) = agg.get(*zh) {
                        pts.push(en(point(&format!("wr-{zh}"), "water_rights",
                            &format!("{zh}水權彙總"), zh, "", Some(*lat), Some(*lon),
                            Some(*cnt as f64), "件",
                            format!("中央主管機關有效水權 {cnt} 件；年登記引用水量約 {:.2} 億m³（登記量非實際耗水；標記為縣市約略中心，非取水位置）", vol / 1e8),
                            &snap, "水利署開放資料 中央主管機關有效水權（月快照）"),
                            &format!("{cen} water-rights aggregate"),
                            format!("{cnt} valid central-authority water rights; registered annual withdrawal about {:.2} x100M m3 (registered volume is not actual consumption; marker is an approximate county centre, not a withdrawal location)", vol / 1e8),
                            "WRA open data: valid central-authority water rights (monthly snapshot)"));
                        n += 1;
                    }
                }
            }
        }
        Err(e) => err = Some(e),
    }
    src("water_rights","水權","Water rights", if n>0 {"snapshot"} else {"cannot_judge"}, n,
        "https://wr.wra.gov.tw/",
        "僅中央主管機關有效水權月快照縣市彙總，不含縣市核發、不呈現水權人個資",
        "Central-authority valid rights monthly snapshot, county aggregate only; no holder data", err);

    // 3 river + 4 groundwater: IoW realtime
    for (cat, zh, en_name, url) in [
        ("river","河川水位","River level", IOW_RIVER),
        ("groundwater","地下水","Groundwater", IOW_GW),
    ] {
        let mut n = 0usize; let mut err = None;
        match fetch_cached(app, url).await {
            Ok((b, _, _)) => {
                if let Ok(Value::Array(a)) = serde_json::from_str::<Value>(&b) {
                    for s in &a {
                        let m = s["Measurements"].as_array().and_then(|x| x.first());
                        pts.push(en(point(
                            &format!("{cat}-{}", s["StationId"].as_str().unwrap_or("")),
                            cat, s["Name"].as_str().unwrap_or(""),
                            &norm_county(s["CountyName"].as_str().unwrap_or("")),
                            s["TownName"].as_str().unwrap_or(""),
                            s["Latitude"].as_f64(), s["Longtiude"].as_f64(),
                            m.and_then(|m| m["Value"].as_f64()),
                            m.and_then(|m| m["SIUnit"].as_str()).unwrap_or("m"),
                            format!("{}；管理單位 {}", s["BasinName"].as_str().unwrap_or(""),
                                    s["AdminName"].as_str().unwrap_or("")),
                            m.and_then(|m| m["TimeStamp"].as_str()).unwrap_or(""),
                            "水利署水資源物聯網 IoW"), "",
                            "Basin and managing-agency names are proper nouns shown in zh mode; missing measurement = cannot judge, not safe".into(),
                            "WRA Water Resources IoT (IoW)"));
                        n += 1;
                    }
                }
            }
            Err(e) => err = Some(e),
        }
        src(cat, zh, en_name, if n>0 {"live"} else {"cannot_judge"}, n,
            "https://iot.wra.gov.tw/",
            "IoW 免金鑰即時測站；無量測值標無法判讀，不代表安全",
            "Keyless IoW realtime stations; missing value = cannot judge, not safe", err);
    }

    // 5 effluent: STA wastewater discharge sensors (keyless, GIS points)
    let mut n = 0usize; let mut err = None;
    match fetch_cached(app, STA_EFFLUENT).await {
        Ok((b, _, _)) => { let rows = parse_effluent(&b); n = rows.len(); pts.extend(rows); }
        Err(e) => err = Some(e),
    }
    src("effluent","放流水（污水放水量感測）","Effluent (wastewater discharge sensors)",
        if n>0 {"live"} else {"cannot_judge"}, n,
        "https://scidm.nchc.org.tw/zh_TW/dataset/wra04/resource/87a52ef4-f1de-4abd-9639-cf989e0a5143",
        "國網中心 CKAN wra04 → STA 感測器免金鑰即時點位（原營建署篩選已改國土管理署）；最新值時間不一，見各站 observed_at；放水量≠水質合格，縣市/區未提供",
        "NCHC CKAN wra04 -> STA sensors, keyless GIS points (authority renamed to NLMA); freshness varies per station; discharge volume is not water-quality compliance; county/district not provided", err);

    // 6 desalination: annual snapshot, no coordinates (list/search only)
    let mut n = 0usize; let mut err = None; let mut dyear = String::new();
    match fetch_cached(app, DESAL).await {
        Ok((b, _, _)) => { let (rows, y) = parse_desal(&b); n = rows.len(); dyear = y; pts.extend(rows); }
        Err(e) => err = Some(e),
    }
    src("desalination","海淡水（海水淡化廠年報）","Desalination (plant annual snapshot)",
        if n>0 {"snapshot"} else {"cannot_judge"}, n,
        "https://data.gov.tw/dataset/139023",
        &format!("水利署開放資料年報最新 {dyear} 年設計出水量（經 Twinkle Hub 目錄 tw/139023 溯源至 data.gov.tw/WRA JSON）；非即時產水、資料集無座標與單位，僅清單搜尋、不假造點位"),
        &format!("WRA annual snapshot, latest year {dyear} designed capacity (traced via Twinkle Hub tw/139023 to data.gov.tw/WRA JSON); not realtime production; no coordinates/unit in dataset, list/search only"), err);

    // 7 sewer: NLMA sewer cloud live roster + national stats, detail snapshot
    let (sewer_list, sewer_stats) = tokio::join!(
        fetch_cached_sewer(app, SEWER_LIST,
            Some("draw=1&start=0&length=200&City=&SewageID=")),
        fetch_cached_sewer(app, SEWER_STATS, None));
    let (rows, sewer_live) = parse_sewer(
        sewer_list.as_ref().ok().map(|(b, _, _)| b.as_str()));
    let n = rows.len(); pts.extend(rows);
    let stats = sewer_stats.as_ref().ok()
        .and_then(|(b, _, _)| parse_sewer_stats(b));
    let err = sewer_list.as_ref().err().cloned();
    let (note_zh, note_en) = match &stats {
        Some(st) => (
            format!("國土署下水道雲端免登入公開資料：全國 {} 座公共污水處理廠（民國{}年{}月）、每日平均處理 {} 萬公噸、用戶接管 {} 萬戶、用電 {} 萬度/月；廠清單即時、座標/設計 CMD 為 {} 快照；縣市污水下水道普及率公開 API 未提供，無法判讀（接管戶數為全國值，勿推算縣市普及率）；登入/驗證碼僅會員功能，未使用",
                fmt_num(&st["plant_count"]), st["roc_year"].as_str().unwrap_or(""),
                st["month"].as_str().unwrap_or(""), fmt_num(&st["treated_10k_t_per_day"]),
                fmt_num(&st["receiver_10k_households"]), fmt_num(&st["power_10k_kwh_per_month"]),
                SEWER_SNAPSHOT_DATE),
            format!("NLMA sewer cloud, keyless public data: {} public wastewater plants (ROC {}-{}), {} x10k t/day treated, {} x10k receiver households, {} x10k kWh/month; roster live, coordinates/design CMD snapshot {}; county sewer coverage rate is not in the public API = cannot judge (receiver households are national only, do not derive county rates); login/captcha is member-only and unused",
                fmt_num(&st["plant_count"]), st["roc_year"].as_str().unwrap_or(""),
                st["month"].as_str().unwrap_or(""), fmt_num(&st["treated_10k_t_per_day"]),
                fmt_num(&st["receiver_10k_households"]), fmt_num(&st["power_10k_kwh_per_month"]),
                SEWER_SNAPSHOT_DATE)),
        None => (
            format!("國土署下水道雲端廠清單/全國統計暫時無法取得，顯示 {} 座標/設計 CMD 快照；縣市普及率公開 API 未提供，無法判讀", SEWER_SNAPSHOT_DATE),
            format!("NLMA sewer cloud roster/statistics temporarily unavailable; showing {} coordinates/design CMD snapshot; county coverage rate not in public API = cannot judge", SEWER_SNAPSHOT_DATE)),
    };
    src("sewer","下水道（公共污水處理廠）","Sewer (public wastewater plants)",
        if sewer_live {"live"} else if n>0 {"snapshot"} else {"cannot_judge"}, n,
        "https://scloud.nlma.gov.tw/web", &note_zh, &note_en, err);

    // 8-13 water-use group (v1.3.0): fetched in parallel, keyless.
    // Reference page old data.wra.gov.tw links are dead (HTTP 000);
    // these are the modern data.gov.tw-traced equivalents.
    let (ind_b, dom_b, tap_b, desp_b, flow_b, tplant_csv, tplant_rt) = tokio::join!(
        fetch_cached(app, INDUSTRIAL), fetch_cached(app, DOMESTIC),
        fetch_cached(app, TAP_WATER), fetch_cached(app, DESAL_PLANT),
        fetch_cached(app, RIVER_FLOW), fetch_cached(app, TAP_PLANT_CSV),
        fetch_cached(app, TAP_PLANT_RT));
    let mut n = 0usize; let mut err = None; let mut yr = String::new();
    match &ind_b {
        Ok((b, _, _)) => { let (rows, y) = parse_industrial(b); n = rows.len(); yr = y; pts.extend(rows); }
        Err(e) => err = Some(e.clone()),
    }
    src("industrial_water","工業用水","Industrial water use",
        if n>0 {"snapshot"} else {"cannot_judge"}, n,
        "https://data.gov.tw/dataset/58691",
        &format!("水利署工業用水量來源統計（參考頁 DD008）最新核定 {yr} 年、5 區域彙總，年度估算非即時；縣市別工業用水與工業面積（DD009/58692）實測回傳與來源統計相同內容，縣市拆分無法判讀；舊 data.wra.gov.tw 連結已失效（HTTP 000）"),
        &format!("WRA industrial water use by source (reference DD008), latest approved year {yr}, 5 regional aggregates; annual estimate, not realtime; the county/area dataset (DD009/58692) returned a payload identical to the source dataset when probed, so the county breakdown cannot be judged; the old data.wra.gov.tw links are dead (HTTP 000)"), err);
    let mut n = 0usize; let mut err = None; let mut yr = String::new();
    match &dom_b {
        Ok((b, _, _)) => { let (rows, y) = parse_domestic(b); n = rows.len(); yr = y; pts.extend(rows); }
        Err(e) => err = Some(e.clone()),
    }
    src("domestic_water","生活用水","Domestic water use",
        if n>0 {"snapshot"} else {"cannot_judge"}, n,
        "https://data.gov.tw/dataset/58694",
        &format!("水利署生活用水量統計（DD010）最新核定 {yr} 年縣市彙總（每人每日生活總用水量），年度估算非即時、資料較舊請注意；該年 2 個縣市代碼上游重複，對應列縣市無法判讀、不上圖"),
        &format!("WRA domestic water use statistics (DD010), latest approved year {yr} by county (total domestic use per person per day); annual estimate, not realtime, and dated; two county codes are duplicated upstream that year, so those rows' counties cannot be judged and they are not mapped"), err);
    let mut n = 0usize; let mut err = None; let mut yr = String::new();
    match &tap_b {
        Ok((b, _, _)) => { let (rows, y) = parse_tap_water(b); n = rows.len(); yr = y; pts.extend(rows); }
        Err(e) => err = Some(e.clone()),
    }
    src("tap_water","自來水","Tap water",
        if n>0 {"snapshot"} else {"cannot_judge"}, n,
        "https://data.gov.tw/dataset/8316",
        &format!("自來水生活用水量統計（DD018）{yr} 年 22 縣市每人每日用水量，年報非即時；自來水供水普及率（DD019）與每月售水量（DD021，舊資料集 16932 已下架）未找到免金鑰資料集，普及率/月售水量無法判讀，請查水利署統計"),
        &format!("Tap-water domestic consumption (DD018), {yr}, 22 counties, per person per day; annual, not realtime; supply coverage (DD019) and monthly sales (DD021, former dataset 16932 removed) have no keyless dataset found, so coverage/monthly sales cannot be judged"), err);
    let mut n = 0usize; let mut err = None; let mut yr = String::new();
    match &desp_b {
        Ok((b, _, _)) => { let (rows, y) = parse_desal_plant(b); n = rows.len(); yr = y; pts.extend(rows); }
        Err(e) => err = Some(e.clone()),
    }
    src("desalination_plant","海水淡化廠","Desalination plants (operation)",
        if n>0 {"snapshot"} else {"cannot_judge"}, n,
        "https://data.gov.tw/dataset/62990",
        &format!("海水淡化廠營運概況（DD020）{yr} 年實際造水量/營運日數/取水/濃鹽水，年報實際值非即時、無座標僅清單搜尋；與海淡水類別之設計出水量（139023）為不同資料集，勿混加"),
        &format!("Desalination plant operation (DD020), {yr} actual production/operating days/intake/brine; annual actuals, not realtime, no coordinates, list/search only; a different dataset from designed capacity (139023) in the desalination category — do not sum them"), err);
    let mut n = 0usize; let mut err = None; let mut abolished = 0usize;
    match &flow_b {
        Ok((b, _, _)) => { let (rows, ab) = parse_river_flow(b); n = rows.len(); abolished = ab; pts.extend(rows); }
        Err(e) => err = Some(e.clone()),
    }
    src("river_flow","河川流量","River flow",
        if n>0 {"snapshot"} else {"cannot_judge"}, n,
        "https://data.gov.tw/dataset/22223",
        &format!("河川流量測站站況（DD026）現存站 {n} 站位置（TWD97 轉換）與集水區面積，已廢站 {abolished} 站未顯示；即時流量未找到免金鑰資料（IoW 流量端點回 HTML、河川測項僅水位），流量無法判讀、不由水位推算，請查水利署水文資訊"),
        &format!("River-flow station registry (DD026): {n} existing station locations (converted from TWD97) with watershed areas; {abolished} abolished stations excluded; no keyless realtime flow feed found (IoW flow endpoints return HTML, river measurements are water level only), so flow cannot be judged and is not derived from water level"), err);
    let mut n = 0usize; let mut err = None; let mut rt_n = 0usize;
    match &tplant_csv {
        Ok((b, _, _)) => {
            let rows = parse_tap_plant(b, tplant_rt.as_ref().ok().map(|(x, _, _)| x.as_str()));
            rt_n = rows.iter().filter(|r| r["value"].is_number()).count();
            n = rows.len(); pts.extend(rows);
        }
        Err(e) => err = Some(e.clone()),
    }
    src("tap_plant","自來水廠","Tap-water plants",
        if rt_n>0 {"live"} else if n>0 {"snapshot"} else {"cannot_judge"}, n,
        "https://data.gov.tw/dataset/36602",
        &format!("台灣自來水公司淨水場清單（36602，TWD97 座標轉換）{n} 廠，含即時產水水質（濁度/pH/餘氯）{rt_n} 廠；即時 feed 未附時間戳、新鮮度無法判讀，水質值非出水量；不在即時 feed 的廠水質無法判讀；縣市/區未提供、不由座標推測；臺北自來水事業處、金門/連江自來水廠不在台水清單內"),
        &format!("Taiwan Water Corp treatment-plant list (36602, TWD97 converted), {n} plants, {rt_n} with realtime produced-water quality (turbidity/pH/residual chlorine); the realtime feed has no timestamp so freshness cannot be judged, and quality is not output volume; plants outside the realtime feed have cannot-judge quality; county/district not provided and not inferred; Taipei Water Dept and Kinmen/Lienchiang plants are not in this list"), err);

    // 14-15 no keyless feed found: official entry + cannot judge.
    // WRA open-data landing cl.aspx?n=4027 links opendata.wra.gov.tw.
    for (cat, zh, en, url, nz, ne) in [
        ("subsurface","伏流水","Subsurface flow","https://www.wra.gov.tw/cl.aspx?n=4027",
         "水利署開放資料入口（cl.aspx?n=4027 → opendata.wra.gov.tw）未找到免金鑰即時/快照資料集，無法判讀",
         "No keyless realtime/snapshot dataset found via WRA open-data landing (cl.aspx?n=4027); cannot judge"),
        ("reclaimed","再生水","Reclaimed water","https://www.wra.gov.tw/cl.aspx?n=4027",
         "水利署開放資料入口未找到免金鑰即時產水量資料集，無法判讀；請至水利署再生水資源整合服務平台",
         "No keyless realtime production dataset found via WRA open-data landing; cannot judge"),
    ] {
        src(cat, zh, en, "cannot_judge", 0, url, nz, ne, None);
    }

    // 16 live cameras (v1.9.0): official entry links only. No
    // structured points/coordinates/streams are ingested, so the
    // count is 0 (not a camera count) and status is cannot_judge.
    src("live_camera","即時影像","Live cameras","cannot_judge",0,TW_LIVE_WRA,
        "水利署防災即時影像官方入口 tw.live/wra（河川、水門、滯洪池等）與 tw.live 總入口，僅提供新分頁連結；未串接結構化點位/座標/串流，點位數 0 非影像支數，影像內容與可用性以官方入口為準，無法判讀不代表安全",
        "Official entry links only: tw.live/wra (WRA disaster-prevention live imagery for rivers, sluice gates and detention ponds) and the tw.live portal, opened in a new tab; no structured points, coordinates or streams are ingested, count 0 is not a camera count, and cannot-judge never means safe", None);
    (pts, sources)
}

/// Built points/sources cached for CACHE_TTL_SECS: re-parsing every
/// upstream payload (incl. 100k water-rights rows) on each category
/// switch made the UI take >10s per click.
async fn build_points_cached(app: &App) -> (Vec<Value>, Vec<Value>) {
    {
        let b = app.built.lock().unwrap();
        if let Some((t, pts, sources)) = &*b {
            if t.elapsed().as_secs() < CACHE_TTL_SECS {
                return (pts.clone(), sources.clone());
            }
        }
    }
    let (pts, sources) = build_points(app).await;
    // Do not cache a degraded build (upstream error / unexpected
    // zero category) for the full TTL; the next request retries.
    let degraded = sources.iter().any(|s| !s["error"].is_null()
        || (s["count"].as_u64() == Some(0)
            && !matches!(s["category"].as_str(), Some("subsurface") | Some("reclaimed") | Some("live_camera"))));
    if !degraded {
        *app.built.lock().unwrap() = Some((Instant::now(), pts.clone(), sources.clone()));
    }
    (pts, sources)
}

#[derive(Deserialize, Default)]
struct PointsQ {
    category: Option<String>, county: Option<String>, district: Option<String>,
    q: Option<String>, limit: Option<usize>,
}

fn filter_points(pts: Vec<Value>, p: &PointsQ) -> Vec<Value> {
    let q = p.q.clone().unwrap_or_default();
    let ql = q.to_lowercase();
    pts.into_iter().filter(|x| {
        // category "" or "all" = every category
        p.category.as_deref().map(|c| c.is_empty() || c == "all" || x["category"] == c).unwrap_or(true)
        && p.county.as_deref().map(|c| c.is_empty() || x["county"] == c
            || x["county_en"].as_str() == Some(c)).unwrap_or(true)
        && p.district.as_deref().map(|c| c.is_empty() || x["district"] == c
            || x["district_en"].as_str() == Some(c)).unwrap_or(true)
        && (q.is_empty() || ["name","county","district","detail","category",
                "name_en","county_en","district_en","detail_en"].iter()
            .any(|k| x[*k].as_str().unwrap_or("").to_lowercase().contains(&ql)))
    }).collect()
}

/// Round-robin interleave by category (canonical order) so that a
/// truncated "All categories" response still contains every
/// category instead of only the first ones in build order.
fn interleave_by_category(pts: Vec<Value>) -> Vec<Value> {
    let mut buckets: Vec<Vec<Value>> = CATEGORIES.iter().map(|_| Vec::new()).collect();
    let mut other: Vec<Value> = Vec::new();
    for x in pts {
        match CATEGORIES.iter().position(|c| x["category"] == *c) {
            Some(i) => buckets[i].push(x),
            None => other.push(x),
        }
    }
    // reverse so pop() yields original order within each category
    for b in &mut buckets { b.reverse(); }
    let mut out = Vec::new();
    loop {
        let mut progressed = false;
        for b in &mut buckets {
            if let Some(x) = b.pop() { out.push(x); progressed = true; }
        }
        if !progressed { break; }
    }
    out.extend(other);
    out
}

fn by_category(rows: &[Value]) -> Vec<Value> {
    CATEGORIES.iter().map(|cat| {
        let total = rows.iter().filter(|x| x["category"] == *cat).count();
        let ok = rows.iter().filter(|x| x["category"] == *cat && x["status"] == "ok").count();
        json!({"category":cat,"total":total,"with_value":ok,"cannot_judge":total-ok})
    }).collect()
}

async fn touch(app: &App) { *app.last_activity.lock().unwrap() = Instant::now(); }

async fn index(State(app): State<App>) -> Html<&'static str> { touch(&app).await; Html(INDEX) }
async fn health(State(app): State<App>) -> Json<Value> {
    touch(&app).await;
    Json(json!({"status":"ok","service":"taiwan-water-hub","version":env!("CARGO_PKG_VERSION"),"schema":collector::SCHEMA,"time":now_epoch()}))
}
async fn api_sources(State(app): State<App>) -> Json<Value> {
    touch(&app).await;
    let (_pts, mut sources) = build_points_cached(&app).await;
    sources.extend(wra_sources());
    Json(json!({"schema":collector::SCHEMA,"sources":sources,
        "collector_catalog":"/api/collector",
        "note":"cannot_judge means no keyless data; never means safe/normal/compliant"}))
}
/// Unified collector contract: schema + declared source catalog
/// (incl. satellite/model gaps) + runtime source status.
async fn api_collector(State(app): State<App>) -> Json<Value> {
    touch(&app).await;
    let (_pts, mut sources) = build_points_cached(&app).await;
    sources.extend(wra_sources());
    Json(json!({
        "schema_doc": collector::schema_doc(),
        "catalog": collector::catalog(),
        "runtime_sources": sources,
        "note_zh":"目錄為宣告的收集契約（含衛星/模型缺口）；即時狀態以 runtime_sources 為準。衛星目前無來源、標 cannot_judge，不假造。",
        "note_en":"The catalog is the declared collector contract (incl. satellite/model gaps); runtime_sources is the live status. Satellite has no integrated source yet and is cannot_judge, never fabricated.",
    }))
}

async fn api_source_catalog() -> Json<Value> { Json(source_catalog::catalog_doc()) }
async fn api_coverage_taiwan(State(app): State<App>) -> Json<Value> {
    touch(&app).await;
    let (pts, _sources) = build_points_cached(&app).await;
    let counties: Vec<(&str,&str)> = COUNTIES.iter().map(|c| (c.0, c.1)).collect();
    Json(source_catalog::coverage(&counties, &pts))
}
async fn api_points(State(app): State<App>, Query(p): Query<PointsQ>) -> Json<Value> {
    touch(&app).await;
    let (pts, mut sources) = build_points_cached(&app).await;
    sources.extend(wra_sources());
    let total = pts.len();
    let all = p.category.as_deref().map(|c| c.is_empty() || c == "all").unwrap_or(true);
    let mut rows = filter_points(pts, &p);
    let matched = rows.len();
    let matched_by_category = by_category(&rows);
    if all { rows = interleave_by_category(rows); }
    rows.truncate(p.limit.unwrap_or(5000).min(10000));
    let returned_by_category = by_category(&rows);
    let counties: Vec<&str> = COUNTIES.iter().map(|c| c.0).collect();
    let counties_en: Vec<&str> = COUNTIES.iter().map(|c| c.1).collect();
    Json(json!({"schema":collector::SCHEMA,"collector_catalog":"/api/collector",
        "total":total,"matched":matched,"returned":rows.len(),
        "by_category":matched_by_category,
        "returned_by_category":returned_by_category,
        "points":rows,"sources":sources,"counties":counties,
        "counties_en":counties_en}))
}
async fn api_stats(State(app): State<App>) -> Json<Value> {
    touch(&app).await;
    let (pts, sources) = build_points_cached(&app).await;
    let mut by_county: HashMap<String, usize> = HashMap::new();
    for x in &pts {
        *by_county.entry(x["county"].as_str().unwrap_or("").into()).or_default() += 1;
    }
    Json(json!({"total_points":pts.len(),
        "by_category":by_category(&pts),
        "by_county":by_county,"sources":sources}))
}
async fn api_csv(State(app): State<App>, Query(p): Query<PointsQ>) -> Response {
    touch(&app).await;
    let (pts, _) = build_points_cached(&app).await;
    let rows = filter_points(pts, &p);
    let mut out = String::from("\u{feff}category,name,name_en,county,county_en,district,district_en,lat,lon,value,unit,unit_en,status,observed_at,source,source_en,schema,source_id,evidence_kind,evidence_label_zh,datum_horizontal,datum_vertical_or_reference,quality_status,quality_flags,comparable_across_stations\n");
    let esc = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
    for x in &rows {
        let flags = x["quality"]["flags"].as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str()).collect::<Vec<_>>().join(";"))
            .unwrap_or_default();
        out.push_str(&format!("{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}\n",
            esc(x["category"].as_str().unwrap_or("")), esc(x["name"].as_str().unwrap_or("")),
            esc(x["name_en"].as_str().unwrap_or("")),
            esc(x["county"].as_str().unwrap_or("")), esc(x["county_en"].as_str().unwrap_or("")),
            esc(x["district"].as_str().unwrap_or("")), esc(x["district_en"].as_str().unwrap_or("")),
            x["lat"], x["lon"], x["value"], esc(x["unit"].as_str().unwrap_or("")),
            esc(x["unit_en"].as_str().unwrap_or("")),
            esc(x["status"].as_str().unwrap_or("")), esc(x["observed_at"].as_str().unwrap_or("")),
            esc(x["source"].as_str().unwrap_or("")), esc(x["source_en"].as_str().unwrap_or("")),
            esc(x["schema"].as_str().unwrap_or("")), esc(x["source_id"].as_str().unwrap_or("")),
            esc(x["evidence"]["kind"].as_str().unwrap_or("")),
            esc(x["evidence"]["label_zh"].as_str().unwrap_or("")),
            esc(x["datum"]["horizontal"].as_str().unwrap_or("")),
            esc(x["datum"]["vertical_or_reference"].as_str().unwrap_or("")),
            esc(x["quality"]["status"].as_str().unwrap_or("")), esc(&flags),
            x["quality"]["comparable_across_stations"]));
    }
    ([(header::CONTENT_TYPE, "text/csv; charset=utf-8")], out).into_response()
}

async fn api_sewer(State(app): State<App>) -> Json<Value> {
    touch(&app).await;
    let stats_body = fetch_cached_sewer(&app, SEWER_STATS, None).await;
    let stats = stats_body.as_ref().ok().and_then(|(b, _, _)| parse_sewer_stats(b));
    // list_nos year parameter is Gregorian; derive from ROC year + 1911
    let greg = stats.as_ref().and_then(|s| s["roc_year"].as_str())
        .and_then(|y| y.parse::<i64>().ok()).map(|y| y + 1911).unwrap_or(2026);
    let nos_url = format!("{SEWER_NOS}?year={greg}");
    let (nos, ghgi) = tokio::join!(
        fetch_cached_sewer(&app, &nos_url, None),
        fetch_cached_sewer(&app, SEWER_GHGI, None));
    let monthly: Value = nos.ok().and_then(|(b, _, _)| serde_json::from_str(&b).ok())
        .unwrap_or_else(|| json!([]));
    let ghg: Value = ghgi.ok().and_then(|(b, _, _)| serde_json::from_str(&b).ok())
        .unwrap_or_else(|| json!([]));
    Json(json!({
        "source": "NLMA sewer cloud https://scloud.nlma.gov.tw/web (keyless public API, probed 2026-12-27)",
        "national_latest": stats,
        "monthly_year_gregorian": greg,
        "monthly": monthly,
        "ghg_inventory": ghg,
        "county_coverage_rate": {"status":"cannot_judge",
            "note_zh":"縣市公共污水下水道普及率未在下水道雲端公開 API 提供（僅全國接管戶數），無法判讀，勿以全國值推算縣市；請查國土管理署下水道統計",
            "note_en":"County public-sewer coverage rate is not in the sewer-cloud public API (national receiver households only): cannot judge; do not derive county rates from the national figure",
            "official_url":"https://scloud.nlma.gov.tw/web/statistics/nos"},
        "plants": "GET /api/points?category=sewer (live roster + 2026-12-27 coordinates/design CMD snapshot)",
        "limits": "Design CMD is not actual flow or effluent quality. Login/reCAPTCHA member functions are not used.",
    }))
}


// ---- v1.4.0 OGC API - Features / WFS / WMS ----

fn xml_escape(s: &str) -> String {
    tw_data_utils::xml_escape(s)
}
fn category_title(cat: &str) -> (&'static str, &'static str) {
    match cat {
        "reservoir" => ("水庫蓄水", "Reservoir storage"),
        "water_rights" => ("水權", "Water rights"),
        "river" => ("河川水位", "River level"),
        "groundwater" => ("地下水", "Groundwater"),
        "subsurface" => ("伏流水", "Subsurface flow"),
        "effluent" => ("放流水", "Effluent"),
        "reclaimed" => ("再生水", "Reclaimed water"),
        "desalination" => ("海淡水", "Desalination"),
        "sewer" => ("下水道污水廠", "Sewer plants"),
        "industrial_water" => ("工業用水", "Industrial water use"),
        "domestic_water" => ("生活用水", "Domestic water use"),
        "tap_water" => ("自來水", "Tap water"),
        "desalination_plant" => ("海水淡化廠", "Desalination plants"),
        "river_flow" => ("河川流量", "River flow"),
        "tap_plant" => ("自來水廠", "Tap-water plants"),
        "live_camera" => ("即時影像", "Live cameras"),
        _ => ("", ""),
    }
}
fn parse_bbox(s: &str) -> Option<(f64, f64, f64, f64)> {
    ogc_features::parse_bbox_tuple(s)
}
fn in_bbox(p: &Value, bb: Option<(f64, f64, f64, f64)>) -> bool {
    match bb {
        None => true,
        Some((minx, miny, maxx, maxy)) => match (p["lon"].as_f64(), p["lat"].as_f64()) {
            (Some(lon), Some(lat)) => lon >= minx && lon <= maxx && lat >= miny && lat <= maxy,
            _ => false,
        },
    }
}
fn feature_geojson(p: &Value) -> Value {
    let geometry = match (p["lon"].as_f64(), p["lat"].as_f64()) {
        (Some(lon), Some(lat)) => json!({"type":"Point","coordinates":[lon,lat]}),
        _ => Value::Null,
    };
    json!({"type":"Feature","id":p["id"],"geometry":geometry,"properties":p})
}
fn collection_json(cat: &str, count: usize) -> Value {
    let (zh, en) = category_title(cat);
    json!({"id":cat,"title":format!("{en} / {zh}"),"itemType":"feature",
        "crs":["http://www.opengis.net/def/crs/OGC/1.3/CRS84"],
        "extent":{"spatial":{"bbox":[[118.0,21.0,122.1,26.5]],
            "crs":"http://www.opengis.net/def/crs/OGC/1.3/CRS84"}},
        "numberMatched":count,
        "links":[{"href":format!("/ogc/collections/{cat}/items"),"rel":"items",
            "type":"application/geo+json","title":"Features"},
            {"href":format!("/ogc/collections/{cat}"),"rel":"self",
            "type":"application/json"}]})
}
#[derive(Deserialize, Default)]
struct OgcQ {
    limit: Option<usize>, offset: Option<usize>, bbox: Option<String>,
    q: Option<String>, county: Option<String>, district: Option<String>,
}
fn ogc_filter(pts: Vec<Value>, cat: &str, q: &OgcQ) -> Vec<Value> {
    let pq = PointsQ { category: Some(cat.into()), county: q.county.clone(),
        district: q.district.clone(), q: q.q.clone(), limit: None };
    let bb = q.bbox.as_deref().and_then(parse_bbox);
    filter_points(pts, &pq).into_iter().filter(|p| in_bbox(p, bb)).collect()
}
async fn ogc_landing(State(app): State<App>) -> Json<Value> {
    touch(&app).await;
    Json(json!({"title":"Taiwan Water Hub OGC API - Features",
        "description":"Sixteen Taiwan water-resources categories as OGC collections. Cannot-judge categories are empty collections; absence never means safe/normal/compliant. Self-tested locally only, not certified; no OGC conformance is claimed.",
        "certification":"not_certified","conformance_claimed":false,
        "links":[
            {"href":"/ogc","rel":"self","type":"application/json"},
            {"href":"/ogc/conformance","rel":"conformance","type":"application/json"},
            {"href":"/ogc/collections","rel":"data","type":"application/json"},
            {"href":"/wfs?service=WFS&version=2.0.0&request=GetCapabilities","rel":"wfs","type":"application/xml"},
            {"href":"/wms?service=WMS&version=1.3.0&request=GetCapabilities","rel":"wms","type":"application/xml"}]}))
}
async fn ogc_conformance(State(app): State<App>) -> Json<Value> {
    touch(&app).await;
    Json(json!({"conformsTo":ogc_features::CONFORMANCE,"certification":"not_certified","conformance_claimed":false,"note_en":"conformsTo lists classes implemented and self-tested locally only; the official OGC conformance test suite has not been run and no certification is claimed.","note_zh":"conformsTo 僅列本機實作並自測之類別；未執行官方 OGC 符合性測試，不宣稱認證。"}))
}
async fn ogc_collections(State(app): State<App>) -> Json<Value> {
    touch(&app).await;
    let (pts, _) = build_points_cached(&app).await;
    let cols: Vec<Value> = CATEGORIES.iter().map(|c| collection_json(c,
        pts.iter().filter(|p| p["category"] == *c).count())).collect();
    Json(json!({"collections":cols,
        "links":[{"href":"/ogc/collections","rel":"self","type":"application/json"}]}))
}
async fn ogc_collection(State(app): State<App>, Path(id): Path<String>) -> Response {
    touch(&app).await;
    if !CATEGORIES.contains(&id.as_str()) {
        return (StatusCode::NOT_FOUND,
            Json(json!({"code":"NotFound","description":"unknown collection"}))).into_response();
    }
    let (pts, _) = build_points_cached(&app).await;
    let n = pts.iter().filter(|p| p["category"] == id.as_str()).count();
    Json(collection_json(&id, n)).into_response()
}
async fn ogc_items(State(app): State<App>, Path(id): Path<String>,
                   Query(q): Query<OgcQ>) -> Response {
    touch(&app).await;
    if !CATEGORIES.contains(&id.as_str()) {
        return (StatusCode::NOT_FOUND,
            Json(json!({"code":"NotFound","description":"unknown collection"}))).into_response();
    }
    let (pts, _) = build_points_cached(&app).await;
    let rows = ogc_filter(pts, &id, &q);
    let matched = rows.len();
    let limit = q.limit.unwrap_or(100).clamp(1, 1000);
    let offset = q.offset.unwrap_or(0);
    let page: Vec<Value> = rows.into_iter().skip(offset).take(limit)
        .map(|p| feature_geojson(&p)).collect();
    let returned = page.len();
    let mut links = vec![json!({"href":format!("/ogc/collections/{id}/items?limit={limit}&offset={offset}"),
        "rel":"self","type":"application/geo+json"})];
    if offset + returned < matched {
        links.push(json!({"href":format!("/ogc/collections/{id}/items?limit={limit}&offset={}",
            offset + returned),"rel":"next","type":"application/geo+json"}));
    }
    if offset > 0 {
        links.push(json!({"href":format!("/ogc/collections/{id}/items?limit={limit}&offset={}",
            offset.saturating_sub(limit)),"rel":"prev","type":"application/geo+json"}));
    }
    ([(header::CONTENT_TYPE, "application/geo+json")],
     Json(json!({"type":"FeatureCollection","features":page,
        "numberMatched":matched,"numberReturned":returned,"links":links}))).into_response()
}
async fn ogc_item(State(app): State<App>, Path((id, fid)): Path<(String, String)>) -> Response {
    touch(&app).await;
    let (pts, _) = build_points_cached(&app).await;
    match pts.iter().find(|p| p["category"] == id.as_str() && p["id"] == fid.as_str()) {
        Some(p) => ([(header::CONTENT_TYPE, "application/geo+json")],
                    Json(feature_geojson(p))).into_response(),
        None => (StatusCode::NOT_FOUND,
            Json(json!({"code":"NotFound","description":"unknown feature"}))).into_response(),
    }
}

// ---- Geo formats batch 1: STAC / MVT / GeoParquet / 3D Tiles -------
// src/geo_formats.rs vendored from taiwan-shared-crates geo-formats.
// Self-tested only, not certified; upstream license/extent unknowns
// are cannot_judge; cannot-judge categories stay empty, never faked.
fn geo_meta(cat: &str, pts: &[Value]) -> geo_formats::CollectionMeta {
    let (zh, en) = category_title(cat);
    let feats = geo_features(cat, pts);
    let mut m = geo_formats::CollectionMeta::new(
        cat,
        format!("{en} / {zh}"),
        format!("Taiwan water-resources category {en} ({zh}). Cannot-judge categories are empty; absence never means safe. / 台灣水資源類別 {zh}；無法判讀類別為空集合，無資料不代表安全。"),
    );
    m.bbox = geo_formats::features_bbox(&feats);
    m.item_count = Some(feats.len());
    m
}
fn geo_features(cat: &str, pts: &[Value]) -> Vec<Value> {
    pts.iter().filter(|p| p["category"] == cat).map(feature_geojson).collect()
}
fn geo_bbox_filter(features: Vec<Value>, bbox: &Option<String>) -> Result<Vec<Value>, Response> {
    let Some(raw) = bbox else { return Ok(features) };
    let bb = parse_bbox(raw).ok_or_else(|| {
        (StatusCode::BAD_REQUEST,
         Json(json!({"code": "InvalidParameterValue", "description": "invalid bbox, expected minLon,minLat,maxLon,maxLat", "judgeable": false})))
            .into_response()
    })?;
    Ok(features.into_iter().filter(|f| {
        f.get("geometry").and_then(geo_formats::geometry_bbox)
            .map(|b| geo_formats::bbox_intersects(b, [bb.0, bb.1, bb.2, bb.3]))
            .unwrap_or(false)
    }).collect())
}
fn geo_not_found(id: &str) -> Response {
    (StatusCode::NOT_FOUND,
     Json(json!({"code": "NotFound", "description": "unknown collection", "id": id, "judgeable": false})))
        .into_response()
}
fn geo_binary(content_type: &'static str, bytes: Vec<u8>, extra: Vec<(&'static str, String)>) -> Response {
    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, content_type.parse().unwrap());
    for (k, v) in extra {
        if let Ok(v) = v.parse() {
            headers.insert(header::HeaderName::from_static(k), v);
        }
    }
    (headers, bytes).into_response()
}
#[derive(Deserialize, Default)]
struct StacSearchQ {
    collections: Option<String>,
    bbox: Option<String>,
    limit: Option<usize>,
    offset: Option<usize>,
}
async fn stac_catalog_h(State(app): State<App>) -> Json<Value> {
    touch(&app).await;
    let (pts, _) = build_points_cached(&app).await;
    let metas: Vec<_> = CATEGORIES.iter().map(|c| geo_meta(c, &pts)).collect();
    Json(geo_formats::stac_catalog(
        "taiwan-water-hub",
        "Taiwan Water Hub STAC / 台灣水資源圖台 STAC 目錄",
        "Sixteen water-resources categories as STAC collections. Self-tested only, not certified; unknowns are cannot_judge. / 十六類水資源 STAC 集合；僅自測未認證，未知值 cannot_judge。",
        &metas,
    ))
}
async fn stac_collections_h(State(app): State<App>) -> Json<Value> {
    touch(&app).await;
    let (pts, _) = build_points_cached(&app).await;
    let metas: Vec<_> = CATEGORIES.iter().map(|c| geo_meta(c, &pts)).collect();
    Json(geo_formats::stac_collections(&metas))
}
async fn stac_collection_h(State(app): State<App>, Path(id): Path<String>) -> Response {
    touch(&app).await;
    if !CATEGORIES.contains(&id.as_str()) {
        return geo_not_found(&id);
    }
    let (pts, _) = build_points_cached(&app).await;
    Json(geo_formats::stac_collection(&geo_meta(&id, &pts))).into_response()
}
async fn stac_items_h(State(app): State<App>, Path(id): Path<String>, Query(q): Query<OgcQ>) -> Response {
    touch(&app).await;
    if !CATEGORIES.contains(&id.as_str()) {
        return geo_not_found(&id);
    }
    let (pts, _) = build_points_cached(&app).await;
    let rows = match geo_bbox_filter(geo_features(&id, &pts), &q.bbox) {
        Ok(r) => r,
        Err(e) => return e,
    };
    let matched = rows.len();
    let limit = q.limit.unwrap_or(100).clamp(1, 1000);
    let offset = q.offset.unwrap_or(0);
    let items: Vec<Value> = rows.into_iter().skip(offset).take(limit)
        .map(|f| geo_formats::stac_item(&f, &id)).collect();
    let next = (offset + items.len() < matched)
        .then(|| format!("/stac/collections/{id}/items?limit={limit}&offset={}", offset + items.len()));
    Json(geo_formats::stac_item_collection(
        items, matched, &format!("/stac/collections/{id}/items?limit={limit}&offset={offset}"), next,
    )).into_response()
}
async fn stac_search_h(State(app): State<App>, Query(q): Query<StacSearchQ>) -> Response {
    touch(&app).await;
    let (pts, _) = build_points_cached(&app).await;
    let wanted: Option<Vec<String>> = q.collections.as_ref()
        .map(|s| s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect());
    let mut rows: Vec<Value> = Vec::new();
    for cat in CATEGORIES {
        if wanted.as_ref().map(|w| !w.iter().any(|x| x == cat)).unwrap_or(false) {
            continue;
        }
        for f in geo_features(cat, &pts) {
            rows.push(geo_formats::stac_item(&f, cat));
        }
    }
    let rows = match geo_bbox_filter(rows, &q.bbox) {
        Ok(r) => r,
        Err(e) => return e,
    };
    let matched = rows.len();
    let limit = q.limit.unwrap_or(100).clamp(1, 1000);
    let offset = q.offset.unwrap_or(0);
    let items: Vec<Value> = rows.into_iter().skip(offset).take(limit).collect();
    let next = (offset + items.len() < matched)
        .then(|| format!("/stac/search?limit={limit}&offset={}", offset + items.len()));
    Json(geo_formats::stac_item_collection(
        items, matched, &format!("/stac/search?limit={limit}&offset={offset}"), next,
    )).into_response()
}
async fn tilejson_h(State(app): State<App>, Path(id): Path<String>) -> Response {
    touch(&app).await;
    if !CATEGORIES.contains(&id.as_str()) {
        return geo_not_found(&id);
    }
    let (pts, _) = build_points_cached(&app).await;
    let meta = geo_meta(&id, &pts);
    Json(geo_formats::tilejson(&id, &meta.title, meta.bbox)).into_response()
}

// ---- PMTiles v3 (batch1 2026-12-31) ----
// GET /pmtiles/{id}.pmtiles?max_zoom=10  single-file MVT archive,
// generated on demand; Range supported for pmtiles.js/MapLibre.
// GET /api/pmtiles  endpoint documentation + collection list.
// No geometry / too many tiles / bad zoom => cannot_judge JSON,
// never an empty or guessed archive.
#[derive(Deserialize, Default)]
struct PmtilesQ { max_zoom: Option<u32> }

fn pmtiles_cannot_judge(msg: &str) -> Response {
    (StatusCode::UNPROCESSABLE_ENTITY,
     Json(json!({"code": "cannot_judge", "judgeable": false, "status": "cannot_judge",
                 "description": msg})))
        .into_response()
}

fn pmtiles_archive(id: &str, features: &[Value], q: &PmtilesQ, headers: &HeaderMap) -> Response {
    let max_zoom = q.max_zoom.unwrap_or(pmtiles::PMTILES_DEFAULT_MAX_ZOOM);
    if max_zoom > pmtiles::PMTILES_MAX_ZOOM {
        return pmtiles_cannot_judge("max_zoom out of range (0-14); cannot_judge");
    }
    let Some(bbox) = geo_formats::features_bbox(features) else {
        return pmtiles_cannot_judge(
            "collection has no geometry to tile; cannot_judge (not empty/safe)");
    };
    let feat_bboxes: Vec<[f64; 4]> = features.iter()
        .filter_map(|f| f.get("geometry").and_then(geo_formats::geometry_bbox))
        .collect();
    let mut candidates = 0usize;
    for z in 0..=max_zoom {
        let (x0, y0, x1, y1) = pmtiles::tile_range(bbox, z);
        candidates += ((x1 - x0 + 1) * (y1 - y0 + 1)) as usize;
    }
    if candidates > pmtiles::PMTILES_MAX_TILES {
        return pmtiles_cannot_judge(
            "tile count would exceed cap; retry with a lower max_zoom; cannot_judge");
    }
    let mut tiles = Vec::new();
    for z in 0..=max_zoom {
        let (x0, y0, x1, y1) = pmtiles::tile_range(bbox, z);
        for x in x0..=x1 {
            for y in y0..=y1 {
                let Some(tb) = geo_formats::mercator_tile_bbox(z, x, y) else { continue };
                if !feat_bboxes.iter().any(|fb| geo_formats::bbox_intersects(*fb, tb)) {
                    continue;
                }
                if let Some(bytes) = geo_formats::encode_mvt(id, features, z, x, y) {
                    tiles.push((z, x, y, bytes));
                }
            }
        }
    }
    if tiles.is_empty() {
        return pmtiles_cannot_judge("no tiles generated; cannot_judge (not empty/safe)");
    }
    let metadata = json!({
        "name": id, "format": "pbf", "type": "overlay",
        "description": "Generated on demand from live collection features. \
            Features without geometry are excluded and never guessed; \
            missing data is cannot_judge, never safe. Not certified.",
        "vector_layers": [{"id": id, "fields": {}}],
        "languages": ["zh-TW", "en", "ja", "ko", "fr", "de"],
        "i18n_note": "Homepage main copy translated into six languages; \
            untranslated content remains zh-TW/en (partial, labelled in UI).",
    }).to_string();
    let archive = pmtiles::build_pmtiles(tiles, &metadata, bbox, 0, max_zoom);
    pmtiles::pmtiles_response(archive, &format!("{id}.pmtiles"), headers)
}

fn pmtiles_info_json(service: &str, collections: Vec<String>) -> Value {
    json!({
        "service": service,
        "format": "PMTiles v3 (MVT, uncompressed, generated on demand)",
        "endpoint": "/pmtiles/{collection}.pmtiles?max_zoom=10",
        "max_zoom_range": [0, pmtiles::PMTILES_MAX_ZOOM],
        "range_requests": "supported (single range, 206)",
        "collections": collections,
        "languages": ["zh-TW", "en", "ja", "ko", "fr", "de"],
        "limitations": "Features without geometry are excluded and never guessed; \
            no-geometry / over-cap requests return cannot_judge, never an empty \
            archive. Geometry is not clipped/simplified beyond the MVT encoder. \
            Self-tested locally only, not certified.",
        "judgeable": true,
    })
}

async fn pmtiles_h(State(app): State<App>, Path(id): Path<String>,
                   Query(q): Query<PmtilesQ>, headers: HeaderMap) -> Response {
    touch(&app).await;
    let id = id.strip_suffix(".pmtiles").unwrap_or(&id).to_string();
    if !CATEGORIES.contains(&id.as_str()) {
        return geo_not_found(&id);
    }
    let (pts, _) = build_points_cached(&app).await;
    pmtiles_archive(&id, &geo_features(&id, &pts), &q, &headers)
}
async fn pmtiles_info_h(State(app): State<App>) -> Json<Value> {
    touch(&app).await;
    Json(pmtiles_info_json("taiwan-water-hub",
        CATEGORIES.iter().map(|c| c.to_string()).collect()))
}

async fn tile_mvt_h(State(app): State<App>, Path((id, z, x, y)): Path<(String, u32, u32, String)>) -> Response {
    touch(&app).await;
    if !CATEGORIES.contains(&id.as_str()) {
        return geo_not_found(&id);
    }
    let Some(y) = y.strip_suffix(".mvt").and_then(|s| s.parse::<u32>().ok()) else {
        return (StatusCode::BAD_REQUEST,
                Json(json!({"code": "InvalidParameterValue", "description": "tile path must end .mvt with numeric y", "judgeable": false})))
            .into_response();
    };
    let (pts, _) = build_points_cached(&app).await;
    match geo_formats::encode_mvt(&id, &geo_features(&id, &pts), z, x, y) {
        Some(bytes) => geo_binary("application/vnd.mapbox-vector-tile", bytes, vec![]),
        None => (StatusCode::BAD_REQUEST,
                 Json(json!({"code": "InvalidParameterValue", "description": "z/x/y out of range (z 0-18)", "judgeable": false})))
            .into_response(),
    }
}
async fn geoparquet_h(State(app): State<App>, Path(id): Path<String>) -> Response {
    touch(&app).await;
    if !CATEGORIES.contains(&id.as_str()) {
        return geo_not_found(&id);
    }
    let (pts, _) = build_points_cached(&app).await;
    let mut feats = geo_features(&id, &pts);
    let truncated = feats.len() > 50_000;
    feats.truncate(50_000);
    let (bytes, written, excluded) = geo_formats::write_geoparquet(&feats);
    geo_binary("application/vnd.apache.parquet", bytes, vec![
        ("x-geoparquet-written", written.to_string()),
        ("x-geoparquet-excluded-no-geometry", excluded.to_string()),
        ("x-truncated", truncated.to_string()),
    ])
}
async fn tileset_h(State(app): State<App>, Path(id): Path<String>) -> Response {
    touch(&app).await;
    if !CATEGORIES.contains(&id.as_str()) {
        return geo_not_found(&id);
    }
    let (pts, _) = build_points_cached(&app).await;
    let feats = geo_features(&id, &pts);
    let count = feats.iter().filter(|f| f.pointer("/geometry/type").and_then(Value::as_str) == Some("Point")).count();
    Json(geo_formats::tileset_json(geo_formats::features_bbox(&feats), "points.glb", count)).into_response()
}
async fn glb_h(State(app): State<App>, Path(id): Path<String>) -> Response {
    touch(&app).await;
    if !CATEGORIES.contains(&id.as_str()) {
        return geo_not_found(&id);
    }
    let (pts, _) = build_points_cached(&app).await;
    let mut feats = geo_features(&id, &pts);
    feats.truncate(50_000);
    match geo_formats::glb_points(&feats) {
        Some(bytes) => geo_binary("model/gltf-binary", bytes, vec![]),
        None => (StatusCode::NOT_FOUND,
                 Json(json!({"code": "CannotJudge", "description": "no point features; no 3D content fabricated", "judgeable": false})))
            .into_response(),
    }
}

fn kv_lower(q: &HashMap<String, String>) -> HashMap<String, String> {
    q.iter().map(|(k, v)| (k.to_lowercase(), v.clone())).collect()
}
fn xml_response(body: String) -> Response {
    ([(header::CONTENT_TYPE, "application/xml; charset=utf-8")], body).into_response()
}
fn ows_exception(msg: &str) -> Response {
    (StatusCode::BAD_REQUEST, [(header::CONTENT_TYPE, "application/xml; charset=utf-8")],
     format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?><ows:ExceptionReport xmlns:ows=\"http://www.opengis.net/ows/1.1\" version=\"1.1.0\"><ows:Exception exceptionCode=\"InvalidParameterValue\"><ows:ExceptionText>{}</ows:ExceptionText></ows:Exception></ows:ExceptionReport>",
        xml_escape(msg))).into_response()
}
async fn wfs(State(app): State<App>, Query(raw): Query<HashMap<String, String>>) -> Response {
    touch(&app).await;
    let q = kv_lower(&raw);
    let req = q.get("request").map(|s| s.to_lowercase()).unwrap_or_default();
    match req.as_str() {
        "getcapabilities" => {
            let types: String = CATEGORIES.iter().map(|c| {
                let (zh, en) = category_title(c);
                format!("<FeatureType><Name>waterhub:{c}</Name><Title>{} / {}</Title><DefaultCRS>urn:ogc:def:crs:OGC:1.3:CRS84</DefaultCRS><WGS84BoundingBox><LowerCorner>118.0 21.0</LowerCorner><UpperCorner>122.1 26.5</UpperCorner></WGS84BoundingBox></FeatureType>",
                    xml_escape(en), xml_escape(zh))
            }).collect();
            xml_response(format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?><WFS_Capabilities xmlns=\"http://www.opengis.net/wfs/2.0\" xmlns:ows=\"http://www.opengis.net/ows/1.1\" xmlns:waterhub=\"https://github.com/thorughbred78ai-svg/taiwan-water-hub\" version=\"2.0.0\"><ows:ServiceIdentification><ows:Title>Taiwan Water Hub WFS</ows:Title><ows:Abstract>Sixteen Taiwan water-resources categories. Cannot-judge categories return zero features; absence never means safe.</ows:Abstract></ows:ServiceIdentification><ows:OperationsMetadata><ows:Operation name=\"GetCapabilities\"/><ows:Operation name=\"DescribeFeatureType\"/><ows:Operation name=\"GetFeature\"/></ows:OperationsMetadata><FeatureTypeList>{types}</FeatureTypeList></WFS_Capabilities>"))
        }
        "describefeaturetype" => xml_response(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><xsd:schema xmlns:xsd=\"http://www.w3.org/2001/XMLSchema\" xmlns:gml=\"http://www.opengis.net/gml/3.2\" targetNamespace=\"https://github.com/thorughbred78ai-svg/taiwan-water-hub\" elementFormDefault=\"qualified\"><xsd:element name=\"feature\" type=\"waterhub:FeatureType\" xmlns:waterhub=\"https://github.com/thorughbred78ai-svg/taiwan-water-hub\"/><xsd:complexType name=\"FeatureType\"><xsd:sequence><xsd:element name=\"geometry\" type=\"gml:PointPropertyType\" minOccurs=\"0\"/><xsd:element name=\"name\" type=\"xsd:string\"/><xsd:element name=\"category\" type=\"xsd:string\"/><xsd:element name=\"county\" type=\"xsd:string\"/><xsd:element name=\"district\" type=\"xsd:string\"/><xsd:element name=\"value\" type=\"xsd:double\" minOccurs=\"0\"/><xsd:element name=\"unit\" type=\"xsd:string\"/><xsd:element name=\"status\" type=\"xsd:string\"/><xsd:element name=\"observed_at\" type=\"xsd:string\"/></xsd:sequence></xsd:complexType></xsd:schema>".into()),
        "getfeature" => {
            let type_names = q.get("typenames").or_else(|| q.get("typename"))
                .cloned().unwrap_or_else(|| "all".into());
            let cats: Vec<String> = if type_names == "all" {
                CATEGORIES.iter().map(|s| s.to_string()).collect()
            } else {
                type_names.split(',').map(|t| t.trim().rsplit(':').next().unwrap_or("").to_string()).collect()
            };
            if cats.iter().any(|c| !CATEGORIES.contains(&c.as_str())) {
                return ows_exception("unknown typeNames");
            }
            let (pts, _) = build_points_cached(&app).await;
            let oq = OgcQ { limit: None, offset: None, bbox: q.get("bbox").cloned(),
                q: q.get("q").cloned(), county: q.get("county").cloned(),
                district: q.get("district").cloned() };
            let mut rows: Vec<Value> = Vec::new();
            for c in &cats { rows.extend(ogc_filter(pts.clone(), c, &oq)); }
            let matched = rows.len();
            let count = q.get("count").or_else(|| q.get("maxfeatures"))
                .and_then(|s| s.parse::<usize>().ok()).unwrap_or(1000).clamp(1, 10000);
            let start = q.get("startindex").and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
            let page: Vec<Value> = rows.into_iter().skip(start).take(count).collect();
            let fmt = q.get("outputformat").map(|s| s.to_lowercase()).unwrap_or_default();
            if fmt.contains("json") || fmt.contains("geojson") {
                let feats: Vec<Value> = page.iter().map(feature_geojson).collect();
                ([(header::CONTENT_TYPE, "application/geo+json")],
                 Json(json!({"type":"FeatureCollection","features":feats,
                    "numberMatched":matched,"numberReturned":feats.len()}))).into_response()
            } else {
                let members: String = page.iter().map(|p| {
                    let geom = match (p["lat"].as_f64(), p["lon"].as_f64()) {
                        (Some(lat), Some(lon)) => format!("<waterhub:geometry><gml:Point srsName=\"urn:ogc:def:crs:OGC:1.3:CRS84\"><gml:pos>{lon} {lat}</gml:pos></gml:Point></waterhub:geometry>"),
                        _ => String::new(),
                    };
                    let val = p["value"].as_f64().map(|v| format!("<waterhub:value>{v}</waterhub:value>")).unwrap_or_default();
                    format!("<wfs:member><waterhub:feature gml:id=\"{}\">{geom}<waterhub:name>{}</waterhub:name><waterhub:category>{}</waterhub:category><waterhub:county>{}</waterhub:county><waterhub:district>{}</waterhub:district>{val}<waterhub:unit>{}</waterhub:unit><waterhub:status>{}</waterhub:status><waterhub:observed_at>{}</waterhub:observed_at></waterhub:feature></wfs:member>",
                        xml_escape(p["id"].as_str().unwrap_or("")),
                        xml_escape(p["name"].as_str().unwrap_or("")),
                        xml_escape(p["category"].as_str().unwrap_or("")),
                        xml_escape(p["county"].as_str().unwrap_or("")),
                        xml_escape(p["district"].as_str().unwrap_or("")),
                        xml_escape(p["unit"].as_str().unwrap_or("")),
                        xml_escape(p["status"].as_str().unwrap_or("")),
                        xml_escape(p["observed_at"].as_str().unwrap_or("")))
                }).collect();
                xml_response(format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?><wfs:FeatureCollection xmlns:wfs=\"http://www.opengis.net/wfs/2.0\" xmlns:gml=\"http://www.opengis.net/gml/3.2\" xmlns:waterhub=\"https://github.com/thorughbred78ai-svg/taiwan-water-hub\" numberMatched=\"{matched}\" numberReturned=\"{}\">{members}</wfs:FeatureCollection>", page.len()))
            }
        }
        _ => ows_exception("unsupported WFS request"),
    }
}
fn wms_bbox(q: &HashMap<String, String>) -> Option<(f64, f64, f64, f64)> {
    let bb = parse_bbox(q.get("bbox")?)?;
    let crs = q.get("crs").or_else(|| q.get("srs")).map(|s| s.to_uppercase()).unwrap_or_default();
    // WMS 1.3.0 EPSG:4326 axis order is lat,lon; CRS:84 is lon,lat.
    if crs.contains("4326") { Some((bb.1, bb.0, bb.3, bb.2)) } else { Some(bb) }
}
fn wms_layers(q: &HashMap<String, String>) -> Vec<String> {
    let raw = q.get("layers").or_else(|| q.get("query_layers")).cloned().unwrap_or_else(|| "all".into());
    if raw == "all" { CATEGORIES.iter().map(|s| s.to_string()).collect() }
    else { raw.split(',').map(|t| t.trim().rsplit(':').next().unwrap_or("").to_string()).collect() }
}
async fn wms(State(app): State<App>, Query(raw): Query<HashMap<String, String>>) -> Response {
    touch(&app).await;
    let q = kv_lower(&raw);
    let req = q.get("request").map(|s| s.to_lowercase()).unwrap_or_default();
    match req.as_str() {
        "getcapabilities" => {
            let layers: String = CATEGORIES.iter().map(|c| {
                let (zh, en) = category_title(c);
                format!("<Layer queryable=\"1\"><Name>{c}</Name><Title>{} / {}</Title><CRS>EPSG:4326</CRS><CRS>CRS:84</CRS><EX_GeographicBoundingBox><westBoundLongitude>118.0</westBoundLongitude><eastBoundLongitude>122.1</eastBoundLongitude><southBoundLatitude>21.0</southBoundLatitude><northBoundLatitude>26.5</northBoundLatitude></EX_GeographicBoundingBox></Layer>",
                    xml_escape(en), xml_escape(zh))
            }).collect();
            xml_response(format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?><WMS_Capabilities xmlns=\"http://www.opengis.net/wms\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" version=\"1.3.0\"><Service><Name>WMS</Name><Title>Taiwan Water Hub WMS</Title><Abstract>Sixteen Taiwan water-resources categories as point layers. Cannot-judge categories render no points; absence never means safe.</Abstract></Service><Capability><Request><GetCapabilities><Format>text/xml</Format></GetCapabilities><GetMap><Format>image/svg+xml</Format><Format>image/bmp</Format></GetMap><GetFeatureInfo><Format>application/json</Format></GetFeatureInfo></Request><Exception><Format>XML</Format></Exception><Layer><Title>Taiwan Water Hub</Title><CRS>EPSG:4326</CRS><CRS>CRS:84</CRS>{layers}</Layer></Capability></WMS_Capabilities>"))
        }
        "getmap" | "getfeatureinfo" => {
            let cats = wms_layers(&q);
            if cats.iter().any(|c| !CATEGORIES.contains(&c.as_str())) {
                return ows_exception("unknown layers");
            }
            let Some(bb) = wms_bbox(&q) else { return ows_exception("invalid bbox") };
            let width = q.get("width").and_then(|s| s.parse::<usize>().ok()).unwrap_or(800).clamp(64, 2048);
            let height = q.get("height").and_then(|s| s.parse::<usize>().ok()).unwrap_or(600).clamp(64, 2048);
            let (pts, _) = build_points_cached(&app).await;
            let rows: Vec<Value> = pts.into_iter()
                .filter(|p| cats.iter().any(|c| p["category"] == c.as_str()) && in_bbox(p, Some(bb)))
                .collect();
            if req == "getfeatureinfo" {
                let px = q.get("i").or_else(|| q.get("x")).and_then(|s| s.parse::<f64>().ok()).unwrap_or(-1.0);
                let py = q.get("j").or_else(|| q.get("y")).and_then(|s| s.parse::<f64>().ok()).unwrap_or(-1.0);
                let mut best: Option<(f64, Value)> = None;
                for p in &rows {
                    let (lon, lat) = (p["lon"].as_f64().unwrap(), p["lat"].as_f64().unwrap());
                    let x = (lon - bb.0) / (bb.2 - bb.0) * width as f64;
                    let y = (bb.3 - lat) / (bb.3 - bb.1) * height as f64;
                    let d = ((x - px).powi(2) + (y - py).powi(2)).sqrt();
                    if d <= 12.0 && best.as_ref().map(|(bd, _)| d < *bd).unwrap_or(true) {
                        best = Some((d, feature_geojson(p)));
                    }
                }
                let feats: Vec<Value> = best.into_iter().map(|(_, f)| f).collect();
                return Json(json!({"type":"FeatureCollection","features":feats})).into_response();
            }
            let fmt = q.get("format").map(|s| s.to_lowercase()).unwrap_or_else(|| "image/svg+xml".into());
            if fmt.contains("bmp") {
                // 24-bit BMP point rendering (no image dependency).
                let row_bytes = ((width * 3 + 3) / 4) * 4;
                let img_size = row_bytes * height;
                let mut bmp = Vec::with_capacity(54 + img_size);
                bmp.extend_from_slice(b"BM");
                bmp.extend_from_slice(&((54 + img_size) as u32).to_le_bytes());
                bmp.extend_from_slice(&[0; 4]);
                bmp.extend_from_slice(&54u32.to_le_bytes());
                bmp.extend_from_slice(&40u32.to_le_bytes());
                bmp.extend_from_slice(&(width as i32).to_le_bytes());
                bmp.extend_from_slice(&(height as i32).to_le_bytes());
                bmp.extend_from_slice(&1u16.to_le_bytes());
                bmp.extend_from_slice(&24u16.to_le_bytes());
                bmp.extend_from_slice(&[0; 24]);
                bmp.extend_from_slice(&(img_size as u32).to_le_bytes());
                bmp.extend_from_slice(&[0; 16]);
                let mut pixels = vec![255u8; img_size];
                for p in &rows {
                    let (lon, lat) = (p["lon"].as_f64().unwrap(), p["lat"].as_f64().unwrap());
                    let cx = ((lon - bb.0) / (bb.2 - bb.0) * width as f64) as i32;
                    let cy = ((bb.3 - lat) / (bb.3 - bb.1) * height as f64) as i32;
                    for dy in -3..=3 { for dx in -3..=3 {
                        let (x, y) = (cx + dx, cy + dy);
                        if x >= 0 && y >= 0 && (x as usize) < width && (y as usize) < height
                            && dx * dx + dy * dy <= 9 {
                            let row = height - 1 - y as usize;
                            let i = row * row_bytes + x as usize * 3;
                            let (b, g, r) = if p["status"] == "ok" { (199, 132, 2) } else { (148, 163, 184) };
                            pixels[i] = b; pixels[i + 1] = g; pixels[i + 2] = r;
                        }
                    } }
                }
                bmp.extend_from_slice(&pixels);
                ([(header::CONTENT_TYPE, "image/bmp")], bmp).into_response()
            } else if fmt.contains("svg") {
                let circles: String = rows.iter().map(|p| {
                    let (lon, lat) = (p["lon"].as_f64().unwrap(), p["lat"].as_f64().unwrap());
                    let x = (lon - bb.0) / (bb.2 - bb.0) * width as f64;
                    let y = (bb.3 - lat) / (bb.3 - bb.1) * height as f64;
                    let fill = if p["status"] == "ok" { "#0284c7" } else { "#94a3b8" };
                    format!("<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"4\" fill=\"{fill}\"><title>{} ({})</title></circle>",
                        xml_escape(p["name"].as_str().unwrap_or("")),
                        xml_escape(p["category"].as_str().unwrap_or("")))
                }).collect();
                ([(header::CONTENT_TYPE, "image/svg+xml; charset=utf-8")],
                 format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?><svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\"><rect width=\"100%\" height=\"100%\" fill=\"#f0f9ff\"/>{circles}</svg>")).into_response()
            } else {
                ows_exception("unsupported format; use image/svg+xml or image/bmp")
            }
        }
        _ => ows_exception("unsupported WMS request"),
    }
}


// ---- v1.5.0 time series ----

#[derive(Deserialize, Default)]
struct TsQ {
    category: Option<String>, id: Option<String>, q: Option<String>,
    metric: Option<String>, limit: Option<usize>,
}
fn ts_stats(points: &[(String, Option<f64>)]) -> Value {
    let vals: Vec<f64> = points.iter().filter_map(|(_, v)| *v).collect();
    if vals.is_empty() {
        return json!({"count":points.len(),"with_value":0,"min":null,"max":null,
            "mean":null,"first":null,"last":null,"change":null,"change_pct":null,
            "trend":"cannot_judge"});
    }
    let min = vals.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = vals.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let mean = vals.iter().sum::<f64>() / vals.len() as f64;
    let (first, last) = (vals[0], vals[vals.len() - 1]);
    let change = last - first;
    json!({"count":points.len(),"with_value":vals.len(),
        "min":(min*1000.0).round()/1000.0,"max":(max*1000.0).round()/1000.0,
        "mean":(mean*1000.0).round()/1000.0,"first":first,"last":last,
        "change":(change*1000.0).round()/1000.0,
        "change_pct": if first != 0.0 { json!((change/first*1000.0).round()/10.0) } else { Value::Null },
        "trend": if change > 0.0 {"up"} else if change < 0.0 {"down"} else {"flat"}})
}
fn ts_response(category: &str, id: &str, name: &str, name_en: &str, metric: &str, unit: &str,
               points: Vec<(String, Option<f64>)>, source: &str,
               note_zh: &str, note_en: &str) -> Value {
    let stats = ts_stats(&points);
    let status = if stats["with_value"].as_u64().unwrap_or(0) >= 2 { "ok" } else { "cannot_judge" };
    let mut probe = json!({"category":category,"unit":unit,
        "value": if status == "ok" { json!(1) } else { Value::Null },
        "observed_at": points.last().map(|(t, _)| t.clone()).unwrap_or_default()});
    collector::annotate_point(&mut probe);
    json!({"status":status,"category":category,"id":id,"name":name,"name_en":name_en,
        "metric":metric,"unit":unit,"source":source,
        "schema":probe["schema"],"source_id":probe["source_id"],
        "evidence":probe["evidence"],"datum":probe["datum"],
        "unit_meta":probe["unit_meta"],"quality":probe["quality"],
        "note_zh":note_zh,"note_en":note_en,"stats":stats,
        "points":points.iter().map(|(t, v)| json!({"t":t,"value":v})).collect::<Vec<_>>()})
}
fn ts_cannot(category: &str, id: &str, name: &str, name_en: &str, metric: &str,
             note_zh: &str, note_en: &str, latest: Option<Value>) -> Value {
    let mut probe = json!({"category":category,"unit":"","value":Value::Null,"observed_at":""});
    collector::annotate_point(&mut probe);
    json!({"status":"cannot_judge","category":category,"id":id,"name":name,"name_en":name_en,
        "metric":metric,"unit":"","source":"","note_zh":note_zh,"note_en":note_en,
        "schema":probe["schema"],"source_id":probe["source_id"],
        "evidence":probe["evidence"],"datum":probe["datum"],
        "unit_meta":probe["unit_meta"],"quality":probe["quality"],
        "stats":ts_stats(&[]),"points":[],"latest":latest})
}
fn ts_catalog() -> Value {
    json!({"series":[
        {"category":"reservoir","id":"res-{identifier}|all","metrics":["storage_pct","water_level","effective_storage","inflow","outflow"],"resolution":"hourly, latest ~24 timestamps from WRA status feed"},
        {"category":"effluent","id":"eff-{datastreamId}","metrics":["discharge"],"resolution":"STA observation history, latest 200"},
        {"category":"sewer","id":"national","metrics":["treated","receiver","plants","power","bod","cod","ss","tan","ghg"],"resolution":"monthly (current year) + GHG annual"},
        {"category":"industrial_water","id":"area 1-5","metrics":["total","self_intake","tap"],"resolution":"annual, approved years only"},
        {"category":"domestic_water","id":"county zh/en/code","metrics":["per_capita","tap","self_intake"],"resolution":"annual, approved years only"},
        {"category":"tap_water","id":"county zh/en","metrics":["per_capita","consumption","population"],"resolution":"annual"},
        {"category":"desalination","id":"plant name (q)","metrics":["designed_capacity"],"resolution":"annual"},
        {"category":"desalination_plant","id":"plant name (q)","metrics":["actual_production","intake","brine","operation_days"],"resolution":"annual"},
        {"category":"river","id":"river-{stationId}","metrics":[],"resolution":"cannot_judge: IoW keyless feed exposes latest measurement only"},
        {"category":"groundwater","id":"groundwater-{stationId}","metrics":[],"resolution":"cannot_judge: IoW keyless feed exposes latest measurement only"}],
        "note":"cannot_judge history is never interpolated or derived from another variable"})
}
async fn build_timeseries(app: &App, q: &TsQ) -> Result<Value, (StatusCode, Value)> {
    let cat = q.category.clone().unwrap_or_default();
    if cat.is_empty() { return Ok(ts_catalog()); }
    if !CATEGORIES.contains(&cat.as_str()) {
        return Err((StatusCode::NOT_FOUND,
            json!({"code":"NotFound","description":"unknown category"})));
    }
    let id = q.id.clone().unwrap_or_default();
    let query = q.q.clone().unwrap_or_default();
    let metric = q.metric.clone().unwrap_or_default();
    let limit = q.limit.unwrap_or(500).clamp(2, 5000);
    let (pts, _) = build_points_cached(app).await;
    let find_point = |pts: &[Value]| -> Option<Value> {
        pts.iter().find(|p| p["category"] == cat.as_str()
            && ((!id.is_empty() && p["id"] == id.as_str())
                || (!query.is_empty() && (p["name"].as_str().unwrap_or("").contains(&query)
                    || p["name_en"].as_str().unwrap_or("").to_lowercase()
                        .contains(&query.to_lowercase())))))
            .cloned()
    };
    match cat.as_str() {
        "reservoir" => {
            let metric = if metric.is_empty() { "storage_pct".into() } else { metric };
            let (status_b, ops_b) = tokio::join!(
                fetch_cached(app, RES_STATUS), fetch_cached(app, RES_OPS));
            let rows: Vec<Value> = status_b.ok()
                .and_then(|(b, _, _)| serde_json::from_str::<Value>(&b).ok())
                .and_then(|v| v.as_array().cloned()).unwrap_or_default();
            let mut cap: HashMap<String, f64> = HashMap::new();
            if let Ok((b, _, _)) = ops_b {
                if let Ok(Value::Array(a)) = serde_json::from_str::<Value>(&b) {
                    for r in &a {
                        if let (Some(i), Some(c)) = (r["reservoiridentifier"].as_str(),
                                                     fnum(&r["capacity"])) {
                            cap.insert(i.into(), c);
                        }
                    }
                }
            }
            let field = match metric.as_str() {
                "water_level" => "waterlevel",
                "effective_storage" => "effectivewaterstoragecapacity",
                "inflow" => "inflowdischarge",
                "outflow" => "totaloutflow",
                _ => "",
            };
            let unit = match metric.as_str() {
                "storage_pct" => "%", "water_level" => "m",
                "effective_storage" => "10k m3", _ => "m3/s",
            };
            if (id.is_empty() || id == "all") && query.is_empty() {
                // mean storage rate across reservoirs per timestamp
                let mut by_t: HashMap<String, Vec<f64>> = HashMap::new();
                for r in &rows {
                    let rid = r["reservoiridentifier"].as_str().unwrap_or("");
                    let v = if metric == "storage_pct" {
                        match (fnum(&r["effectivewaterstoragecapacity"]), cap.get(rid)) {
                            (Some(e), Some(c)) if *c > 0.0 => Some(e / c * 100.0),
                            _ => None,
                        }
                    } else { fnum(&r[field]) };
                    if let (Some(t), Some(v)) = (r["observationtime"].as_str(), v) {
                        by_t.entry(t.into()).or_default().push(v);
                    }
                }
                let mut times: Vec<String> = by_t.keys().cloned().collect();
                times.sort();
                let points: Vec<(String, Option<f64>)> = times.into_iter().map(|t| {
                    let vs = &by_t[&t];
                    (t, Some((vs.iter().sum::<f64>() / vs.len() as f64 * 10.0).round() / 10.0))
                }).collect();
                return Ok(ts_response(&cat, "all", "全水庫平均", "All reservoirs (mean)", &metric, unit,
                    points, "WRA open-data reservoir status + daily operations capacity",
                    "全水庫平均（各時點有回報且容量對接者，回報座數不一會影響平均）；蓄水率=有效蓄水量/容量；近24小時逐時",
                    "Mean across reservoirs reporting at each timestamp with matched capacity (reporting set varies); storage rate = effective storage / capacity; hourly, latest ~24 timestamps"));
            }
            let point = find_point(&pts);
            let rid = point.as_ref().and_then(|p| p["id"].as_str())
                .map(|s| s.trim_start_matches("res-").to_string())
                .unwrap_or_else(|| id.trim_start_matches("res-").to_string());
            let name = point.as_ref().and_then(|p| p["name"].as_str()).unwrap_or(&rid).to_string();
            let name_en = point.as_ref().and_then(|p| p["name_en"].as_str()).unwrap_or("").to_string();
            let mut sel: Vec<&Value> = rows.iter()
                .filter(|r| r["reservoiridentifier"].as_str() == Some(rid.as_str())).collect();
            sel.sort_by_key(|r| r["observationtime"].as_str().unwrap_or("").to_string());
            let points: Vec<(String, Option<f64>)> = sel.iter().map(|r| {
                let v = if metric == "storage_pct" {
                    match (fnum(&r["effectivewaterstoragecapacity"]), cap.get(&rid)) {
                        (Some(e), Some(c)) if *c > 0.0 =>
                            Some((e / c * 1000.0).round() / 10.0),
                        _ => None,
                    }
                } else { fnum(&r[field]) };
                (r["observationtime"].as_str().unwrap_or("").into(), v)
            }).collect();
            Ok(ts_response(&cat, &format!("res-{rid}"), &name, &name_en, &metric, unit, points,
                "WRA open-data reservoir status + daily operations capacity",
                "近24小時逐時水情；蓄水率=有效蓄水量/每日營運容量，缺容量者無法判讀",
                "Hourly status, latest ~24 timestamps; storage rate = effective storage / daily capacity; missing capacity = cannot judge"))
        }
        "effluent" => {
            let point = find_point(&pts);
            let sid = point.as_ref().and_then(|p| p["id"].as_str())
                .map(|s| s.trim_start_matches("eff-").to_string())
                .unwrap_or_else(|| id.trim_start_matches("eff-").to_string());
            if sid.is_empty() || !sid.chars().all(|c| c.is_ascii_digit()) {
                return Ok(ts_cannot(&cat, &id, "", "", "discharge",
                    "請提供 id=eff-{datastreamId}（見 /api/points?category=effluent）",
                    "Provide id=eff-{datastreamId} (see /api/points?category=effluent)", point));
            }
            let url = format!("https://sta.colife.org.tw/STA_WaterResource_v2/v1.0/Datastreams({sid})/Observations?$orderby=phenomenonTime%20desc&$top={limit}");
            let mut points: Vec<(String, Option<f64>)> = Vec::new();
            if let Ok((b, _, _)) = fetch_cached(app, &url).await {
                if let Ok(v) = serde_json::from_str::<Value>(&b) {
                    if let Some(rows) = v["value"].as_array() {
                        for r in rows {
                            points.push((r["phenomenonTime"].as_str().unwrap_or("").into(),
                                         fnum(&r["result"])));
                        }
                    }
                }
            }
            points.reverse();
            let name = point.as_ref().and_then(|p| p["name"].as_str()).unwrap_or(&sid).to_string();
            Ok(ts_response(&cat, &format!("eff-{sid}"), &name, "", "discharge", "m3", points,
                "STA SensorThings wastewater-discharge observations (NLMA via NCHC CKAN wra04)",
                "污水放水量感測歷史觀測；放水量不等於放流水水質合格；測站新鮮度不一",
                "Wastewater-discharge sensor observation history; volume is not effluent-quality compliance; freshness varies"))
        }
        "sewer" => {
            let metric = if metric.is_empty() { "treated".into() } else { metric };
            if metric == "ghg" {
                let mut points = Vec::new();
                if let Ok((b, _, _)) = fetch_cached_sewer(app, SEWER_GHGI, None).await {
                    if let Ok(Value::Array(rows)) = serde_json::from_str::<Value>(&b) {
                        for r in &rows {
                            let y = r["Year"].as_str().unwrap_or("");
                            let roc: i64 = y.chars().filter(|c| c.is_ascii_digit())
                                .collect::<String>().parse().unwrap_or(0);
                            points.push((format!("{}", roc + 1911),
                                         snum(&r["STATotalEmissions"])));
                        }
                    }
                }
                points.sort_by(|a, b| a.0.cmp(&b.0));
                return Ok(ts_response(&cat, "national", "全國下水道溫室氣體", "National sewer GHG", "ghg",
                    "10k tCO2e/year", points, "NLMA sewer cloud GHG inventory",
                    "全國公共污水處理廠溫室氣體盤查年系列",
                    "National public wastewater plant GHG inventory, annual"));
            }
            let stats_b = fetch_cached_sewer(app, SEWER_STATS, None).await;
            let stats = stats_b.as_ref().ok().and_then(|(b, _, _)| parse_sewer_stats(b));
            let greg = stats.as_ref().and_then(|s| s["roc_year"].as_str())
                .and_then(|y| y.parse::<i64>().ok()).map(|y| y + 1911).unwrap_or(2026);
            let field = match metric.as_str() {
                "receiver" => "STAReceiver", "plants" => "STASewageCount",
                "power" => "STAPowerUse", "bod" => "STABOD", "cod" => "STACOD",
                "ss" => "STASS", "tan" => "STATAN", _ => "STATotalTreatedVolume",
            };
            let unit = match metric.as_str() {
                "receiver" => "10k households", "plants" => "plants",
                "power" => "10k kWh/month", "treated" => "10k t/day",
                _ => "t/month",
            };
            let mut points = Vec::new();
            let nos_url = format!("{SEWER_NOS}?year={greg}");
            if let Ok((b, _, _)) = fetch_cached_sewer(app, &nos_url, None).await {
                if let Ok(Value::Array(rows)) = serde_json::from_str::<Value>(&b) {
                    for r in &rows {
                        // YearMonth is ROC-labelled ("115年01月"); normalise
                        // to Gregorian YYYY-MM so EN mode shows no CJK.
                        let ym = r["YearMonth"].as_str().unwrap_or("");
                        let digits: Vec<i64> = ym.split(|c: char| !c.is_ascii_digit())
                            .filter(|x| !x.is_empty())
                            .filter_map(|x| x.parse().ok()).collect();
                        let label = if digits.len() >= 2 && digits[0] < 1000 {
                            format!("{}-{:02}", digits[0] + 1911, digits[1])
                        } else { ym.to_string() };
                        points.push((label, snum(&r[field])));
                    }
                }
            }
            Ok(ts_response(&cat, "national", "全國下水道統計", "National sewer statistics", &metric, unit,
                points, "NLMA sewer cloud monthly statistics",
                "全國公共污水處理廠月統計（當年度）；縣市普及率無法判讀",
                "National public wastewater plant monthly statistics (current year); county coverage cannot be judged"))
        }
        "industrial_water" | "domestic_water" | "tap_water"
        | "desalination" | "desalination_plant" => {
            let (url, def_metric) = match cat.as_str() {
                "industrial_water" => (INDUSTRIAL, "total"),
                "domestic_water" => (DOMESTIC, "per_capita"),
                "tap_water" => (TAP_WATER, "per_capita"),
                "desalination" => (DESAL, "designed_capacity"),
                _ => (DESAL_PLANT, "actual_production"),
            };
            let metric = if metric.is_empty() { def_metric.into() } else { metric };
            let rows: Vec<Value> = fetch_cached(app, url).await.ok()
                .and_then(|(b, _, _)| serde_json::from_str::<Value>(&b).ok())
                .and_then(|v| v.as_array().cloned()).unwrap_or_default();
            let point = find_point(&pts);
            // Resolve the series key from the matched point first (an
            // English-name query must not become the key), else id/q.
            let key = if let Some(p) = &point {
                    match cat.as_str() {
                        "industrial_water" => p["id"].as_str().unwrap_or("")
                            .rsplit('-').next().unwrap_or("").into(),
                        "domestic_water" => p["county"].as_str().unwrap_or("").into(),
                        "tap_water" => p["county"].as_str().unwrap_or("").into(),
                        _ => p["name"].as_str().unwrap_or("").into(),
                    }
                } else if !query.is_empty() { query.clone() } else { id.clone() };
            let mut points: Vec<(String, Option<f64>)> = Vec::new();
            let mut name = key.clone();
            for r in &rows {
                let (matches, year, value) = match cat.as_str() {
                    "industrial_water" => {
                        let area = r["area"].as_str().unwrap_or("");
                        let f = match metric.as_str() {
                            "self_intake" => "selfintakeconsumptionofwater",
                            "tap" => "tapconsumptionofwater",
                            _ => "totalconsumptionofwater",
                        };
                        (r["status"].as_str() == Some("2") && area == key,
                         r["year"].as_str().and_then(|y| y.parse::<i64>().ok()).map(|y| y + 1911),
                         fnum(&r[f]))
                    }
                    "domestic_water" => {
                        let code = r["countycode"].as_str().unwrap_or("");
                        let county = COUNTY_CODES.iter().find(|c| c.0 == code)
                            .map(|c| c.1).unwrap_or("");
                        let f = match metric.as_str() {
                            "tap" => "tapconsumptionofwater",
                            "self_intake" => "selfintakeconsumptionofwater",
                            _ => "thedailydomesticconsumptionofwaterperpersonn",
                        };
                        (r["status"].as_str() == Some("2")
                            && (county == key || code == key || county_en(county) == key),
                         r["year"].as_str().and_then(|y| y.parse::<i64>().ok()).map(|y| y + 1911),
                         fnum(&r[f]))
                    }
                    "tap_water" => {
                        let county = norm_county(r["executingunit"].as_str().unwrap_or(""));
                        let f = match metric.as_str() {
                            "consumption" => "consumptionofwater",
                            "population" => "populationserved",
                            _ => "thedailydomesticconsumptionofwaterperperson",
                        };
                        (county == key || county_en(&county) == key,
                         r["year"].as_str().and_then(|y| y.parse::<i64>().ok()),
                         fnum(&r[f]))
                    }
                    "desalination" => (
                        r["productionplant"].as_str().unwrap_or("").contains(&key) && !key.is_empty(),
                        r["year"].as_str().and_then(|y| y.parse::<i64>().ok()),
                        fnum(&r["designedcapacity"])),
                    _ => {
                        let f = match metric.as_str() {
                            "intake" => "seawaterintakecapacity",
                            "brine" => "outletcapacityofdensesalinewater",
                            "operation_days" => "actualoperationtime",
                            _ => "actualwaterrelease",
                        };
                        (r["produntionplant"].as_str().unwrap_or("").contains(&key) && !key.is_empty(),
                         r["year"].as_str().and_then(|y| y.parse::<i64>().ok()),
                         fnum(&r[f]))
                    }
                };
                if matches {
                    if let Some(y) = year { points.push((y.to_string(), value)); }
                    if cat == "desalination" {
                        name = r["productionplant"].as_str().unwrap_or(&key).into();
                    } else if cat == "desalination_plant" {
                        name = r["produntionplant"].as_str().unwrap_or(&key).into();
                    }
                }
            }
            points.sort_by(|a, b| a.0.cmp(&b.0));
            points.dedup_by(|a, b| a.0 == b.0);
            // Bilingual series name even when resolved by code/county key
            // (plant proper nouns keep name_en empty -> zh shown in EN).
            let (name, name_en) = match cat.as_str() {
                "industrial_water" => {
                    let (zh, en) = match key.as_str() {
                        "1" => ("北部", "Northern"), "2" => ("中部", "Central"),
                        "3" => ("南部", "Southern"), "4" => ("東部", "Eastern"),
                        _ => ("其他（含離島）", "Other (incl. offshore islands)"),
                    };
                    (format!("{zh}工業用水（區域彙總）"),
                     format!("{en} industrial water use (regional aggregate)"))
                }
                "domestic_water" | "tap_water" => {
                    let county = COUNTIES.iter()
                        .find(|c| c.0 == key || c.1 == key).map(|c| c.0)
                        .or_else(|| COUNTY_CODES.iter().find(|c| c.0 == key).map(|c| c.1))
                        .unwrap_or("");
                    if county.is_empty() {
                        (name, point.as_ref().and_then(|p| p["name_en"].as_str())
                            .unwrap_or("").to_string())
                    } else if cat == "domestic_water" {
                        (format!("{county}生活用水"),
                         format!("{} domestic water", county_en(county)))
                    } else {
                        (format!("{county}自來水生活用水"),
                         format!("{} tap-water domestic use", county_en(county)))
                    }
                }
                _ => (name, String::new()),
            };
            let unit = match (cat.as_str(), metric.as_str()) {
                ("industrial_water", _) => "million m3/year",
                ("domestic_water", "per_capita") | ("tap_water", "per_capita") => "L/person/day",
                ("domestic_water", _) => "1000 m3/year",
                ("tap_water", "consumption") => "m3/year",
                ("tap_water", _) => "persons",
                ("desalination", _) => "unit not stated in dataset",
                ("desalination_plant", "operation_days") => "days/year",
                _ => "10k m3/year",
            };
            Ok(ts_response(&cat, &key, &name, &name_en, &metric, unit, points,
                "WRA open data annual series (see /api/sources for dataset)",
                "年度系列（核定年/最新年報）；非即時，勿與即時值混加；工業/生活用水為統計估算",
                "Annual series (approved/report years); not realtime, do not mix with realtime values; industrial/domestic are statistical estimates"))
        }
        _ => {
            let point = find_point(&pts);
            let (nz, ne) = match cat.as_str() {
                "river" | "groundwater" => (
                    "IoW 免金鑰 feed 僅提供最新量測，無歷史序列，歷史趨勢無法判讀（不內插、不由其他變數推算）",
                    "The keyless IoW feed exposes only the latest measurement; history cannot be judged (never interpolated or derived)"),
                "river_flow" => (
                    "即時流量無免金鑰資料，流量歷史無法判讀（不由水位推算）",
                    "No keyless realtime flow data; flow history cannot be judged (not derived from water level)"),
                _ => (
                    "此類別無免金鑰歷史序列，無法判讀",
                    "No keyless historical series for this category; cannot judge"),
            };
            let pname = point.as_ref().and_then(|p| p["name"].as_str())
                .unwrap_or("").to_string();
            let pname_en = point.as_ref().and_then(|p| p["name_en"].as_str())
                .unwrap_or("").to_string();
            Ok(ts_cannot(&cat, &id, &pname, &pname_en, &metric, nz, ne, point))
        }
    }
}
async fn api_timeseries(State(app): State<App>, Query(q): Query<TsQ>) -> Response {
    touch(&app).await;
    match build_timeseries(&app, &q).await {
        Ok(v) => Json(v).into_response(),
        Err((code, v)) => (code, Json(v)).into_response(),
    }
}
async fn api_timeseries_csv(State(app): State<App>, Query(q): Query<TsQ>) -> Response {
    touch(&app).await;
    match build_timeseries(&app, &q).await {
        Ok(v) => {
            let mut out = String::from("\u{feff}t,value\n");
            if let Some(rows) = v["points"].as_array() {
                for r in rows {
                    out.push_str(&format!("{},{}\n",
                        r["t"].as_str().unwrap_or(""),
                        r["value"].as_f64().map(|x| x.to_string()).unwrap_or_default()));
                }
            }
            ([(header::CONTENT_TYPE, "text/csv; charset=utf-8")], out).into_response()
        }
        Err((code, v)) => (code, Json(v)).into_response(),
    }
}


// ---- v1.6.0 drought / flood indicators ----

fn storage_band(pct: f64) -> &'static str {
    if pct < 20.0 { "severe_low" }
    else if pct < 40.0 { "low" }
    else if pct < 60.0 { "watch" }
    else if pct < 80.0 { "moderate" }
    else { "high" }
}
fn median(mut vals: Vec<f64>) -> Option<f64> {
    if vals.is_empty() { return None; }
    vals.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = vals.len();
    Some(if n % 2 == 1 { vals[n / 2] } else { (vals[n / 2 - 1] + vals[n / 2]) / 2.0 })
}
fn percentile(mut vals: Vec<f64>, q: f64) -> Option<f64> {
    if vals.is_empty() { return None; }
    vals.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let idx = ((vals.len() - 1) as f64 * q).round() as usize;
    Some(vals[idx])
}
/// Parse "2026-12-27T08:00:00Z" / "+08:00" / "2026-12-27 08:00" to epoch
/// seconds (days-from-civil). None when unparsable.
fn parse_iso_epoch(s: &str) -> Option<i64> {
    let s = s.trim();
    if s.len() < 16 { return None; }
    let num = |a: usize, b: usize| s.get(a..b)?.parse::<i64>().ok();
    let (y, mo, d) = (num(0, 4)?, num(5, 7)?, num(8, 10)?);
    let (h, mi) = (num(11, 13)?, num(14, 16)?);
    let sec = num(17, 19).unwrap_or(0);
    let mut offset = 8 * 3600i64; // naive timestamps treated as Asia/Taipei
    if s.ends_with('Z') { offset = 0; }
    else if let Some(pos) = s.rfind(['+', '-']) {
        if pos > 10 {
            if let (Some(oh), Some(om)) = (s.get(pos + 1..pos + 3).and_then(|v| v.parse::<i64>().ok()),
                                           s.get(pos + 4..pos + 6).and_then(|v| v.parse::<i64>().ok())) {
                offset = (oh * 3600 + om * 60) * if s.as_bytes()[pos] == b'-' { -1 } else { 1 };
            }
        }
    }
    let yy = if mo <= 2 { y - 1 } else { y };
    let era = if yy >= 0 { yy } else { yy - 399 } / 400;
    let yoe = yy - era * 400;
    let mp = (mo + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    Some(days * 86400 + h * 3600 + mi * 60 + sec - offset)
}
// ---- v1.7.0 SPI (Open-Meteo ERA5) + flood warning levels (WRA) ----

fn days_in_month(y: i64, m: i64) -> i64 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 { 29 } else { 28 },
        _ => 30,
    }
}
/// (year, month, day) in Asia/Taipei for an epoch second.
fn taipei_ymd(epoch: i64) -> (i64, i64, i64) {
    let days = (epoch + 8 * 3600).div_euclid(86400);
    // civil-from-days (Howard Hinnant)
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}
fn shift_month(y: i64, m: i64, delta: i64) -> (i64, i64) {
    let t = y * 12 + (m - 1) + delta;
    (t.div_euclid(12), t.rem_euclid(12) + 1)
}
/// Monthly precipitation sums from an Open-Meteo archive body:
/// (year, month) -> (sum_mm, non-null day count).
fn monthly_precip(body: &str) -> HashMap<(i64, i64), (f64, i64)> {
    let mut out: HashMap<(i64, i64), (f64, i64)> = HashMap::new();
    let Ok(v) = serde_json::from_str::<Value>(body) else { return out };
    let (Some(times), Some(vals)) = (v["daily"]["time"].as_array(),
        v["daily"]["precipitation_sum"].as_array()) else { return out };
    for (t, val) in times.iter().zip(vals.iter()) {
        let Some(t) = t.as_str() else { continue };
        let (Ok(y), Ok(m)) = (t.get(0..4).unwrap_or("").parse::<i64>(),
                              t.get(5..7).unwrap_or("").parse::<i64>()) else { continue };
        if let Some(x) = val.as_f64() {
            if x.is_finite() && x >= 0.0 {
                let e = out.entry((y, m)).or_default();
                e.0 += x; e.1 += 1;
            }
        }
    }
    out
}
/// Sum of `months` calendar months ending at (y, m); None unless every
/// month is fully covered (no missing/null days).
fn window_rain(monthly: &HashMap<(i64, i64), (f64, i64)>,
               y: i64, m: i64, months: i64) -> Option<f64> {
    let mut sum = 0.0;
    for i in 0..months {
        let (yy, mm) = shift_month(y, m, -i);
        let (s, n) = monthly.get(&(yy, mm))?;
        if *n != days_in_month(yy, mm) { return None; }
        sum += s;
    }
    Some(sum)
}
fn ln_gamma(mut x: f64) -> f64 {
    // Lanczos approximation (g=7).
    const C: [f64; 9] = [0.99999999999980993, 676.5203681218851,
        -1259.1392167224028, 771.32342877765313, -176.61502916214059,
        12.507343278686905, -0.13857109526572012, 9.984369578019572e-6,
        1.5056327351493116e-7];
    if x < 0.5 {
        return (std::f64::consts::PI / (std::f64::consts::PI * x).sin()).ln()
            - ln_gamma(1.0 - x);
    }
    x -= 1.0;
    let mut a = C[0];
    for (i, c) in C.iter().enumerate().skip(1) { a += c / (x + i as f64); }
    let t = x + 7.5;
    0.5 * (2.0 * std::f64::consts::PI).ln() + (x + 0.5) * t.ln() - t + a.ln()
}
/// Regularised lower incomplete gamma P(a, x) (series / continued
/// fraction, Numerical Recipes gammp).
fn gamma_p(a: f64, x: f64) -> f64 {
    if x <= 0.0 { return 0.0; }
    if x < a + 1.0 {
        let (mut ap, mut sum, mut del) = (a, 1.0 / a, 1.0 / a);
        for _ in 0..1000 {
            ap += 1.0; del *= x / ap; sum += del;
            if del.abs() < sum.abs() * 1e-15 { break; }
        }
        (sum * (-x + a * x.ln() - ln_gamma(a)).exp()).clamp(0.0, 1.0)
    } else {
        let (mut b, mut c) = (x + 1.0 - a, 1e300);
        let mut d = 1.0 / b;
        let mut h = d;
        for i in 1..1000 {
            let an = -(i as f64) * (i as f64 - a);
            b += 2.0;
            d = an * d + b; if d.abs() < 1e-300 { d = 1e-300; }
            c = b + an / c; if c.abs() < 1e-300 { c = 1e-300; }
            d = 1.0 / d;
            let del = d * c; h *= del;
            if (del - 1.0).abs() < 1e-15 { break; }
        }
        (1.0 - (-x + a * x.ln() - ln_gamma(a)).exp() * h).clamp(0.0, 1.0)
    }
}
/// Inverse standard-normal CDF (Acklam's rational approximation).
fn norm_inv(p: f64) -> f64 {
    let p = p.clamp(1e-10, 1.0 - 1e-10);
    const A: [f64; 6] = [-3.969683028665376e+01, 2.209460984245205e+02,
        -2.759285104469687e+02, 1.383577518672690e+02,
        -3.066479806614716e+01, 2.506628277459239e+00];
    const B: [f64; 5] = [-5.447609879822406e+01, 1.615858368580409e+02,
        -1.556989798598866e+02, 6.680131188771972e+01,
        -1.328068155288572e+01];
    const C: [f64; 6] = [-7.784894002430293e-03, -3.223964580411365e-01,
        -2.400758277161838e+00, -2.549732539343734e+00,
        4.374664141464968e+00, 2.938163982698783e+00];
    const D: [f64; 4] = [7.784695709041462e-03, 3.224671290700398e-01,
        2.445134137142996e+00, 3.754408661907416e+00];
    let (plow, phigh) = (0.02425, 1.0 - 0.02425);
    if p < plow {
        let q = (-2.0 * p.ln()).sqrt();
        (((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    } else if p > phigh {
        let q = (-2.0 * (1.0 - p).ln()).sqrt();
        -(((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    } else {
        let q = p - 0.5; let r = q * q;
        (((((A[0] * r + A[1]) * r + A[2]) * r + A[3]) * r + A[4]) * r + A[5]) * q
            / (((((B[0] * r + B[1]) * r + B[2]) * r + B[3]) * r + B[4]) * r + 1.0)
    }
}
/// SPI from a baseline sample: gamma fit on positive values (Thom
/// approximation to maximum likelihood), zero-rain probability q
/// mixed in: H(x) = q + (1-q) * G(x); SPI = Phi^-1(H).
/// Returns (spi, alpha, beta, q).
fn spi_from_baseline(baseline: &[f64], current: f64) -> Option<(f64, f64, f64, f64)> {
    if baseline.len() < 20 || !current.is_finite() || current < 0.0 { return None; }
    let pos: Vec<f64> = baseline.iter().cloned().filter(|x| *x > 0.0).collect();
    if pos.len() < 10 { return None; }
    let q = 1.0 - pos.len() as f64 / baseline.len() as f64;
    let mean = pos.iter().sum::<f64>() / pos.len() as f64;
    let a_stat = mean.ln() - pos.iter().map(|x| x.ln()).sum::<f64>() / pos.len() as f64;
    if !(a_stat > 0.0) || !mean.is_finite() { return None; }
    let alpha = (1.0 + (1.0 + 4.0 * a_stat / 3.0).sqrt()) / (4.0 * a_stat);
    let beta = mean / alpha;
    let h = if current <= 0.0 { q } else { q + (1.0 - q) * gamma_p(alpha, current / beta) };
    let spi = norm_inv(h.clamp(0.001, 0.999));
    Some(((spi * 100.0).round() / 100.0, alpha, beta, q))
}
fn spi_class(spi: f64) -> (&'static str, &'static str) {
    if spi >= 2.0 { ("極端潮濕", "extremely wet") }
    else if spi >= 1.5 { ("非常潮濕", "very wet") }
    else if spi >= 1.0 { ("中度潮濕", "moderately wet") }
    else if spi > -1.0 { ("接近正常", "near normal") }
    else if spi > -1.5 { ("中度乾旱", "moderately dry") }
    else if spi > -2.0 { ("嚴重乾旱", "severely dry") }
    else { ("極端乾旱", "extremely dry") }
}
fn round1(x: f64) -> f64 { (x * 10.0).round() / 10.0 }

async fn build_spi(app: &App) -> Value {
    {
        let c = app.spi_cache.lock().unwrap();
        if let Some((t, v)) = &*c {
            if t.elapsed().as_secs() < 86400 {
                let mut v = v.clone();
                v["cache_age_secs"] = json!(t.elapsed().as_secs());
                return v;
            }
        }
    }
    let (ty, tm, _) = taipei_ymd(now_epoch());
    let (mut end_y, mut end_m) = shift_month(ty, tm, -1); // latest complete month
    let end_date = format!("{end_y:04}-{end_m:02}-{:02}", days_in_month(end_y, end_m));
    // Fetch all five points in parallel (36 years daily each).
    let mut set = tokio::task::JoinSet::new();
    for (i, pt) in SPI_POINTS.iter().enumerate() {
        let url = format!("https://archive-api.open-meteo.com/v1/archive?latitude={}&longitude={}&start_date=1991-01-01&end_date={end_date}&daily=precipitation_sum&timezone=Asia%2FTaipei", pt.5, pt.6);
        set.spawn(async move { (i, curl_text(&url).await) });
    }
    let mut bodies: Vec<Option<String>> = vec![None; SPI_POINTS.len()];
    let mut errors: Vec<Option<String>> = vec![None; SPI_POINTS.len()];
    while let Some(r) = set.join_next().await {
        if let Ok((i, res)) = r {
            match res { Ok(b) => bodies[i] = Some(b), Err(e) => errors[i] = Some(e) }
        }
    }
    let monthlies: Vec<Option<HashMap<(i64, i64), (f64, i64)>>> = bodies.iter()
        .map(|b| b.as_ref().map(|b| monthly_precip(b))
            .filter(|m| !m.is_empty())).collect();
    // Step back if ERA5 has not published the latest complete month yet.
    for _ in 0..6 {
        let ok = monthlies.iter().flatten()
            .all(|m| window_rain(m, end_y, end_m, 3).is_some());
        if ok || monthlies.iter().all(|m| m.is_none()) { break; }
        (end_y, end_m) = shift_month(end_y, end_m, -1);
    }
    let mut points = Vec::new();
    let mut ok_points = 0usize;
    for (i, pt) in SPI_POINTS.iter().enumerate() {
        let (id, zh, en, rzh, ren, lat, lon) = *pt;
        let mut scales = serde_json::Map::new();
        let mut primary: Option<Value> = None;
        if let Some(monthly) = &monthlies[i] {
            for months in [1i64, 3, 6] {
                let baseline: Vec<f64> = (1991..=2020)
                    .filter_map(|y| window_rain(monthly, y, end_m, months)).collect();
                let current = window_rain(monthly, end_y, end_m, months);
                if let (Some(cur), Some((spi, alpha, beta, q))) =
                    (current, current.and_then(|c| spi_from_baseline(&baseline, c))) {
                    let (sy, sm) = shift_month(end_y, end_m, -(months - 1));
                    let (czh, cen) = spi_class(spi);
                    let entry = json!({"spi":spi,"class_zh":czh,"class_en":cen,
                        "rain_mm":round1(cur),
                        "period":format!("{sy:04}-{sm:02}..{end_y:04}-{end_m:02}"),
                        "baseline":format!("1991-2020 same {months}-month window ending month {end_m:02}"),
                        "baseline_mean_mm":round1(baseline.iter().sum::<f64>() / baseline.len() as f64),
                        "baseline_n":baseline.len(),
                        "gamma_alpha":(alpha*1000.0).round()/1000.0,
                        "gamma_beta":(beta*1000.0).round()/1000.0,
                        "zero_probability":(q*1000.0).round()/1000.0});
                    if months == 3 { primary = Some(entry.clone()); }
                    scales.insert(format!("spi_{months}"), entry);
                }
            }
        }
        let grid = bodies[i].as_ref()
            .and_then(|b| serde_json::from_str::<Value>(b).ok())
            .map(|v| (v["latitude"].clone(), v["longitude"].clone()));
        let mut p = json!({"id":id,"name_zh":zh,"name_en":en,
            "region_zh":rzh,"region_en":ren,"lat":lat,"lon":lon,
            "grid_lat":grid.as_ref().map(|g| g.0.clone()).unwrap_or(Value::Null),
            "grid_lon":grid.as_ref().map(|g| g.1.clone()).unwrap_or(Value::Null),
            "status": if primary.is_some() {"ok"} else {"cannot_judge"},
            "error": errors[i], "scales": scales});
        if let Some(pr) = &primary {
            ok_points += 1;
            p["spi"] = pr["spi"].clone();
            p["class_zh"] = pr["class_zh"].clone();
            p["class_en"] = pr["class_en"].clone();
            p["rain_mm"] = pr["rain_mm"].clone();
            p["period"] = pr["period"].clone();
            p["baseline"] = pr["baseline"].clone();
            p["baseline_mean_mm"] = pr["baseline_mean_mm"].clone();
        } else {
            p["spi"] = Value::Null; p["rain_mm"] = Value::Null;
            p["period"] = json!(format!("..{end_y:04}-{end_m:02}"));
            p["baseline"] = json!("1991-2020 same 3-month window");
        }
        points.push(p);
    }
    let mut result = json!({
        "status": if ok_points > 0 { "ok" } else { "cannot_judge" },
        "scale": "SPI-3 (primary); SPI-1/SPI-6 in scales",
        "period": points.iter().find(|p| p["status"] == "ok")
            .map(|p| p["period"].clone()).unwrap_or(Value::Null),
        "baseline": "1991-2020, same calendar window each year (30 samples)",
        "method": "gamma fit on positive baseline sums (Thom approximation to MLE), zero-rain probability mixed in, CDF -> standard normal (Acklam inverse)",
        "method_zh": "基準期同窗雨量和以 gamma 分布擬合（Thom 近似 MLE，混入零雨機率），CDF 轉標準常態得 SPI",
        "source": "Open-Meteo ERA5 archive daily precipitation_sum (keyless)",
        "note_zh": "ERA5 再分析資料（Open-Meteo），非中央氣象署官方觀測；代表點網格雨量非縣市平均；本 SPI 非官方乾旱警戒，正式資訊以氣象署/水利署公告為準；抓不到或月份不完整時標無法判讀，不假造",
        "note_en": "ERA5 reanalysis via Open-Meteo, not official CWA observation; representative grid points, not county averages; this SPI is not an official drought warning — official CWA/WRA notices prevail; missing/incomplete months are cannot-judge, never fabricated",
        "points": points, "cache_age_secs": 0});
    {
        // SPI is model/reanalysis evidence, never an observation.
        let mut probe = json!({"category":"spi","unit":"mm",
            "value": if ok_points > 0 { json!(1) } else { Value::Null },
            "observed_at": result["period"].as_str().unwrap_or("")});
        collector::annotate_point(&mut probe);
        result["schema"] = probe["schema"].clone();
        result["source_id"] = probe["source_id"].clone();
        result["evidence"] = probe["evidence"].clone();
        result["datum"] = probe["datum"].clone();
        result["unit_meta"] = json!({"symbol":"SPI (dimensionless); rain_mm in mm",
            "name_zh":"SPI 無因次；rain_mm 毫米","name_en":"SPI dimensionless; rain_mm in mm",
            "si_equivalent":"1; mm","stated":true});
        result["quality"] = probe["quality"].clone();
    }
    if result["status"] == "ok" {
        *app.spi_cache.lock().unwrap() = Some((Instant::now(), result.clone()));
        result
    } else {
        // Serve a stale cached result rather than nothing, labelled.
        let c = app.spi_cache.lock().unwrap();
        if let Some((t, v)) = &*c {
            let mut v = v.clone();
            v["stale"] = json!(true);
            v["cache_age_secs"] = json!(t.elapsed().as_secs());
            return v;
        }
        result
    }
}

/// Normalise a station/basin name for matching: drop parenthetical
/// suffixes and -NB (NB-IoT duplicate sensor) suffix, whitespace,
/// full-width forms, and common variant characters.
fn norm_station(s: &str) -> String {
    let mut t = String::new();
    let mut depth = 0i32;
    for c in s.chars() {
        match c {
            '(' | '（' => depth += 1,
            ')' | '）' => depth = (depth - 1).max(0),
            _ if depth > 0 => {}
            '０'..='９' => t.push((b'0' + (c as u32 - '０' as u32) as u8) as char),
            'Ａ'..='Ｚ' => t.push((b'A' + (c as u32 - 'Ａ' as u32) as u8) as char),
            'ａ'..='ｚ' => t.push((b'a' + (c as u32 - 'ａ' as u32) as u8) as char),
            '－' => t.push('-'),
            c if c.is_whitespace() => {}
            '臺' => t.push('台'),
            '巖' => t.push('岩'),
            '裡' | '裏' => t.push('里'),
            '峯' => t.push('峰'),
            '汙' | '汚' => t.push('污'),
            c => t.push(c),
        }
    }
    if let Some(stripped) = t.strip_suffix("-NB") { t = stripped.to_string(); }
    t
}
/// Warning level for a value against level1/2/3 thresholds (any may be
/// unset in the dataset; "none" = below the lowest set threshold).
fn flood_level(value: f64, t1: Option<f64>, t2: Option<f64>, t3: Option<f64>)
    -> &'static str {
    if t1.map(|t| value >= t).unwrap_or(false) { "level1" }
    else if t2.map(|t| value >= t).unwrap_or(false) { "level2" }
    else if t3.map(|t| value >= t).unwrap_or(false) { "level3" }
    else { "none" }
}

async fn build_flood(app: &App, now: i64) -> Value {
    let (threshold_b, river_b) = tokio::join!(
        fetch_cached(app, FLOOD_THRESHOLDS), fetch_cached(app, IOW_RIVER));
    let thresholds: Vec<Value> = threshold_b.as_ref().ok()
        .and_then(|(b, _, _)| serde_json::from_str::<Value>(b).ok())
        .and_then(|v| v.as_array().cloned()).unwrap_or_default();
    let river: Vec<Value> = river_b.as_ref().ok()
        .and_then(|(b, _, _)| serde_json::from_str::<Value>(b).ok())
        .and_then(|v| v.as_array().cloned()).unwrap_or_default();
    let mut by_name: HashMap<String, Vec<&Value>> = HashMap::new();
    for s in &river {
        by_name.entry(norm_station(s["Name"].as_str().unwrap_or("")))
            .or_default().push(s);
    }
    let (mut matched, mut unmatched, mut ambiguous, mut no_value,
         mut stale_cannot, mut judged, mut stale_over_3h, mut variant_judged)
        = (0, 0, 0, 0, 0, 0, 0, 0);
    let mut level_counts: HashMap<&str, usize> = HashMap::new();
    let mut alerts: Vec<Value> = Vec::new();
    let mut unmatched_names: Vec<Value> = Vec::new();
    for r in &thresholds {
        let name = r["水位站名"].as_str().unwrap_or("");
        let basin = r["流域名稱"].as_str().unwrap_or("");
        let river_name = r["河川名稱"].as_str().unwrap_or("");
        let (t1, t2, t3) = (fnum(&r["一級警戒水位"]), fnum(&r["二級警戒水位"]),
                            fnum(&r["三級警戒水位"]));
        let empty: Vec<&Value> = Vec::new();
        let cand = by_name.get(&norm_station(name)).unwrap_or(&empty);
        // Basin/river disambiguation: same-name stations in other
        // basins must never produce an alert for this threshold row.
        let mut pool: Vec<&Value> = cand.iter().cloned().filter(|s| {
            let b = norm_station(s["BasinName"].as_str().unwrap_or(""));
            !b.is_empty() && (b == norm_station(basin) || b == norm_station(river_name))
        }).collect();
        if pool.is_empty() && !cand.is_empty()
            && cand.iter().all(|s| s["BasinName"].as_str().unwrap_or("").is_empty()) {
            pool = cand.clone();
        }
        if pool.is_empty() {
            if cand.is_empty() { unmatched += 1; } else { ambiguous += 1; }
            unmatched_names.push(json!({"station":name,"basin":basin,"river":river_name,
                "reason": if cand.is_empty() {"no IoW station with this name"}
                          else {"same-name IoW station(s) in a different basin; ambiguous"}}));
            continue;
        }
        matched += 1;
        // Plausible non-forecast measurement; prefer WRA-admin exact-name
        // stations (county/NB duplicates can use a different datum).
        let mut best: Option<((bool, bool, String, bool), f64, &Value, String)> = None;
        for s in &pool {
            let Some(meas) = s["Measurements"].as_array() else { continue };
            for m in meas {
                let mname = m["Name"].as_str().unwrap_or("");
                if mname.contains("預測") || mname.contains("old")
                    || mname.contains("空高") { continue; }
                let Some(mut v) = fnum(&m["Value"]) else { continue };
                match m["SIUnit"].as_str().unwrap_or("m") {
                    "m" | "M" | "" => {}
                    "cm" => v /= 100.0,
                    _ => continue,
                }
                if !v.is_finite() || v <= -999.0 || v.abs() >= 10000.0 { continue; }
                let ts = m["TimeStamp"].as_str().unwrap_or("").to_string();
                // WRA-admin + exact station name first: -NB / parenthetical
                // variant sensors can use a different datum (probed
                // 2026-12-27: NB duplicates offset by +4..+16 m at some
                // stations, which would fabricate level-1 alerts), so
                // variants are only a fallback when the exact station
                // has no plausible measurement.
                let score = (s["AdminName"].as_str().unwrap_or("").contains("水利署"),
                             s["Name"].as_str().unwrap_or("") == name,
                             ts.clone(), mname == "水位");
                if best.as_ref().map(|(bs, _, _, _)| score > *bs).unwrap_or(true) {
                    best = Some((score, v, s, ts));
                }
            }
        }
        let Some((_, value, station, ts)) = best else { no_value += 1; continue };
        let age = parse_iso_epoch(&ts).map(|t| now - t);
        if age.map(|a| a > 86400 || a < -3600).unwrap_or(true) {
            stale_cannot += 1; continue;
        }
        judged += 1;
        let variant = station["Name"].as_str().unwrap_or("") != name;
        if variant { variant_judged += 1; }
        if age.map(|a| a > 3 * 3600).unwrap_or(false) { stale_over_3h += 1; }
        let level = flood_level(value, t1, t2, t3);
        *level_counts.entry(level).or_default() += 1;
        if level != "none" {
            alerts.push(json!({"station":name,
                "river_station":station["Name"],"basin":basin,"river":river_name,
                "county":norm_county(station["CountyName"].as_str().unwrap_or("")),
                "county_en":county_en(&norm_county(station["CountyName"].as_str().unwrap_or(""))),
                "value_m":(value*1000.0).round()/1000.0,
                "threshold_m": match level { "level1" => t1, "level2" => t2, _ => t3 },
                "level":level,"level1_m":t1,"level2_m":t2,"level3_m":t3,
                "observed_at":ts,"age_secs":age,
                "match_type": if variant {"variant_station"} else {"exact_station"}}));
        }
    }
    alerts.sort_by(|a, b| a["level"].as_str().cmp(&b["level"].as_str()));
    let status = if judged > 0 { "ok" } else { "cannot_judge" };
    json!({
        "status": status,
        "threshold_stations": thresholds.len(),
        "river_stations": river.len(),
        "matched": matched, "unmatched": unmatched, "ambiguous": ambiguous,
        "matched_no_plausible_value": no_value,
        "stale_over_24h_cannot_judge": stale_cannot,
        "judged": judged, "stale_over_3h": stale_over_3h,
        "variant_station_judged": variant_judged,
        "cannot_judge": thresholds.len() - judged,
        "levels": {"none":level_counts.get("none").copied().unwrap_or(0),
            "level3":level_counts.get("level3").copied().unwrap_or(0),
            "level2":level_counts.get("level2").copied().unwrap_or(0),
            "level1":level_counts.get("level1").copied().unwrap_or(0)},
        "alerts": alerts,
        "unmatched_stations": unmatched_names,
        "source": "WRA open-data warning levels (39ad439a) + IoW river stations, keyless",
        "note_zh": "警戒判定：水利署警戒水位值（200 站）以站名正規化（括號/-NB/異體字）比對 IoW 河川即時水位，並以流域/河川消歧（同名不同流域列無法判讀，絕不誤報）；取最新合理非預測量測（哨兵/異常值排除）；精確站名優先，-NB/括號變體站僅作備援（基準可能不同，alerts 標 match_type）；未比對、歧義、無合理值或量測逾 24 小時者無法判讀，絕不標安全；none 僅表示低於該站已設定之最低警戒門檻，非官方洪水警戒發布，正式資訊以水利署公告為準",
        "note_en": "Warning judgement: WRA warning levels (200 stations) matched to IoW realtime river levels by normalised station name (parentheses/-NB/variant characters) with basin/river disambiguation (same-name stations in other basins are cannot-judge, never an alert); latest plausible non-forecast measurement (sentinel/implausible values excluded); exact station name preferred, -NB/parenthetical variant stations are fallback only (datum may differ; alerts carry match_type); unmatched, ambiguous, implausible or >24h-stale stations are cannot-judge, never safe; none only means below the lowest threshold set for that station; not an official flood warning — WRA notices prevail",
        "error": threshold_b.as_ref().err().cloned().or_else(|| river_b.as_ref().err().cloned()),
    })
}

async fn api_indicators(State(app): State<App>) -> Json<Value> {
    touch(&app).await;
    let (pts, sources) = build_points_cached(&app).await;
    let now = now_epoch();
    let (spi, flood) = tokio::join!(build_spi(&app), build_flood(&app, now));
    // Reservoir storage bands (unofficial reference bands)
    let mut reservoirs: Vec<Value> = pts.iter()
        .filter(|p| p["category"] == "reservoir").cloned().collect();
    let rates: Vec<f64> = reservoirs.iter().filter_map(|p| p["value"].as_f64()).collect();
    let bands = ["severe_low", "low", "watch", "moderate", "high"];
    let band_counts: Vec<Value> = bands.iter().map(|b| json!({
        "band": b, "count": rates.iter().filter(|v| storage_band(**v) == *b).count(),
        "range_pct": match *b { "severe_low" => "<20", "low" => "20-40",
            "watch" => "40-60", "moderate" => "60-80", _ => ">=80" }})).collect();
    reservoirs.sort_by(|a, b| a["value"].as_f64().unwrap_or(999.0)
        .partial_cmp(&b["value"].as_f64().unwrap_or(999.0)).unwrap());
    let brief = |p: &Value| json!({"id":p["id"],"name":p["name"],"name_en":p["name_en"],
        "county":p["county"],"county_en":p["county_en"],"storage_pct":p["value"],
        "band":p["value"].as_f64().map(storage_band),"observed_at":p["observed_at"]});
    let lowest: Vec<Value> = reservoirs.iter().filter(|p| p["value"].is_number())
        .take(10).map(brief).collect();
    let below40: Vec<Value> = reservoirs.iter()
        .filter(|p| p["value"].as_f64().map(|v| v < 40.0).unwrap_or(false))
        .map(brief).collect();
    // 24h all-reservoir mean change via the time-series builder
    let ts = build_timeseries(&app, &TsQ { category: Some("reservoir".into()),
        id: Some("all".into()), q: None, metric: Some("storage_pct".into()),
        limit: None }).await.ok();
    // River / groundwater distribution (no official thresholds keyless)
    let dist = |cat: &str| {
        let rows: Vec<&Value> = pts.iter().filter(|p| p["category"] == cat).collect();
        // Exclude sentinel/implausible values (probed 2026-12-27:
        // river feed contains -9999 and 2.7e21); count them openly.
        let raw_vals: Vec<f64> = rows.iter().filter_map(|p| p["value"].as_f64()).collect();
        let vals: Vec<f64> = raw_vals.iter().cloned()
            .filter(|v| v.is_finite() && *v > -999.0 && v.abs() < 10000.0).collect();
        let implausible = raw_vals.len() - vals.len();
        let stale = rows.iter().filter(|p| p["observed_at"].as_str()
            .and_then(parse_iso_epoch).map(|t| now - t > 3600).unwrap_or(true)).count();
        json!({"stations":rows.len(),"with_value":vals.len(),
            "missing":rows.len() - raw_vals.len(),
            "excluded_implausible":implausible,
            "min":percentile(vals.clone(), 0.0),"p50":percentile(vals.clone(), 0.5),
            "p90":percentile(vals.clone(), 0.9),"p99":percentile(vals.clone(), 0.99),
            "max":percentile(vals, 1.0),"stale_over_1h_or_unknown":stale})
    };
    // Effluent staleness
    let eff: Vec<&Value> = pts.iter().filter(|p| p["category"] == "effluent").collect();
    let eff_stale = eff.iter().filter(|p| p["observed_at"].as_str()
        .and_then(parse_iso_epoch).map(|t| now - t > 86400).unwrap_or(true)).count();
    let completeness: Vec<Value> = by_category(&pts).into_iter().map(|mut c| {
        let total = c["total"].as_u64().unwrap_or(0);
        let ok = c["with_value"].as_u64().unwrap_or(0);
        c["completeness_pct"] = if total > 0 {
            json!((ok as f64 / total as f64 * 1000.0).round() / 10.0)
        } else { Value::Null };
        c
    }).collect();
    let severe = band_counts[0]["count"].as_u64().unwrap_or(0);
    let low = band_counts[1]["count"].as_u64().unwrap_or(0);
    Json(json!({
        "generated_at": now,
        "overall": {
            "level": if severe > 0 { "attention" } else if low > 0 { "monitor" } else { "monitor" },
            "note_zh": "整體等級僅依水庫蓄水率參考分級彙總，非官方乾旱/洪水警戒；SPI 為 ERA5 再分析計算、洪水為警戒水位比對判定，皆非官方警戒發布；無警戒不等於安全",
            "note_en": "Overall level summarises unofficial storage reference bands only; SPI is computed from ERA5 reanalysis and flood levels from warning-threshold matching — neither is an official warning, and no warning never means safe"},
        "drought": {
            "spi": spi,
            "reservoir_storage": {
                "reservoirs": reservoirs.len(), "with_rate": rates.len(),
                "cannot_judge": reservoirs.len() - rates.len(),
                "mean_pct": if rates.is_empty() { Value::Null } else {
                    json!((rates.iter().sum::<f64>() / rates.len() as f64 * 10.0).round() / 10.0) },
                "median_pct": median(rates.clone()).map(|v| (v*10.0).round()/10.0),
                "min_pct": percentile(rates.clone(), 0.0),
                "max_pct": percentile(rates, 1.0),
                "bands": band_counts, "lowest10": lowest, "below_40pct": below40,
                "mean_24h": ts.as_ref().map(|v| v["stats"].clone()).unwrap_or(Value::Null),
                "band_note_zh":"蓄水率分級（<20/20-40/40-60/60-80/>=80）為本平台參考分級，非水利署官方乾旱警戒燈號",
                "band_note_en":"Storage bands (<20/20-40/40-60/60-80/>=80) are this platform's reference bands, not official WRA drought warning levels"}},
        "flood": flood,
        "measurement_distribution": {"river": dist("river"), "groundwater": dist("groundwater"),
            "note_en":"Measurement distribution/freshness only (sentinel/implausible values excluded and counted; datum/units vary by station, so values are not directly comparable), never a safety claim",
            "note_zh":"僅測站量測分布與資料新鮮度（哨兵/異常值已排除並計數；各站基準/單位不一，數值不可直接比較），不代表安全"},
        "effluent_freshness": {"stations":eff.len(),"stale_over_24h_or_unknown":eff_stale,
            "note_zh":"放水量感測新鮮度；放水量不等於水質合格",
            "note_en":"Discharge-sensor freshness; volume is not quality compliance"},
        "completeness_by_category": completeness,
        "sources": sources,
    }))
}


// ---- v1.8.0 WRA official water pages ----
const HYDROGRAPHS: &[(&str,&str,&str,Option<&str>,Option<&str>,&str,&str)] = &[
    ("xinshan","新山水庫","Xinshan Reservoir",Some("ShinWaterHis.json"),Some("ShinAvgWaterHis.json"),"ShinWaterRateHis.json","ShinAvgRateHis.json"),
    ("feitsui","翡翠水庫","Feitsui Reservoir",Some("EmeraldWaterHis.json"),Some("EmeraldAvgWaterHis.json"),"EmeraldWaterRateHis.json","EmeraldAvgRateHis.json"),
    ("shihmen","石門水庫","Shihmen Reservoir",Some("ShihmenWaterHis.json"),Some("ShihmenAvgWaterHis.json"),"ShihmenWaterRateHis.json","ShihmenAvgRateHis.json"),
    ("baoshan","寶山水庫","Baoshan Reservoir",Some("PoWaterHis.json"),Some("PoAvgWaterHis.json"),"PoWaterRateHis.json","PoAvgRateHis.json"),
    ("baoshan2","寶二水庫","Baoshan Second Reservoir",Some("Po2WaterHis.json"),Some("Po2AvgWaterHis.json"),"Po2WaterRateHis.json","Po2AvgRateHis.json"),
    ("baoshan_combined","寶山+寶二","Baoshan + Baoshan Second",None,None,"PoPo2WaterRateHis.json","PoPo2AvgRateHis.json"),
];
const RIVER_COUNTIES: &[(&str,&str,&str)] = &[
    ("66","臺中市","Taichung"),("63","臺北市","Taipei"),("65","新北市","New Taipei"),
    ("67","臺南市","Tainan"),("68","桃園市","Taoyuan"),("64","高雄市","Kaohsiung"),
    ("09007","連江縣","Lienchiang"),("09020","金門縣","Kinmen"),("10002","宜蘭縣","Yilan"),
    ("10007","彰化縣","Changhua"),("10008","南投縣","Nantou"),("10009","雲林縣","Yunlin"),
    ("10013","屏東縣","Pingtung"),("10014","臺東縣","Taitung"),("10015","花蓮縣","Hualien"),
    ("10016","澎湖縣","Penghu"),("10017","基隆市","Keelung"),("10018","新竹市","Hsinchu City"),
    ("10005","苗栗縣","Miaoli"),("10004","新竹縣","Hsinchu County"),("10020","嘉義市","Chiayi City"),
    ("10010","嘉義縣","Chiayi County")];
fn wra_sources() -> Vec<Value> {
    let mut rows = vec![
        json!({"category":"wra_hydrograph","name_zh":"主要水庫水位/蓄水量歷線","name_en":"Major reservoir level/storage hydrographs","status":"live","count":6,"official_url":WRA_HYDROGRAPH_PAGE,"note_zh":"新山/翡翠/石門/寶山/寶二（+寶山寶二合併蓄水量）今年/去年/五年平均日歷線；GET /api/wra-water","note_en":"Xinshan/Feitsui/Shihmen/Baoshan/Baoshan II (+combined storage) daily this-year/last-year/five-year-average hydrographs; GET /api/wra-water","error":null}),
        json!({"category":"wra_early_warning","name_zh":"水情燈號","name_en":"Drought early-warning lights","status":"live","count":1,"official_url":WRA_EARLY_WARNING,"note_zh":"官方發布日期與枯旱預警圖；分區燈號僅在圖檔，結構化分區狀態無法判讀不猜測","note_en":"Official publication date and drought-warning map; regional lights exist only in the image, structured regional status cannot be judged","error":null}),
        json!({"category":"wra_river_warning","name_zh":"河川水情資訊","name_en":"River warning information","status":"live","count":0,"official_url":WRA_RIVER_WARNING,"note_zh":"依縣市/流域即時站名、目前水位與一二三級警戒；官方片段無時間戳","note_en":"Stations by county/basin with current level and level 1/2/3 thresholds; official fragment has no timestamp","error":null}),
        json!({"category":"wra_latest","name_zh":"最新水情","name_en":"Latest water information","status":"live","count":5,"official_url":WRA_LATEST_WATER,"note_zh":"水利署最新水情官方子頁入口（燈號/蓄水情形圖/一覽表/水庫/河川）","note_en":"Official WRA latest-water subpage links (lights/storage map/table/reservoir/river)","error":null}),
    ];
    for row in &mut rows { collector::annotate_source(row); }
    rows
}
fn strip_tags(s: &str) -> String {
    let mut out = String::new(); let mut tag = false;
    for c in s.chars() {
        match c { '<' => tag = true, '>' => { tag = false; out.push(' '); }
            _ if !tag => out.push(c), _ => {} }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
        .replace("&amp;", "&").replace("&nbsp;", " ")
}
fn attr_value<'a>(s: &'a str, attr: &str) -> Option<&'a str> {
    for q in ['"', '\''] {
        let pat = format!("{attr}={q}");
        if let Some(i) = s.find(&pat) {
            let rest = &s[i + pat.len()..];
            if let Some(j) = rest.find(q) { return Some(&rest[..j]); }
        }
    }
    None
}
fn number_after(s: &str, label: &str) -> Option<f64> {
    let i = s.find(label)? + label.len();
    let tail: String = s[i..].chars().take(40).collect();
    let start = tail.find(|c: char| c.is_ascii_digit() || c == '-' || c == '.')?;
    let num: String = tail[start..].chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-').collect();
    num.parse().ok()
}
fn merge_hydrograph(this_body: &str, avg_body: &str, metric: &str) -> Vec<Value> {
    let this: Vec<Value> = serde_json::from_str(this_body).unwrap_or_default();
    let avg: Vec<Value> = serde_json::from_str(avg_body).unwrap_or_default();
    let scale = if metric == "storage" { 0.01 } else { 1.0 }; // 10k m3 -> million m3
    let conv = |v: &Value| fnum(v).filter(|x| x.is_finite() && *x != 0.0)
        .map(|x| (x * scale * 1000.0).round() / 1000.0);
    this.iter().enumerate().map(|(i, r)| {
        let a = avg.get(i);
        json!({"mmdd":r["mmdd"],"this_year":conv(&r["thiswater"]),
            "last_year":a.and_then(|x| conv(&x["lastwater"])).or_else(|| conv(&r["lastwater"])),
            "five_year_avg":a.and_then(|x| conv(&x["avgwater"])).or_else(|| conv(&r["avgwater"])),
            "is_fake":r["isFake"].as_bool().unwrap_or(false)})
    }).collect()
}
fn parse_early_warning(body: &str) -> Value {
    let text = strip_tags(body);
    let mut published = Value::Null; let mut roc = Value::Null;
    if let Some(i) = text.find("現行水情燈號發布日期") {
        let tail = &text[i..];
        let nums: Vec<i64> = tail.split(|c: char| !c.is_ascii_digit())
            .filter(|x| !x.is_empty()).take(3)
            .filter_map(|x| x.parse().ok()).collect();
        if nums.len() == 3 {
            roc = json!(format!("{}年{}月{}日", nums[0], nums[1], nums[2]));
            published = json!(format!("{:04}-{:02}-{:02}", nums[0] + 1911, nums[1], nums[2]));
        }
    }
    let find_url = |needle: &str| -> Option<String> {
        body.match_indices(needle).next().and_then(|(i, _)| {
            let start = body[..i].rfind("http")?;
            let end = body[i..].find(['"', '\'', '<', ' ']).map(|j| i + j).unwrap_or(body.len());
            Some(body[start..end].replace("&amp;", "&"))
        })
    };
    let map = find_url("EarlyWarningMap_");
    let download = find_url("NewsEarlyWarningImg");
    json!({"status": if published.is_string() && map.is_some() {"live"} else {"cannot_judge"},
        "published_roc_date":roc,"published_date":published,
        "map_image_url":map,"download_url":download,"official_url":WRA_EARLY_WARNING,
        "regional_status":"cannot_judge",
        "definitions":[
            {"level":"green","name_zh":"綠燈（水情提醒）","name_en":"Green (water reminder)","action_zh":"加強水源調度及研擬措施","action_en":"Strengthen water dispatch and prepare measures"},
            {"level":"yellow","name_zh":"黃燈（減壓供水）","name_en":"Yellow (pressure reduction)","action_zh":"離峰及特定時段降低管壓；停供非急需用水","action_en":"Reduce pressure off-peak/at set times; stop non-essential uses"},
            {"level":"orange","name_zh":"橙燈（減量供水）","name_en":"Orange (supply reduction)","action_zh":"大用水戶與不急需用水減供","action_en":"Reduce supply to large and non-essential users"},
            {"level":"red","name_zh":"紅燈（分區/定點供水）","name_en":"Red (rotational/fixed-point supply)","action_zh":"分區輪流或全區定時停止供水，或定點供水","action_en":"Rotational or scheduled shutoff, or fixed-point supply"}],
        "note_zh":"分區現行燈號僅呈現在官方枯旱預警圖檔，頁面無結構化分區表；本平台顯示官方圖與發布日期，分區結構化狀態標無法判讀，不以 OCR 猜測",
        "note_en":"Current regional lights are shown only in the official drought-warning map image; the page has no structured regional table. This platform shows the official map/date and marks structured regional status cannot-judge, never OCR-guessed"})
}
fn parse_river_basins(body: &str) -> Vec<String> {
    let mut out = Vec::new();
    for part in body.split("<a ").skip(1) {
        if let Some(t) = attr_value(part, "title") {
            if !t.is_empty() && !out.contains(&t.to_string()) { out.push(t.to_string()); }
        }
    }
    out
}
fn parse_river_stations(body: &str, basin: &str) -> Vec<Value> {
    let mut out = Vec::new();
    for chunk in body.split("river-title").skip(1) {
        let text = strip_tags(chunk);
        let river = text.split_whitespace().next().unwrap_or(basin).to_string();
        let station = text.split("站名：").nth(1)
            .and_then(|x| x.split_whitespace().next()).unwrap_or("").to_string();
        if station.is_empty() { continue; }
        let current = number_after(&text, "目前水位：");
        let l1 = number_after(&text, "一級警戒：");
        let l2 = number_after(&text, "二級警戒：");
        let l3 = number_after(&text, "三級警戒：");
        let status = match current {
            None => "cannot_judge",
            Some(v) if l1.map(|x| v >= x).unwrap_or(false) => "level1",
            Some(v) if l2.map(|x| v >= x).unwrap_or(false) => "level2",
            Some(v) if l3.map(|x| v >= x).unwrap_or(false) => "level3",
            Some(_) if l1.is_some() || l2.is_some() || l3.is_some() => "below_warning",
            Some(_) => "cannot_judge",
        };
        out.push(json!({"basin":basin,"river":river,"station":station,
            "current_level_m":current,"level1_m":l1,"level2_m":l2,"level3_m":l3,
            "status":status,"observed_at":null}));
    }
    out
}
fn parse_latest_links(body: &str) -> Vec<Value> {
    let known = [
        ("early_warning","水情燈號","Drought early-warning lights","EarlyWarning.aspx?n=18804&sms=9114"),
        ("reservoir_storage_map","水庫蓄水情形圖","Reservoir storage map","ReservoirWarningImage.aspx?n=46045"),
        ("reservoir_table","水庫水情一覽表","Reservoir water table","ReservoirWarningTable.aspx?n=46046"),
        ("reservoir_info","水庫水情資訊","Reservoir water information","ReservoirWarning.aspx?n=46047"),
        ("river_info","河川水情資訊","River water information","RiverWarning.aspx?n=46048")];
    known.iter().filter(|(_, _, _, href)| body.contains(href) || body.contains(&href.replace('&', "&amp;")))
        .map(|(id, zh, en, href)| json!({"id":id,"name_zh":zh,"name_en":en,
            "url":format!("https://www.wra.gov.tw/{href}")})).collect()
}
#[derive(Deserialize, Default)]
struct WraQ { reservoir: Option<String>, metric: Option<String>, county: Option<String> }
async fn api_wra_water(State(app): State<App>, Query(q): Query<WraQ>) -> Response {
    touch(&app).await;
    let metric = q.metric.as_deref().unwrap_or("level");
    if !["level", "storage"].contains(&metric) {
        return (StatusCode::BAD_REQUEST, Json(json!({"code":"BadRequest","description":"metric must be level or storage"}))).into_response();
    }
    let def = HYDROGRAPHS.iter().find(|d| Some(d.0) == q.reservoir.as_deref())
        .unwrap_or(&HYDROGRAPHS[2]);
    if metric == "level" && def.3.is_none() {
        return (StatusCode::BAD_REQUEST, Json(json!({"code":"BadRequest","description":"combined Baoshan hydrograph is storage only"}))).into_response();
    }
    let county = RIVER_COUNTIES.iter().find(|c| Some(c.0) == q.county.as_deref()
        || Some(c.1) == q.county.as_deref() || Some(c.2) == q.county.as_deref())
        .unwrap_or(&RIVER_COUNTIES[4]); // Taoyuan default
    let (this_file, avg_file) = if metric == "level" {
        (def.3.unwrap(), def.4.unwrap())
    } else { (def.5, def.6) };
    let this_url = format!("https://www.wra.gov.tw/main_data/{this_file}");
    let avg_url = format!("https://www.wra.gov.tw/main_data/{avg_file}");
    let city_url = format!("https://www.wra.gov.tw/common/getRiverCity.ashx?area={}", county.0);
    let (this_b, avg_b, early_b, latest_b, city_b) = tokio::join!(
        fetch_cached(&app, &this_url), fetch_cached(&app, &avg_url),
        fetch_cached(&app, WRA_EARLY_WARNING), fetch_cached(&app, WRA_LATEST_WATER),
        fetch_cached(&app, &city_url));
    let hydro_points = match (&this_b, &avg_b) {
        (Ok((t, _, _)), Ok((a, _, _))) => merge_hydrograph(t, a, metric),
        _ => Vec::new(),
    };
    let latest = hydro_points.iter().rev().find(|p| p["this_year"].is_number()).cloned();
    let latest_non_fake = hydro_points.iter().rev()
        .find(|p| p["this_year"].is_number() && p["is_fake"] == false).cloned();
    let (year, _, _) = taipei_ymd(now_epoch());
    let hydro = json!({"status": if hydro_points.len() >= 300 {"live"} else {"cannot_judge"},
        "reservoir":def.0,"name_zh":def.1,"name_en":def.2,"metric":metric,
        "unit": if metric == "level" {"m"} else {"million m3"},
        "year":year,"points":hydro_points,"latest":latest,"latest_non_fake":latest_non_fake,
        "reservoirs":HYDROGRAPHS.iter().map(|d| json!({"id":d.0,"name_zh":d.1,"name_en":d.2,"metrics":if d.3.is_some() {json!(["level","storage"])} else {json!(["storage"])}})).collect::<Vec<_>>(),
        "official_url":WRA_HYDROGRAPH_PAGE,"data_urls":[this_url,avg_url],
        "note_zh":"主要水庫當日0時日歷線：今年/去年/五年平均；蓄水量由萬立方公尺換算百萬立方公尺；is_fake 為上游標記，latest_non_fake 另列；僅六座主要水庫/合併，不代表全國水庫",
        "note_en":"Daily 00:00 hydrographs for major reservoirs: this year / last year / five-year average; storage converted from 10k m3 to million m3; is_fake is the upstream flag and latest_non_fake is reported separately; six major/combined series only, not all reservoirs",
        "error":this_b.as_ref().err().cloned().or_else(|| avg_b.as_ref().err().cloned())});
    let early = match &early_b {
        Ok((b, _, _)) => parse_early_warning(b),
        Err(e) => json!({"status":"cannot_judge","official_url":WRA_EARLY_WARNING,"error":e}),
    };
    let basins = match &city_b { Ok((b, _, _)) => parse_river_basins(b), Err(_) => Vec::new() };
    let mut basin_rows = Vec::new(); let mut station_total = 0usize;
    let mut alert_total = 0usize; let mut cannot_total = 0usize;
    for basin in &basins {
        let url = format!("https://www.wra.gov.tw/common/getRiverBasin.ashx?area={}",
            urlencoding(basin));
        let stations = match fetch_cached(&app, &url).await {
            Ok((b, _, _)) => parse_river_stations(&b, basin), Err(_) => Vec::new(),
        };
        station_total += stations.len();
        alert_total += stations.iter().filter(|s| s["status"].as_str().unwrap_or("").starts_with("level")).count();
        cannot_total += stations.iter().filter(|s| s["status"] == "cannot_judge").count();
        basin_rows.push(json!({"basin":basin,"stations":stations}));
    }
    let river = json!({"status": if station_total > 0 {"live"} else {"cannot_judge"},
        "county_code":county.0,"county":county.1,"county_en":county.2,
        "counties":RIVER_COUNTIES.iter().map(|c| json!({"code":c.0,"name_zh":c.1,"name_en":c.2})).collect::<Vec<_>>(),
        "basins":basin_rows,"station_count":station_total,"alert_count":alert_total,
        "cannot_judge_count":cannot_total,"official_url":WRA_RIVER_WARNING,
        "note_zh":"依縣市流域官方片段即時解析站名/目前水位/一二三級警戒；片段無量測時間戳，below_warning 僅低於該站最低已設門檻，不代表安全，正式警戒以水利署公告為準",
        "note_en":"Parsed live from official county/basin fragments: station, current level and level 1/2/3 thresholds; fragments carry no measurement timestamp. below_warning only means below that station's lowest set threshold, never safe; official WRA warnings prevail",
        "error":city_b.as_ref().err().cloned()});
    let links = match &latest_b { Ok((b, _, _)) => parse_latest_links(b), Err(_) => Vec::new() };
    let latest_water = json!({"status": if links.len() == 5 {"live"} else {"cannot_judge"},
        "official_url":WRA_LATEST_WATER,"links":links,
        "note_zh":"最新水情為官方索引頁，整合其五個子頁入口；各子頁狀態以官方頁為準",
        "note_en":"Latest water is the official index page; its five subpage links are integrated here and official pages prevail",
        "error":latest_b.as_ref().err().cloned()});
    Json(json!({"generated_at":now_epoch(),"reservoir_hydrograph":hydro,
        "early_warning":early,"river_warning":river,"latest_water":latest_water,
        "note":"cannot_judge never means safe/normal/compliant"})).into_response()
}
fn urlencoding(s: &str) -> String {
    s.bytes().map(|b| match b {
        b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
        _ => format!("%{b:02X}"),
    }).collect()
}

// ---- v1.9.0 live cameras: official entry links only ----
fn live_cameras() -> Value {
    let mut probe = json!({"category":"live_camera","unit":"","value":Value::Null,"observed_at":""});
    collector::annotate_point(&mut probe);
    json!({"status":"cannot_judge","category":"live_camera","count":0,
        "schema":probe["schema"],"source_id":probe["source_id"],
        "evidence":probe["evidence"],"datum":probe["datum"],
        "unit_meta":probe["unit_meta"],"quality":probe["quality"],
        "points":[],
        "links":[
            {"id":"tw_live_wra","name_zh":"水利署防災即時影像（河川、水門、滯洪池）",
             "name_en":"WRA disaster-prevention live imagery (rivers, sluice gates, detention ponds)",
             "url":TW_LIVE_WRA,"source_zh":"來源：tw.live/wra（水利署防災即時影像入口）",
             "source_en":"Source: tw.live/wra (WRA disaster-prevention live imagery entry)"},
            {"id":"tw_live","name_zh":"即時影像監視器總入口",
             "name_en":"Live camera portal",
             "url":TW_LIVE,"source_zh":"來源：tw.live",
             "source_en":"Source: tw.live"}],
        "note_zh":"僅提供官方入口連結（新分頁開啟）；未串接結構化點位、座標或串流，count 0 非影像支數；影像內容、即時性與可用性以官方入口為準，無法判讀不代表安全/正常",
        "note_en":"Official entry links only (open in a new tab); no structured points, coordinates or streams are ingested and count 0 is not a camera count; imagery content, freshness and availability follow the official entry, and cannot-judge never means safe or normal"})
}
async fn api_live_cameras(State(app): State<App>) -> Json<Value> {
    touch(&app).await;
    Json(live_cameras())
}

async fn ai_status_h(State(app): State<App>) -> Json<Value> { touch(&app).await; Json(ai_feature::status(app.ai_enabled.load(Ordering::Relaxed), "127.0.0.1:11434")) }
async fn ai_start_h(State(app): State<App>) -> Json<Value> { touch(&app).await; app.ai_enabled.store(true, Ordering::Relaxed); Json(ai_feature::status(true, "127.0.0.1:11434")) }
async fn ai_stop_h(State(app): State<App>) -> Json<Value> { touch(&app).await; app.ai_enabled.store(false, Ordering::Relaxed); Json(ai_feature::status(false, "127.0.0.1:11434")) }
async fn ai_task_h(State(app): State<App>, Json(req): Json<Value>) -> Json<Value> {
    touch(&app).await;
    let enabled = app.ai_enabled.load(Ordering::Relaxed);
    Json(tokio::task::spawn_blocking(move || ai_feature::run_task(enabled, &req, "Taiwan water-resources GIS (reservoirs, rivers, sewer, water quality)", "127.0.0.1:11434")).await
        .unwrap_or_else(|_| json!({"status":"cannot_judge","cannot_judge":true,"reason":"task_panicked"})))
}
fn app_router(app: App) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/api/health", get(health))
        .route("/api/sources", get(api_sources))
        .route("/api/collector", get(api_collector))
        .route("/api/source-catalog", get(api_source_catalog))
        .route("/api/coverage/taiwan", get(api_coverage_taiwan))
        .route("/api/points", get(api_points))
        .route("/api/stats", get(api_stats))
        .route("/api/sewer", get(api_sewer))
        .route("/api/export.csv", get(api_csv))
        .route("/ogc", get(ogc_landing))
        .route("/ogc/conformance", get(ogc_conformance))
        .route("/ogc/collections", get(ogc_collections))
        .route("/ogc/collections/{id}", get(ogc_collection))
        .route("/ogc/collections/{id}/items", get(ogc_items))
        .route("/ogc/collections/{id}/items/{fid}", get(ogc_item))
        .route("/stac", get(stac_catalog_h))
        .route("/stac/collections", get(stac_collections_h))
        .route("/stac/collections/{id}", get(stac_collection_h))
        .route("/stac/collections/{id}/items", get(stac_items_h))
        .route("/stac/search", get(stac_search_h))
        .route("/tilejson/{id}", get(tilejson_h))
        .route("/tiles/{id}/{z}/{x}/{y}", get(tile_mvt_h))
        .route("/ogc/collections/{id}/items.parquet", get(geoparquet_h))
        .route("/3dtiles/{id}/tileset.json", get(tileset_h))
        .route("/3dtiles/{id}/points.glb", get(glb_h))
        .route("/pmtiles/{id}", get(pmtiles_h))
        .route("/api/pmtiles", get(pmtiles_info_h))
        .route("/wfs", get(wfs))
        .route("/wms", get(wms))
        .route("/api/timeseries", get(api_timeseries))
        .route("/api/timeseries.csv", get(api_timeseries_csv))
        .route("/api/indicators", get(api_indicators))
        .route("/api/drought/indices", post(drought::api_drought))
        .route("/api/wra-water", get(api_wra_water))
        .route("/api/live-cameras", get(api_live_cameras))
        .route("/api/scenario", get(scenario::api_scenario))
        .route("/api/ai/status", get(ai_status_h))
        .route("/api/ai/start", post(ai_start_h))
        .route("/api/ai/stop", post(ai_stop_h))
        .route("/api/ai/task", post(ai_task_h))
        .with_state(app)
}

#[tokio::main]
async fn main() {
    telemetry::init("taiwan-water-hub");
    let app = App { cache: Arc::new(Mutex::new(HashMap::new())),
                    built: Arc::new(Mutex::new(None)),
                    spi_cache: Arc::new(Mutex::new(None)),
                    last_activity: Arc::new(Mutex::new(Instant::now())),
                    ai_enabled: Arc::new(AtomicBool::new(std::env::var("AI_ENABLED").map(|v| v.trim()!="0").unwrap_or(true))) };
    let last = app.last_activity.clone();
    let router = app_router(app);

    // systemd socket activation (fd 3) or direct bind 127.0.0.1:8936
    let addr = service_core::bind_from_env(8936);
    let listener = match service_core::runtime::make_listener(&addr).await {
        Ok(v) => v,
        Err(e) => { eprintln!("error: cannot bind {addr}: {e} (address already in use or invalid; set PORT or BIND_ADDR to a free address)"); std::process::exit(1); }
    };
    eprintln!("taiwan-water-hub listening on {:?}", listener.local_addr());

    let idle_secs: u64 = std::env::var("IDLE_TIMEOUT_SECS").ok()
        .and_then(|s| s.parse().ok()).unwrap_or(0);
    if idle_secs > 0 {
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(10)).await;
                if last.lock().unwrap().elapsed() > Duration::from_secs(idle_secs) {
                    eprintln!("idle timeout {idle_secs}s reached; exiting for socket activation");
                    std::process::exit(0);
                }
            }
        });
    }
    if let Err(e) = axum::serve(listener, router).await {
        eprintln!("error: server failed: {e}"); std::process::exit(1);
    }
    let _ = StatusCode::OK;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn norm_county_strips_province() {
        assert_eq!(norm_county("臺灣省宜蘭縣"), "宜蘭縣");
        assert_eq!(norm_county("福建省金門縣"), "金門縣");
        assert_eq!(norm_county("台北市"), "臺北市");
    }
    #[test]
    fn point_without_value_is_cannot_judge() {
        let p = point("x","effluent","n","臺北市","",None,None,None,"","d".into(),"","s");
        assert_eq!(p["status"], "cannot_judge");
        let p2 = point("x","river","n","臺北市","",Some(25.0),Some(121.0),Some(1.2),"m","d".into(),"","s");
        assert_eq!(p2["status"], "ok");
    }
    #[test]
    fn filter_by_category_county_keyword() {
        let pts = vec![
            point("1","river","甲站","桃園市","中壢區",Some(24.0),Some(121.0),Some(1.0),"m","".into(),"","s"),
            point("2","groundwater","乙井","桃園市","大溪區",Some(24.0),Some(121.0),Some(2.0),"m","".into(),"","s"),
        ];
        let q = PointsQ { category: Some("river".into()), county: Some("桃園市".into()),
                          district: None, q: Some("甲".into()), limit: None };
        assert_eq!(filter_points(pts, &q).len(), 1);
    }
    #[test]
    fn counties_cover_22() { assert_eq!(COUNTIES.len(), 22); }
    #[test]
    fn parse_effluent_sta_fixture() {
        let body = r#"{"@iot.count":1,"value":[{"@iot.id":426,"name":"污水放流量",
          "observedArea":{"type":"Point","coordinates":[120.6725,23.960999]},
          "unitOfMeasurement":{"symbol":"m3"},
          "Thing":{"properties":{"stationName":"草屯水資源回收中心","authority_type":"國土管理署","authority":"下水道永續營運組"}},
          "Observations":[{"phenomenonTime":"2026-12-27T04:00:00Z","result":15}]}]}"#;
        let rows = parse_effluent(body);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["category"], "effluent");
        assert_eq!(rows[0]["value"], 15.0);
        assert_eq!(rows[0]["lat"], 23.960999);
        assert_eq!(rows[0]["county"], "");
        assert_eq!(parse_effluent("not json").len(), 0);
    }
    #[test]
    fn parse_sewer_stats_fixture() {
        let body = r#"{"STASewageCount":"85","STATotalTreatedVolume":"368",
          "STAReceiver":"429","STAPowerUse":"2,906","STABOD":"7,982",
          "STACOD":"14,480","STASS":"7,719","STATAN":"1,459",
          "STATotalEmissions":"31","STACEtWwt":"0.228","Year":"115",
          "Month":"11","GHGIYear":"114"}"#;
        let st = parse_sewer_stats(body).unwrap();
        assert_eq!(st["plant_count"], 85.0);
        assert_eq!(st["receiver_10k_households"], 429.0);
        assert_eq!(st["power_10k_kwh_per_month"], 2906.0);
        assert!(parse_sewer_stats("{}").is_none());
    }
    #[test]
    fn sewer_snapshot_85_plants_with_coords() {
        let (rows, live) = parse_sewer(None);
        assert!(!live);
        assert_eq!(rows.len(), 85);
        for r in &rows {
            assert_eq!(r["category"], "sewer");
            let (lat, lon) = (r["lat"].as_f64().unwrap(), r["lon"].as_f64().unwrap());
            assert!((21.0..27.0).contains(&lat) && (118.0..123.0).contains(&lon),
                "{} coords out of Taiwan bbox", r["name"]);
            assert!(!r["county"].as_str().unwrap().is_empty());
        }
        // live roster join: unknown plant gets no fabricated coords
        let list = r#"{"totalCount":1,"data":[["臺北市","不存在的廠","False","x"]]}"#;
        let (rows, live) = parse_sewer(Some(list));
        assert!(live && rows.len() == 1);
        assert!(rows[0]["lat"].is_null() && rows[0]["status"] == "cannot_judge");
    }
    #[test]
    fn all_category_and_interleave_cover_every_category() {
        let mut pts = Vec::new();
        for cat in CATEGORIES {
            for i in 0..3 {
                pts.push(point(&format!("{cat}-{i}"), cat, "n", "桃園市", "中壢區",
                    Some(24.0), Some(121.0), Some(1.0), "m", "".into(), "", "s"));
            }
        }
        for c in ["", "all"] {
            let q = PointsQ { category: Some(c.into()), county: None,
                              district: None, q: None, limit: None };
            assert_eq!(filter_points(pts.clone(), &q).len(), CATEGORIES.len() * 3);
        }
        // truncated All response still contains every category
        let mut rows = interleave_by_category(pts);
        rows.truncate(CATEGORIES.len());
        let cats: std::collections::HashSet<&str> =
            rows.iter().map(|x| x["category"].as_str().unwrap()).collect();
        assert_eq!(cats.len(), CATEGORIES.len());
        assert_eq!(by_category(&rows).len(), CATEGORIES.len());
    }
    #[test]
    fn bilingual_fields_and_old_county_names() {
        assert_eq!(norm_county("桃園縣"), "桃園市");
        assert_eq!(county_en("桃園市"), "Taoyuan");
        assert_eq!(district_en("桃園市", "中壢區"), "Zhongli Dist.");
        assert_eq!(district_en("桃園市", "大溪鎮"), "Daxi Dist.");
        assert_eq!(unit_en("百萬m³"), "million m3");
        let p = point("x","tap_water","n","桃園市","中壢區",None,None,Some(1.0),
                      "公升/人/日","d".into(),"","s");
        assert_eq!(p["county_en"], "Taoyuan");
        assert_eq!(p["district_en"], "Zhongli Dist.");
        assert_eq!(p["unit_en"], "L/person/day");
    }
    #[test]
    fn twd97_conversion_matches_known_point() {
        let (lat, lon) = twd97_to_latlon(304914.84, 2764490.51);
        assert!((lat - 24.98739).abs() < 0.001, "{lat}");
        assert!((lon - 121.54397).abs() < 0.001, "{lon}");
    }
    #[test]
    fn parse_water_use_group_fixtures() {
        let ind = r#"[{"area":"1","status":"2","year":"109","totalconsumptionofwater":"459.52","selfintakeconsumptionofwater":"302.78","tapconsumptionofwater":"156.74"},
          {"area":"1","status":"1","year":"110","totalconsumptionofwater":"1","selfintakeconsumptionofwater":"1","tapconsumptionofwater":"0"}]"#;
        let (rows, y) = parse_industrial(ind);
        assert_eq!(y, "2020"); assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["value"], 459.52);
        assert!(rows[0]["name_en"].as_str().unwrap().contains("industrial"));
        // domestic duplicate county code -> county cannot judge, no marker
        let dom = r#"[{"countycode":"10015","status":"2","year":"109","serialnumber":"1","thedailydomesticconsumptionofwaterperpersonn":"382","tapconsumptionofwater":"1","selfintakeconsumptionofwater":"1","tapwaterpopulationserved":"1","totalpopulation":"2"},
          {"countycode":"10015","status":"2","year":"109","serialnumber":"2","thedailydomesticconsumptionofwaterperpersonn":"391","tapconsumptionofwater":"1","selfintakeconsumptionofwater":"1","tapwaterpopulationserved":"1","totalpopulation":"2"},
          {"countycode":"68000","status":"2","year":"109","serialnumber":"3","thedailydomesticconsumptionofwaterperpersonn":"351","tapconsumptionofwater":"1","selfintakeconsumptionofwater":"1","tapwaterpopulationserved":"1","totalpopulation":"2"}]"#;
        let (rows, y) = parse_domestic(dom);
        assert_eq!(y, "2020"); assert_eq!(rows.len(), 3);
        assert_eq!(rows.iter().filter(|r| r["county"] == "").count(), 2);
        assert!(rows.iter().filter(|r| r["county"] == "").all(|r| r["lat"].is_null()));
        assert_eq!(rows[2]["county"], "桃園市");
        let tap = r#"[{"year":"2025","executingunit":"桃園市","consumptionofwater":"100","populationserved":"10","thedailydomesticconsumptionofwaterperperson":"271.76"}]"#;
        let (rows, y) = parse_tap_water(tap);
        assert_eq!(y, "2025"); assert_eq!(rows[0]["value"], 271.8);
        assert!(rows[0]["detail_en"].as_str().unwrap().contains("coverage cannot be judged"));
        let desp = r#"[{"year":"2025","produntionplant":"甲廠","actualwaterrelease":"32.8","actualoperationtime":"351","seawaterintakecapacity":"86.32","outletcapacityofdensesalinewater":"53.52","remarks":"無"}]"#;
        let (rows, _) = parse_desal_plant(desp);
        assert_eq!(rows[0]["value"], 32.8);
        assert!(rows[0]["lat"].is_null());
        let flow = r#"[{"observationstatus":"現存","observatoryname":"景美","englishname":"CHING-MEI","rivername":"景美溪","englishrivername":"CHING-MEI CHI","locationbytwd97_xy":"304914.84 2764490.51","locationaddress":"台北市景美區中正路景美橋","englishaddress":"CHUNG-CHENG,CHING-MEI,TAIPEI","watershedarea":"114.95","obervationitems":"0,1,2","observatoryidentifier":"x1"},
          {"observationstatus":"已廢","observatoryname":"舊站","englishname":"OLD","locationbytwd97_xy":"304914.84 2764490.51"}]"#;
        let (rows, abolished) = parse_river_flow(flow);
        assert_eq!(rows.len(), 1); assert_eq!(abolished, 1);
        assert_eq!(rows[0]["status"], "cannot_judge");
        assert_eq!(rows[0]["name_en"], "CHING-MEI");
        assert_eq!(rows[0]["county"], "臺北市");
        assert!(rows[0]["lat"].as_f64().unwrap() > 24.9);
        let csv = "區處別,淨水場名稱,X座標(TWD97),Y座標(TWD97),主要供水轄區,原水來源\n1,新山淨水場,322645.4729,2780420.559,基隆市,基隆河\n1,乙淨水場,322645.4729,2780420.559,基隆市,基隆河\n";
        let rt = r#"[{"station_name":"新山淨水場","pH_value":"6.65","turbidity(NTU)":"0.61","residual_chlorine(mg/L)":"0.67","longitude":"121.718767","latitude":"25.13137"},
          {"station_name":"丙淨水場","pH_value":"7.0","turbidity(NTU)":"0.2","residual_chlorine(mg/L)":"0.5","longitude":"121.0","latitude":"24.0"}]"#;
        let rows = parse_tap_plant(csv, Some(rt));
        assert_eq!(rows.len(), 3); // 2 listed + 1 realtime-only
        assert_eq!(rows.iter().filter(|r| r["value"].is_number()).count(), 2);
        assert!(rows.iter().any(|r| r["status"] == "cannot_judge"));
    }
    #[test]
    fn parse_desal_latest_year_no_coords() {
        let body = r#"[{"productionplant":"甲廠","designedcapacity":"1000","year":"2024"},
          {"productionplant":"乙廠","designedcapacity":"500","year":"2025",
           "seawaterdesalinationtechnology":"RO逆滲透","operationandmanagementunit":"自來水公司",
           "completionyear":"2020-01-01T00:00:00","waterconsumption":"民生用水","remarks":"無"}]"#;
        let (rows, year) = parse_desal(body);
        assert_eq!(year, "2025");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["value"], 500.0);
        assert!(rows[0]["lat"].is_null() && rows[0]["lon"].is_null());
        assert_eq!(rows[0]["unit"], "");
    }

    #[test]
    fn ogc_geojson_bbox_and_xml_escape() {
        let p = point("res-1","reservoir","<甲>水庫","桃園市","大溪區",
            Some(24.8),Some(121.3),Some(55.0),"%","d".into(),"2026-12-27","s");
        let f = feature_geojson(&p);
        assert_eq!(f["type"], "Feature");
        assert_eq!(f["geometry"]["coordinates"][0], 121.3);
        assert_eq!(f["properties"]["status"], "ok");
        assert!(in_bbox(&p, parse_bbox("121,24,122,25")));
        assert!(!in_bbox(&p, parse_bbox("120,24,121,25")));
        assert!(parse_bbox("bad").is_none());
        assert_eq!(xml_escape("<a&b>"), "&lt;a&amp;b&gt;");
        let c = collection_json("subsurface", 0);
        assert_eq!(c["numberMatched"], 0);
        assert_eq!(category_title("reservoir").1, "Reservoir storage");
        // WMS 1.3 EPSG:4326 bbox is lat,lon and must be swapped
        let mut q = HashMap::new();
        q.insert("bbox".into(), "21,118,26.5,122.1".into());
        q.insert("crs".into(), "EPSG:4326".into());
        assert_eq!(wms_bbox(&q), Some((118.0, 21.0, 122.1, 26.5)));
        q.insert("crs".into(), "CRS:84".into());
        q.insert("bbox".into(), "118,21,122.1,26.5".into());
        assert_eq!(wms_bbox(&q), Some((118.0, 21.0, 122.1, 26.5)));
    }

    #[test]
    fn timeseries_stats_and_catalog() {
        let pts = vec![("2024".into(), Some(10.0)), ("2025".into(), None),
                       ("2026".into(), Some(15.0))];
        let st = ts_stats(&pts);
        assert_eq!(st["with_value"], 2);
        assert_eq!(st["change"], 5.0);
        assert_eq!(st["change_pct"], 50.0);
        assert_eq!(st["trend"], "up");
        assert_eq!(ts_stats(&[])["trend"], "cannot_judge");
        let cat = ts_catalog();
        assert!(cat["series"].as_array().unwrap().len() >= 10);
        let r = ts_response("reservoir", "all", "All", "All", "storage_pct", "%",
            pts, "s", "n", "n");
        assert_eq!(r["status"], "ok");
        assert_eq!(r["points"][1]["value"], Value::Null);
    }

    #[test]
    fn spi_gamma_and_norm_inv() {
        // gamma CDF known values: P(1,x)=1-e^-x; P(2,1)=1-2/e
        assert!((gamma_p(1.0, 1.0) - (1.0 - (-1.0f64).exp())).abs() < 1e-9);
        assert!((gamma_p(2.0, 1.0) - (1.0 - 2.0 / std::f64::consts::E)).abs() < 1e-9);
        assert_eq!(gamma_p(2.0, 0.0), 0.0);
        assert!((norm_inv(0.5)).abs() < 1e-9);
        assert!((norm_inv(0.975) - 1.959964).abs() < 1e-5);
        assert!((norm_inv(0.025) + 1.959964).abs() < 1e-5);
        // baseline ~ gamma-ish sample; current at mean -> SPI near 0,
        // very dry -> negative, very wet -> positive, monotone.
        let base: Vec<f64> = (0..30).map(|i| 200.0 + (i as f64) * 20.0).collect();
        let mean = base.iter().sum::<f64>() / 30.0;
        let (spi_mean, alpha, beta, q) = spi_from_baseline(&base, mean).unwrap();
        assert!(spi_mean.abs() < 0.35, "{spi_mean}");
        assert!(alpha > 0.0 && beta > 0.0 && q == 0.0);
        assert!(spi_from_baseline(&base, 50.0).unwrap().0 < -1.5);
        assert!(spi_from_baseline(&base, 1500.0).unwrap().0 > 1.5);
        assert!(spi_from_baseline(&base, 300.0).unwrap().0
            < spi_from_baseline(&base, 600.0).unwrap().0);
        // zero-rain baseline entries mix in via q; too-short baseline fails
        let mut with_zero = base.clone(); with_zero[0] = 0.0; with_zero[1] = 0.0;
        let (_, _, _, q) = spi_from_baseline(&with_zero, 0.0).unwrap();
        assert!((q - 2.0 / 30.0).abs() < 1e-9);
        assert!(spi_from_baseline(&base[..10], 100.0).is_none());
        assert_eq!(spi_class(-2.5).1, "extremely dry");
        assert_eq!(spi_class(0.0).1, "near normal");
        assert_eq!(taipei_ymd(0), (1970, 1, 1));
        assert_eq!(shift_month(2026, 1, -1), (2025, 12));
        assert_eq!(days_in_month(2024, 2), 29);
    }
    #[test]
    fn spi_monthly_window_requires_full_coverage() {
        // Sep-Nov 2026 full, one null day in Oct -> window None
        let mut times = Vec::new(); let mut vals = Vec::new();
        for (m, dim) in [(9, 30), (10, 31), (11, 30)] {
            for d in 1..=dim {
                times.push(format!("2026-{m:02}-{d:02}"));
                vals.push(if m == 10 && d == 1 { Value::Null } else { json!(1.0) });
            }
        }
        let body = json!({"daily":{"time":times,"precipitation_sum":vals}}).to_string();
        let monthly = monthly_precip(&body);
        assert_eq!(window_rain(&monthly, 2026, 11, 1), Some(30.0));
        assert_eq!(window_rain(&monthly, 2026, 11, 3), None);
        assert_eq!(window_rain(&monthly, 2026, 10, 1), None);
    }
    #[test]
    fn flood_level_and_station_norm() {
        assert_eq!(flood_level(10.5, Some(10.5), Some(8.3), Some(5.4)), "level1");
        assert_eq!(flood_level(9.0, Some(10.5), Some(8.3), Some(5.4)), "level2");
        assert_eq!(flood_level(6.0, Some(10.5), Some(8.3), Some(5.4)), "level3");
        assert_eq!(flood_level(5.0, Some(10.5), Some(8.3), Some(5.4)), "none");
        // unset level3: below level2 is none (lowest set threshold)
        assert_eq!(flood_level(6.0, Some(10.5), Some(8.3), None), "none");
        assert_eq!(flood_level(9.0, Some(10.5), None, None), "none");
        assert_eq!(norm_station("牛鬥(3)"), "牛鬥");
        assert_eq!(norm_station("竹林大橋(左岸)"), "竹林大橋");
        assert_eq!(norm_station("台北橋-NB"), norm_station("臺北橋"));
        assert_eq!(norm_station("大津橋(1) -NB"), "大津橋");
        assert_eq!(norm_station("秀姑巒溪"), "秀姑巒溪".replace('巒', "巒"));
        assert_eq!(norm_station("Ａ１２站"), "A12站");
        assert_eq!(county_en("未知"), "Unknown");
        assert_eq!(district_en("臺北市", "木柵區"), "Muzha Dist.");
    }
    #[test]
    fn indicator_bands_median_percentile_epoch() {
        assert_eq!(storage_band(10.0), "severe_low");
        assert_eq!(storage_band(20.0), "low");
        assert_eq!(storage_band(55.0), "watch");
        assert_eq!(storage_band(80.0), "high");
        assert_eq!(median(vec![1.0, 3.0, 2.0]), Some(2.0));
        assert_eq!(median(vec![1.0, 3.0]), Some(2.0));
        assert_eq!(percentile(vec![0.0, 10.0, 20.0, 30.0], 0.5), Some(20.0));
        // 2026-12-27T08:00:00Z == 2026-12-27T16:00:00+08:00
        assert_eq!(parse_iso_epoch("2026-12-27T08:00:00Z"),
                   parse_iso_epoch("2026-12-27T16:00:00+08:00"));
        assert!(parse_iso_epoch("2025").is_none());
    }

    #[test]
    fn wra_official_pages_parsers() {
        let this = r#"[{"mmdd":"1227","thiswater":20440.588,"lastwater":null,"avgwater":0,"isFake":true},{"mmdd":"1228","thiswater":null,"isFake":false}]"#;
        let avg = r#"[{"lastwater":20000.0,"avgwater":18000.0},{"lastwater":19900.0,"avgwater":17900.0}]"#;
        let pts = merge_hydrograph(this, avg, "storage");
        assert_eq!(pts[0]["this_year"], 204.406);
        assert_eq!(pts[0]["last_year"], 200.0);
        assert_eq!(pts[0]["five_year_avg"], 180.0);
        assert_eq!(pts[0]["is_fake"], true);
        let early = parse_early_warning(r#"<p>現行水情燈號發布日期 115年5月26日</p><img src="https://www-ws.wra.gov.tw/001/Upload/401/relpic/0/EarlyWarningMap_20260526.png?d=1"><a href="https://www-ws.wra.gov.tw/001/Upload/401/relpic/0/NewsEarlyWarningImg20260526.png?t=1">下載</a>"#);
        assert_eq!(early["published_date"], "2026-05-26");
        assert_eq!(early["regional_status"], "cannot_judge");
        assert!(early["map_image_url"].as_str().unwrap().contains("EarlyWarningMap_20260526"));
        assert_eq!(parse_river_basins(r#"<li><a href="javascript:void(0)" title="淡水河">淡水河</a></li>"#), vec!["淡水河"]);
        let river = parse_river_stations(r#"<div class="river-title">淡水河</div><div class="station"><span>站名：</span>甲橋</div><span>一級警戒：10.5m</span><span>二級警戒：9.0m</span><div>目前水位：9.5m</div><div class="river-title">淡水河</div><div class="station"><span>站名：</span>乙橋</div><span>一級警戒：10.5m</span><div>目前水位： m</div>"#, "淡水河");
        assert_eq!(river.len(), 2);
        assert_eq!(river[0]["status"], "level2");
        assert_eq!(river[1]["status"], "cannot_judge");
        let links = parse_latest_links("EarlyWarning.aspx?n=18804&amp;sms=9114 ReservoirWarningImage.aspx?n=46045 ReservoirWarningTable.aspx?n=46046 ReservoirWarning.aspx?n=46047 RiverWarning.aspx?n=46048");
        assert_eq!(links.len(), 5);
        assert_eq!(wra_sources().len(), 4);
    }

    #[test]
    fn live_camera_links_only_no_faked_points() {
        assert!(CATEGORIES.contains(&"live_camera"));
        assert_eq!(CATEGORIES.len(), 16);
        assert_eq!(category_title("live_camera").1, "Live cameras");
        let v = live_cameras();
        assert_eq!(v["status"], "cannot_judge");
        assert_eq!(v["count"], 0);
        assert_eq!(v["points"].as_array().unwrap().len(), 0);
        let links = v["links"].as_array().unwrap();
        assert_eq!(links.len(), 2);
        assert_eq!(links[0]["url"], "https://tw.live/wra/");
        assert_eq!(links[1]["url"], "https://tw.live/");
        for l in links {
            for k in ["name_en", "source_en"] {
                assert!(!l[k].as_str().unwrap().chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)), "{k}");
            }
        }
        assert!(!v["note_en"].as_str().unwrap().chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)));
    }
}
