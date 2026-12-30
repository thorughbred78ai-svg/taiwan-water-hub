//! Unified collector schema `tw-collector/1` (AquaScope-style):
//! every point/source carries the same evidence / datum / unit /
//! quality fields so consumers never have to guess what a value is.
//!
//! Evidence kinds: `observed` 實測 (sensor / gauge / realtime feed),
//! `satellite` 衛星 (remote sensing; NO satellite source is integrated
//! yet — declared in the catalog as cannot_judge, never fabricated),
//! `model` 模型 (reanalysis / computed index, e.g. ERA5 SPI),
//! `registry` 登錄/設計 (official registry, design values, notices),
//! `statistics` 統計申報 (annual reported aggregates),
//! `cannot_judge` 無法判讀 (no keyless data; never safe/normal).
//! A point whose value is missing always reports
//! `evidence.kind = "cannot_judge"` and keeps the would-be kind in
//! `evidence.underlying_kind`, so a missing measurement is never
//! dressed up as an observation.
//!
//! Creator: HHHuang. License: MIT.

use serde_json::{json, Value};

pub const SCHEMA: &str = "tw-collector/1";

pub fn evidence_label(kind: &str) -> (&'static str, &'static str) {
    match kind {
        "observed" => ("實測", "Observed"),
        "satellite" => ("衛星", "Satellite"),
        "model" => ("模型", "Model"),
        "registry" => ("登錄/設計", "Registry/design"),
        "statistics" => ("統計申報", "Reported statistics"),
        "mixed" => ("混合證據", "Mixed evidence"),
        "local_file" => ("本機檔案（來源未驗證）", "Local file (provenance unverified)"),
        _ => ("無法判讀", "Cannot judge"),
    }
}

pub fn evidence_kinds() -> Value {
    json!([
        {"kind":"observed","label_zh":"實測","label_en":"Observed",
         "meaning":"Sensor/gauge/realtime feed measurement. / 感測器、測站或即時 feed 量測。"},
        {"kind":"satellite","label_zh":"衛星","label_en":"Satellite",
         "meaning":"Satellite remote-sensing derived. No satellite source is integrated yet; the catalog entry is cannot_judge, never fabricated. / 衛星遙測衍生；目前未串接任何衛星來源，目錄標 cannot_judge，不假造。"},
        {"kind":"model","label_zh":"模型","label_en":"Model",
         "meaning":"Model/reanalysis/computed index (e.g. ERA5 SPI); not an official observation or warning. / 模型、再分析或計算指標（如 ERA5 SPI）；非官方觀測或警戒。"},
        {"kind":"registry","label_zh":"登錄/設計","label_en":"Registry/design",
         "meaning":"Official registry, design capacity or notice; not a realtime measurement. / 官方登錄、設計值或公告；非即時量測。"},
        {"kind":"statistics","label_zh":"統計申報","label_en":"Reported statistics",
         "meaning":"Annual/periodic reported aggregates. / 年度或定期申報彙總。"},
        {"kind":"mixed","label_zh":"混合證據","label_en":"Mixed evidence",
         "meaning":"Aggregate of several kinds; read each record/section's own evidence. / 多種證據彙總；以各筆/各區塊自身標示為準。"},
        {"kind":"cannot_judge","label_zh":"無法判讀","label_en":"Cannot judge",
         "meaning":"No keyless data or missing value. Never means safe/normal/compliant. / 無免金鑰資料或值缺失；絕不代表安全/正常/合格。"},
    ])
}

/// Static per-category collector metadata:
/// (category, source_id, evidence, mode, horizontal datum,
///  vertical/reference datum, default unit, comparable, flags)
struct Meta {
    category: &'static str,
    source_id: &'static str,
    evidence: &'static str,
    mode: &'static str,
    horizontal: &'static str,
    vertical: &'static str,
    unit: &'static str,
    comparable: bool,
    flags: &'static [&'static str],
}

const META: &[Meta] = &[
    Meta { category: "reservoir", source_id: "wra_reservoir", evidence: "observed", mode: "live",
        horizontal: "EPSG:4326", vertical: "reservoir_level_datum_not_stated", unit: "%",
        comparable: true, flags: &["derived_ratio", "level_datum_not_stated"] },
    Meta { category: "water_rights", source_id: "wra_water_rights", evidence: "registry", mode: "snapshot",
        horizontal: "approximate_county_centre_not_withdrawal_location", vertical: "not_applicable",
        unit: "件", comparable: true, flags: &["aggregate", "registered_not_actual_consumption"] },
    Meta { category: "river", source_id: "wra_iow_river", evidence: "observed", mode: "live",
        horizontal: "EPSG:4326_as_published_crs_not_stated", vertical: "station_datum_mixed_relative_absolute",
        unit: "m", comparable: false, flags: &["datum_mixed", "unit_varies_by_station", "not_directly_comparable"] },
    Meta { category: "groundwater", source_id: "wra_iow_groundwater", evidence: "observed", mode: "live",
        horizontal: "EPSG:4326_as_published_crs_not_stated", vertical: "station_datum_mixed_relative_absolute",
        unit: "m", comparable: false, flags: &["datum_mixed", "not_directly_comparable"] },
    Meta { category: "subsurface", source_id: "subsurface_gap", evidence: "cannot_judge", mode: "cannot_judge",
        horizontal: "cannot_judge", vertical: "cannot_judge", unit: "",
        comparable: false, flags: &["no_keyless_source"] },
    Meta { category: "effluent", source_id: "sta_effluent", evidence: "observed", mode: "live",
        horizontal: "EPSG:4326_as_published_crs_not_stated", vertical: "not_applicable", unit: "m3",
        comparable: false, flags: &["discharge_volume_not_effluent_quality", "freshness_varies_by_station"] },
    Meta { category: "reclaimed", source_id: "reclaimed_gap", evidence: "cannot_judge", mode: "cannot_judge",
        horizontal: "cannot_judge", vertical: "cannot_judge", unit: "",
        comparable: false, flags: &["no_keyless_source"] },
    Meta { category: "desalination", source_id: "wra_desalination_annual", evidence: "registry", mode: "snapshot",
        horizontal: "no_coordinates_in_dataset", vertical: "not_applicable", unit: "",
        comparable: false, flags: &["designed_capacity_not_production", "unit_not_stated_upstream", "no_coordinates"] },
    Meta { category: "sewer", source_id: "nlma_sewer", evidence: "registry", mode: "live_roster_snapshot_design",
        horizontal: "EPSG:4326_as_published_crs_not_stated", vertical: "not_applicable", unit: "CMD",
        comparable: true, flags: &["design_flow_not_actual_flow", "design_not_effluent_quality", "coordinates_snapshot"] },
    Meta { category: "industrial_water", source_id: "wra_industrial_water", evidence: "statistics", mode: "snapshot",
        horizontal: "regional_aggregate_centre", vertical: "annual_reference_period", unit: "百萬m³",
        comparable: true, flags: &["aggregate", "approved_years_only"] },
    Meta { category: "domestic_water", source_id: "wra_domestic_water", evidence: "statistics", mode: "snapshot",
        horizontal: "county_aggregate_centre", vertical: "annual_reference_period", unit: "公升/人/日",
        comparable: true, flags: &["aggregate", "approved_years_only"] },
    Meta { category: "tap_water", source_id: "wra_tap_water", evidence: "statistics", mode: "snapshot",
        horizontal: "county_aggregate_centre", vertical: "annual_reference_period", unit: "公升/人/日",
        comparable: true, flags: &["aggregate"] },
    Meta { category: "desalination_plant", source_id: "wra_desalination_plant", evidence: "statistics", mode: "snapshot",
        horizontal: "no_coordinates_in_dataset", vertical: "annual_reference_period", unit: "萬m³/年",
        comparable: true, flags: &["actual_production_annual", "no_coordinates"] },
    Meta { category: "river_flow", source_id: "wra_river_flow_registry", evidence: "cannot_judge", mode: "snapshot_registry_value_cannot_judge",
        horizontal: "TWD97_converted_to_EPSG:4326", vertical: "station_datum_not_stated", unit: "m3/s",
        comparable: false, flags: &["station_registry_only", "realtime_flow_no_keyless_source", "flow_not_derived_from_level"] },
    Meta { category: "tap_plant", source_id: "taiwater_tap_plant", evidence: "observed", mode: "live",
        horizontal: "TWD97_converted_or_feed_EPSG:4326", vertical: "not_applicable", unit: "NTU",
        comparable: false, flags: &["realtime_feed_no_timestamp", "freshness_cannot_judge", "quality_not_output_volume"] },
    Meta { category: "live_camera", source_id: "tw_live_links", evidence: "cannot_judge", mode: "link_only",
        horizontal: "cannot_judge", vertical: "cannot_judge", unit: "",
        comparable: false, flags: &["official_links_only", "no_structured_points_ingested"] },
    Meta { category: "wra_hydrograph", source_id: "wra_hydrograph", evidence: "observed", mode: "live",
        horizontal: "not_applicable", vertical: "reservoir_level_datum_not_stated", unit: "m",
        comparable: false, flags: &["daily_series", "upstream_is_fake_flags_kept"] },
    Meta { category: "wra_early_warning", source_id: "wra_early_warning", evidence: "registry", mode: "live",
        horizontal: "not_applicable", vertical: "not_applicable", unit: "",
        comparable: false, flags: &["regional_lights_image_only", "regional_status_cannot_judge"] },
    Meta { category: "wra_river_warning", source_id: "wra_river_warning", evidence: "observed", mode: "live",
        horizontal: "not_applicable", vertical: "station_warning_datum", unit: "m",
        comparable: false, flags: &["official_fragment_no_timestamp", "freshness_cannot_judge"] },
    Meta { category: "wra_latest", source_id: "wra_latest_links", evidence: "registry", mode: "link_only",
        horizontal: "not_applicable", vertical: "not_applicable", unit: "",
        comparable: false, flags: &["official_links_only"] },
    Meta { category: "spi", source_id: "open_meteo_era5_spi", evidence: "model", mode: "live",
        horizontal: "ERA5_grid_point_EPSG:4326", vertical: "baseline_1991_2020_same_window", unit: "SPI (dimensionless)",
        comparable: true, flags: &["reanalysis_not_official_observation", "not_official_drought_warning", "representative_grid_not_county_average"] },
    Meta { category: "satellite", source_id: "satellite_gap", evidence: "satellite", mode: "cannot_judge",
        horizontal: "cannot_judge", vertical: "cannot_judge", unit: "",
        comparable: false, flags: &["no_satellite_source_integrated", "declared_gap_never_fabricated"] },
];

fn meta_for(category: &str) -> Option<&'static Meta> {
    META.iter().find(|m| m.category == category)
}

pub fn unit_meta(unit: &str) -> Value {
    let (symbol, zh, en, si): (&str, &str, &str, &str) = match unit {
        "%" => ("%", "百分比（蓄水率）", "percent (storage rate)", "1"),
        "m" | "M" => ("m", "公尺（水位，基準依站）", "metre (level, station datum)", "m"),
        "cm" => ("cm", "公分（水位，基準依站）", "centimetre (level, station datum)", "0.01 m"),
        "m3" => ("m3", "立方公尺（放水量）", "cubic metre (discharge volume)", "m3"),
        "m3/s" => ("m3/s", "立方公尺/秒（流量）", "cubic metre per second (flow)", "m3/s"),
        "CMD" => ("CMD", "立方公尺/日（設計平均水量）", "cubic metre per day (design average flow)", "m3/d"),
        "NTU" => ("NTU", "濁度 NTU", "turbidity NTU", "NTU"),
        "件" => ("件", "件（水權登記件數）", "cases (registered water rights)", "1"),
        "萬m³" => ("萬m³", "萬立方公尺", "10k cubic metres", "10000 m3"),
        "萬m³/年" => ("萬m³/年", "萬立方公尺/年", "10k cubic metres per year", "10000 m3/a"),
        "百萬m³" => ("百萬m³", "百萬立方公尺", "million cubic metres", "1000000 m3"),
        "公升/人/日" => ("公升/人/日", "公升/人/日", "litres per person per day", "L/person/d"),
        "mm" => ("mm", "毫米（雨量）", "millimetre (precipitation)", "mm"),
        "SPI (dimensionless)" => ("SPI", "SPI 無因次指標", "SPI dimensionless index", "1"),
        "" => ("", "單位未標示/無法判讀", "unit not stated / cannot judge", "cannot_judge"),
        other => (other, other, other, "as_published"),
    };
    json!({"symbol": symbol, "name_zh": zh, "name_en": en, "si_equivalent": si,
           "stated": !unit.is_empty()})
}

fn evidence_value(kind: &str, underlying: Option<&str>) -> Value {
    let (zh, en) = evidence_label(kind);
    let mut v = json!({"kind": kind, "label_zh": zh, "label_en": en});
    if let Some(u) = underlying {
        if u != kind {
            let (uzh, uen) = evidence_label(u);
            v["underlying_kind"] = json!(u);
            v["underlying_label_zh"] = json!(uzh);
            v["underlying_label_en"] = json!(uen);
        }
    }
    v
}

fn datum_value(m: Option<&Meta>) -> Value {
    match m {
        Some(m) => json!({"horizontal": m.horizontal, "vertical_or_reference": m.vertical}),
        None => json!({"horizontal": "cannot_judge", "vertical_or_reference": "cannot_judge"}),
    }
}

/// Annotate one unified point in place (legacy fields untouched).
pub fn annotate_point(p: &mut Value) {
    let category = p["category"].as_str().unwrap_or("").to_string();
    let unit = p["unit"].as_str().unwrap_or("").to_string();
    let has_value = p["value"].is_number();
    let observed = p["observed_at"].as_str().unwrap_or("").to_string();
    let m = meta_for(&category);
    let underlying = m.map(|m| m.evidence).unwrap_or("cannot_judge");
    let kind = if has_value && underlying != "cannot_judge" {
        underlying
    } else {
        "cannot_judge"
    };
    let mut flags: Vec<&str> = m.map(|m| m.flags.to_vec()).unwrap_or_default();
    if !has_value {
        flags.push("value_missing");
    }
    if observed.is_empty() {
        flags.push("observed_at_missing");
    }
    if unit.is_empty() && has_value {
        flags.push("unit_not_stated_upstream");
    }
    flags.sort_unstable();
    flags.dedup();
    let quality_status = if !has_value {
        "cannot_judge"
    } else if unit.is_empty() || observed.is_empty() {
        "degraded"
    } else {
        "ok"
    };
    p["schema"] = json!(SCHEMA);
    p["source_id"] = json!(m.map(|m| m.source_id).unwrap_or("unknown"));
    p["evidence"] = evidence_value(kind, Some(underlying));
    p["datum"] = datum_value(m);
    p["unit_meta"] = unit_meta(&unit);
    p["quality"] = json!({
        "status": quality_status,
        "flags": flags,
        "comparable_across_stations": m.map(|m| m.comparable).unwrap_or(false),
        "freshness": if observed.is_empty() { "cannot_judge" } else { "as_observed_at" },
    });
}

/// Annotate one runtime source row in place.
pub fn annotate_source(s: &mut Value) {
    let category = s["category"].as_str().unwrap_or("").to_string();
    let status = s["status"].as_str().unwrap_or("").to_string();
    let m = meta_for(&category);
    let underlying = m.map(|m| m.evidence).unwrap_or("cannot_judge");
    let kind = if status == "cannot_judge" {
        "cannot_judge"
    } else {
        underlying
    };
    s["schema"] = json!(SCHEMA);
    s["source_id"] = json!(m.map(|m| m.source_id).unwrap_or("unknown"));
    s["evidence"] = evidence_value(kind, Some(underlying));
    s["datum"] = datum_value(m);
    s["unit_meta"] = unit_meta(m.map(|m| m.unit).unwrap_or(""));
    s["collector"] = json!({
        "mode": m.map(|m| m.mode).unwrap_or("cannot_judge"),
        "comparable_across_stations": m.map(|m| m.comparable).unwrap_or(false),
        "flags": m.map(|m| m.flags.to_vec()).unwrap_or_default(),
    });
    s["quality"] = json!({
        "status": if status == "cannot_judge" { "cannot_judge" } else if status == "snapshot" { "degraded" } else { "ok" },
        "flags": m.map(|m| m.flags.to_vec()).unwrap_or_default(),
    });
}

/// Static source catalog (declared collector contract, incl. gaps).
pub fn catalog() -> Vec<Value> {
    META.iter()
        .map(|m| {
            let declared_status = if m.mode == "cannot_judge" {
                "cannot_judge"
            } else if m.mode.starts_with("snapshot") {
                "snapshot"
            } else if m.mode == "link_only" {
                "cannot_judge"
            } else {
                "live"
            };
            json!({
                "category": m.category, "source_id": m.source_id,
                "declared_status": declared_status,
                "evidence": evidence_value(
                    if declared_status == "cannot_judge" { "cannot_judge" } else { m.evidence },
                    Some(m.evidence)),
                "datum": datum_value(Some(m)),
                "unit_meta": unit_meta(m.unit),
                "collector": {"mode": m.mode,
                    "comparable_across_stations": m.comparable, "flags": m.flags},
            })
        })
        .collect()
}

pub fn schema_doc() -> Value {
    json!({
        "schema": SCHEMA,
        "record_fields": ["schema","source_id","category","id","name","name_en",
            "county","county_en","district","district_en","lat","lon","value",
            "unit","unit_en","unit_meta","status","evidence","datum","quality",
            "observed_at","source","source_en","detail","detail_en"],
        "evidence_kinds": evidence_kinds(),
        "quality_status": ["ok","degraded","cannot_judge"],
        "rules_zh": "值缺失時 evidence.kind 一律 cannot_judge（原證據種類保留在 underlying_kind）；單位未標示或無觀測時間時 quality=degraded；datum_mixed/unit_varies_by_station 表示各站基準或單位不一、不可直接比較；衛星目前無來源，目錄明示 cannot_judge，不假造；cannot_judge 絕不代表安全/正常/合格。",
        "rules_en": "Missing values always report evidence.kind=cannot_judge (would-be kind kept in underlying_kind); unstated unit or missing observed_at makes quality=degraded; datum_mixed/unit_varies_by_station means station datums/units differ and values are not directly comparable; satellite has no integrated source yet and is declared cannot_judge, never fabricated; cannot_judge never means safe/normal/compliant.",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_value_is_cannot_judge_with_underlying() {
        let mut p = json!({"category":"river","unit":"m","value":null,"observed_at":""});
        annotate_point(&mut p);
        assert_eq!(p["schema"], SCHEMA);
        assert_eq!(p["evidence"]["kind"], "cannot_judge");
        assert_eq!(p["evidence"]["underlying_kind"], "observed");
        assert_eq!(p["quality"]["status"], "cannot_judge");
        assert_eq!(p["datum"]["vertical_or_reference"], "station_datum_mixed_relative_absolute");
        assert_eq!(p["quality"]["comparable_across_stations"], false);
    }

    #[test]
    fn unstated_unit_is_degraded_not_ok() {
        let mut p = json!({"category":"desalination","unit":"","value":1000.0,"observed_at":"2025"});
        annotate_point(&mut p);
        assert_eq!(p["evidence"]["kind"], "registry");
        assert_eq!(p["quality"]["status"], "degraded");
        assert_eq!(p["unit_meta"]["stated"], false);
    }

    #[test]
    fn catalog_declares_satellite_and_model_honestly() {
        let c = catalog();
        let sat = c.iter().find(|x| x["category"] == "satellite").unwrap();
        assert_eq!(sat["declared_status"], "cannot_judge");
        assert_eq!(sat["evidence"]["kind"], "cannot_judge");
        assert_eq!(sat["evidence"]["underlying_kind"], "satellite");
        let spi = c.iter().find(|x| x["category"] == "spi").unwrap();
        assert_eq!(spi["evidence"]["kind"], "model");
        // Sixteen point categories + wra extras + spi + satellite gap.
        assert_eq!(c.len(), 22);
    }
}
