// Taiwan Water Hub — unified water-resources GIS / 台灣統一水資源 GIS 圖台
// Creator: HHHuang. License: MIT.
//
// Nine categories: reservoir storage, water rights, river level,
// groundwater, subsurface flow, effluent, reclaimed water, desalination,
// sewer (public wastewater treatment plants).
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
//   - Subsurface flow / reclaimed water: no keyless feed found, shown
//     as "cannot judge" with official entry links — never fabricated,
//     never marked safe/normal/compliant.
// Upstream fetch uses the system curl subprocess (WAF blocks some TLS
// fingerprints); cache 600s with stale fallback. Binds 127.0.0.1:8936
// by default, systemd socket activation (fd 3), IDLE_TIMEOUT_SECS idle
// exit, BIND_ADDR/PORT overrides, graceful exit(1) on bind failure.

#[cfg(feature = "mimalloc")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

use axum::{
    extract::{Query, State},
    http::{header, StatusCode},
    response::{Html, IntoResponse, Json, Response},
    routing::get,
    Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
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
    if t.is_empty() { t = "未知".into(); }
    t
}
fn fnum(v: &Value) -> Option<f64> {
    v.as_f64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok()))
}

#[derive(Clone)]
struct App {
    cache: Arc<Mutex<HashMap<String, (Instant, String)>>>,
    last_activity: Arc<Mutex<Instant>>,
}

async fn curl_text(url: &str) -> Result<String, String> {
    let out = tokio::process::Command::new("curl")
        .args(["-sS", "-m", "40", "-A", "taiwan-water-hub/1.2 (open source; contact via GitHub)", url])
        .output().await.map_err(|e| format!("curl spawn failed: {e}"))?;
    if out.stdout.is_empty() {
        return Err(format!("upstream empty response (curl exit {:?})", out.status.code()));
    }
    String::from_utf8(out.stdout).map_err(|e| format!("upstream not utf8: {e}"))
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

fn point(id: &str, cat: &str, name: &str, county: &str, district: &str,
         lat: Option<f64>, lon: Option<f64>, value: Option<f64>, unit: &str,
         detail: String, observed: &str, source: &str) -> Value {
    json!({"id":id,"category":cat,"name":name,"county":county,"district":district,
        "lat":lat,"lon":lon,"value":value,"unit":unit,
        "status": if value.is_some() {"ok"} else {"cannot_judge"},
        "detail":detail,"observed_at":observed,"source":source})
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
        out.push(point(
            &format!("eff-{}", r["@iot.id"].as_i64().unwrap_or(0)),
            "effluent", name, "", "", lat, lon, val, unit,
            format!("污水放水量感測器最新值（量測時間見 observed_at，部分測站較舊）；{} {}；縣市/區未提供，不推測；放水量不等於放流水水質合格",
                props["authority_type"].as_str().unwrap_or(""),
                props["authority"].as_str().unwrap_or("")),
            when,
            "國網中心 CKAN wra04 污水放水量感測器 / STA 水資源物聯網（國土管理署）"));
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
        out.push(point(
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
            "水利署開放資料 現有海水淡化廠概況（data.gov.tw 139023 年報）"));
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
        out.push(point(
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
            "國土管理署公共污水處理廠智慧管理雲平台 scloud.nlma.gov.tw"));
    }
    (out, live)
}

async fn build_points(app: &App) -> (Vec<Value>, Vec<Value>) {
    let mut pts: Vec<Value> = Vec::new();
    let mut sources: Vec<Value> = Vec::new();
    let mut src = |cat: &str, zh: &str, en: &str, status: &str, n: usize,
                   url: &str, note_zh: &str, note_en: &str, err: Option<String>| {
        sources.push(json!({"category":cat,"name_zh":zh,"name_en":en,"status":status,
            "count":n,"official_url":url,"note_zh":note_zh,"note_en":note_en,"error":err}));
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
                        let id = p["COMPARE_ID"].as_i64().map(|i| i.to_string()).unwrap_or_default();
                        let st = latest.get(&id);
                        let eff = st.and_then(|r| fnum(&r["effectivewaterstoragecapacity"]));
                        let pct = match (eff, cap.get(&id)) {
                            (Some(e), Some(c)) if *c > 0.0 => Some((e / c * 1000.0).round() / 10.0),
                            _ => None,
                        };
                        let lvl = st.and_then(|r| fnum(&r["waterlevel"]));
                        pts.push(point(&format!("res-{id}"), "reservoir",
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
                            "水利署開放資料水庫水情/營運 + ArcGIS GIC_WMS 圖層86"));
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
                for (zh, _en, lat, lon) in COUNTIES {
                    if let Some((cnt, vol)) = agg.get(*zh) {
                        pts.push(point(&format!("wr-{zh}"), "water_rights",
                            &format!("{zh}水權彙總"), zh, "", Some(*lat), Some(*lon),
                            Some(*cnt as f64), "件",
                            format!("中央主管機關有效水權 {cnt} 件；年登記引用水量約 {:.2} 億m³（登記量非實際耗水；標記為縣市約略中心，非取水位置）", vol / 1e8),
                            &snap, "水利署開放資料 中央主管機關有效水權（月快照）"));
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
    for (cat, zh, en, url) in [
        ("river","河川水位","River level", IOW_RIVER),
        ("groundwater","地下水","Groundwater", IOW_GW),
    ] {
        let mut n = 0usize; let mut err = None;
        match fetch_cached(app, url).await {
            Ok((b, _, _)) => {
                if let Ok(Value::Array(a)) = serde_json::from_str::<Value>(&b) {
                    for s in &a {
                        let m = s["Measurements"].as_array().and_then(|x| x.first());
                        pts.push(point(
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
                            "水利署水資源物聯網 IoW"));
                        n += 1;
                    }
                }
            }
            Err(e) => err = Some(e),
        }
        src(cat, zh, en, if n>0 {"live"} else {"cannot_judge"}, n,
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

    // 8-9 no keyless feed found: official entry + cannot judge.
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
    (pts, sources)
}

#[derive(Deserialize, Default)]
struct PointsQ {
    category: Option<String>, county: Option<String>, district: Option<String>,
    q: Option<String>, limit: Option<usize>,
}

fn filter_points(pts: Vec<Value>, p: &PointsQ) -> Vec<Value> {
    let q = p.q.clone().unwrap_or_default();
    pts.into_iter().filter(|x| {
        p.category.as_deref().map(|c| c.is_empty() || x["category"] == c).unwrap_or(true)
        && p.county.as_deref().map(|c| c.is_empty() || x["county"] == c).unwrap_or(true)
        && p.district.as_deref().map(|c| c.is_empty() || x["district"] == c).unwrap_or(true)
        && (q.is_empty() || x["name"].as_str().unwrap_or("").contains(&q)
            || x["county"].as_str().unwrap_or("").contains(&q)
            || x["district"].as_str().unwrap_or("").contains(&q)
            || x["detail"].as_str().unwrap_or("").contains(&q))
    }).collect()
}

async fn touch(app: &App) { *app.last_activity.lock().unwrap() = Instant::now(); }

async fn index(State(app): State<App>) -> Html<&'static str> { touch(&app).await; Html(INDEX) }
async fn health(State(app): State<App>) -> Json<Value> {
    touch(&app).await;
    Json(json!({"status":"ok","service":"taiwan-water-hub","version":env!("CARGO_PKG_VERSION"),"time":now_epoch()}))
}
async fn api_sources(State(app): State<App>) -> Json<Value> {
    touch(&app).await;
    let (_pts, sources) = build_points(&app).await;
    Json(json!({"sources":sources,"note":"cannot_judge means no keyless data; never means safe/normal/compliant"}))
}
async fn api_points(State(app): State<App>, Query(p): Query<PointsQ>) -> Json<Value> {
    touch(&app).await;
    let (pts, sources) = build_points(&app).await;
    let total = pts.len();
    let mut rows = filter_points(pts, &p);
    let matched = rows.len();
    rows.truncate(p.limit.unwrap_or(3000).min(5000));
    let counties: Vec<&str> = COUNTIES.iter().map(|c| c.0).collect();
    Json(json!({"total":total,"matched":matched,"returned":rows.len(),
        "points":rows,"sources":sources,"counties":counties}))
}
async fn api_stats(State(app): State<App>) -> Json<Value> {
    touch(&app).await;
    let (pts, sources) = build_points(&app).await;
    let mut by_cat: HashMap<String, (usize, usize)> = HashMap::new();
    let mut by_county: HashMap<String, usize> = HashMap::new();
    for x in &pts {
        let e = by_cat.entry(x["category"].as_str().unwrap_or("").into()).or_default();
        e.0 += 1; if x["status"] == "ok" { e.1 += 1; }
        *by_county.entry(x["county"].as_str().unwrap_or("").into()).or_default() += 1;
    }
    Json(json!({"total_points":pts.len(),
        "by_category":by_cat.iter().map(|(k,(t,ok))| json!({"category":k,"total":t,"with_value":ok,"cannot_judge":t-ok})).collect::<Vec<_>>(),
        "by_county":by_county,"sources":sources}))
}
async fn api_csv(State(app): State<App>, Query(p): Query<PointsQ>) -> Response {
    touch(&app).await;
    let (pts, _) = build_points(&app).await;
    let rows = filter_points(pts, &p);
    let mut out = String::from("\u{feff}category,name,county,district,lat,lon,value,unit,status,observed_at,source\n");
    let esc = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
    for x in &rows {
        out.push_str(&format!("{},{},{},{},{},{},{},{},{},{},{}\n",
            esc(x["category"].as_str().unwrap_or("")), esc(x["name"].as_str().unwrap_or("")),
            esc(x["county"].as_str().unwrap_or("")), esc(x["district"].as_str().unwrap_or("")),
            x["lat"], x["lon"], x["value"], esc(x["unit"].as_str().unwrap_or("")),
            esc(x["status"].as_str().unwrap_or("")), esc(x["observed_at"].as_str().unwrap_or("")),
            esc(x["source"].as_str().unwrap_or(""))));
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

fn app_router(app: App) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/api/health", get(health))
        .route("/api/sources", get(api_sources))
        .route("/api/points", get(api_points))
        .route("/api/stats", get(api_stats))
        .route("/api/sewer", get(api_sewer))
        .route("/api/export.csv", get(api_csv))
        .with_state(app)
}

#[tokio::main]
async fn main() {
    let app = App { cache: Arc::new(Mutex::new(HashMap::new())),
                    last_activity: Arc::new(Mutex::new(Instant::now())) };
    let last = app.last_activity.clone();
    let router = app_router(app);

    // systemd socket activation (fd 3) or direct bind 127.0.0.1:8936
    let listener = if std::env::var("LISTEN_FDS").map(|v| v != "0").unwrap_or(false) {
        #[cfg(unix)]
        {
            use std::os::unix::io::FromRawFd;
            let std_listener = unsafe { std::net::TcpListener::from_raw_fd(3) };
            if let Err(e) = std_listener.set_nonblocking(true) {
                eprintln!("error: socket-activation listener: {e}"); std::process::exit(1);
            }
            match tokio::net::TcpListener::from_std(std_listener) {
                Ok(v) => v,
                Err(e) => { eprintln!("error: socket-activation listener: {e}"); std::process::exit(1); }
            }
        }
        #[cfg(not(unix))]
        {
            let port: u16 = std::env::var("PORT").ok().and_then(|s| s.parse().ok()).unwrap_or(8936);
            match tokio::net::TcpListener::bind(std::env::var("BIND_ADDR").unwrap_or_else(|_| format!("127.0.0.1:{port}"))).await {
                Ok(v) => v,
                Err(e) => { eprintln!("error: cannot bind: {e} (address already in use or invalid; set PORT or BIND_ADDR to a free address)"); std::process::exit(1); }
            }
        }
    } else {
        let port: u16 = std::env::var("PORT").ok().and_then(|s| s.parse().ok()).unwrap_or(8936);
        match tokio::net::TcpListener::bind(std::env::var("BIND_ADDR").unwrap_or_else(|_| format!("127.0.0.1:{port}"))).await {
            Ok(v) => v,
            Err(e) => { eprintln!("error: cannot bind: {e} (address already in use or invalid; set PORT or BIND_ADDR to a free address)"); std::process::exit(1); }
        }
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
}
