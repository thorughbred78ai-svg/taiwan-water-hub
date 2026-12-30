// Scenario simulation (what-if) for reservoir storage percentage.
//
// This is a hypothetical, user-parameterised arithmetic model ONLY:
//   storage(t+1) = clamp(storage(t) + inflow - outflow
//                        + rainfall_mm * rainfall_coefficient, 0, 100)
// Every parameter is supplied by the caller. No live reservoir data,
// capacity, catchment or official inflow forecast is ingested, so the
// result is never a forecast and never an official drought/flood
// warning. Missing or invalid parameters return cannot_judge with the
// offending fields named -- defaults are not invented for the physical
// parameters, and cannot_judge never means safe.
use axum::{extract::Query, response::Json};
use serde_json::{json, Value};
use std::collections::HashMap;

fn parse(q: &HashMap<String, String>, key: &str) -> Option<f64> {
    q.get(key).and_then(|v| v.parse::<f64>().ok()).filter(|v| v.is_finite())
}

pub fn simulate(q: &HashMap<String, String>) -> Value {
    let required = ["initial_storage_pct", "daily_inflow_pct", "daily_outflow_pct"];
    let missing: Vec<&str> = required.iter().cloned().filter(|k| parse(q, k).is_none()).collect();
    if !missing.is_empty() {
        return json!({"status": "cannot_judge", "missing_or_invalid": missing,
            "required": required,
            "optional": ["days (1-365, default 30)", "rainfall_mm_per_day (default 0)",
                         "rainfall_to_storage_pct_per_mm (required if rainfall_mm_per_day > 0)"],
            "note_zh": "情境模擬需使用者提供全部物理參數；缺參數不假造預設值，無法判讀不代表安全",
            "note_en": "Scenario simulation needs all physical parameters from the caller; missing parameters are never defaulted, and cannot-judge never means safe"});
    }
    let initial = parse(q, "initial_storage_pct").unwrap();
    let inflow = parse(q, "daily_inflow_pct").unwrap();
    let outflow = parse(q, "daily_outflow_pct").unwrap();
    let days_f = parse(q, "days").unwrap_or(30.0);
    let rain = parse(q, "rainfall_mm_per_day").unwrap_or(0.0);
    let rain_coef = parse(q, "rainfall_to_storage_pct_per_mm");
    let mut invalid: Vec<&str> = Vec::new();
    if !(0.0..=100.0).contains(&initial) { invalid.push("initial_storage_pct"); }
    if inflow < 0.0 { invalid.push("daily_inflow_pct"); }
    if outflow < 0.0 { invalid.push("daily_outflow_pct"); }
    if !(1.0..=365.0).contains(&days_f) || days_f.fract() != 0.0 { invalid.push("days"); }
    if rain < 0.0 { invalid.push("rainfall_mm_per_day"); }
    if rain > 0.0 && rain_coef.map_or(true, |c| c < 0.0) {
        invalid.push("rainfall_to_storage_pct_per_mm");
    }
    if !invalid.is_empty() {
        return json!({"status": "cannot_judge", "missing_or_invalid": invalid,
            "note_zh": "參數超出合理範圍，不假造修正，無法判讀不代表安全",
            "note_en": "Parameters out of range; nothing silently corrected, and cannot-judge never means safe"});
    }
    let days = days_f as usize;
    let daily_delta = inflow - outflow + rain * rain_coef.unwrap_or(0.0);
    let mut storage = initial;
    let mut overflow_pct = 0.0;
    let mut deficit_pct = 0.0;
    let mut series = vec![json!({"day": 0, "storage_pct": round2(storage)})];
    let mut first_below_20: Option<usize> = None;
    let mut first_below_10: Option<usize> = None;
    for day in 1..=days {
        let raw = storage + daily_delta;
        if raw > 100.0 { overflow_pct += raw - 100.0; }
        if raw < 0.0 { deficit_pct += -raw; }
        storage = raw.clamp(0.0, 100.0);
        if first_below_20.is_none() && storage < 20.0 { first_below_20 = Some(day); }
        if first_below_10.is_none() && storage < 10.0 { first_below_10 = Some(day); }
        series.push(json!({"day": day, "storage_pct": round2(storage)}));
    }
    json!({
        "status": "ok", "hypothetical": true, "official": false,
        "model": "storage(t+1)=clamp(storage(t)+inflow-outflow+rainfall_mm*coefficient,0,100)",
        "parameters": {"initial_storage_pct": initial, "daily_inflow_pct": inflow,
            "daily_outflow_pct": outflow, "days": days, "rainfall_mm_per_day": rain,
            "rainfall_to_storage_pct_per_mm": rain_coef},
        "daily_delta_pct": round2(daily_delta),
        "final_storage_pct": round2(storage),
        "cumulative_overflow_pct": round2(overflow_pct),
        "cumulative_deficit_pct": round2(deficit_pct),
        "first_day_below_20_pct": first_below_20,
        "first_day_below_10_pct": first_below_10,
        "series": series,
        "note_zh": "假設性情境試算：參數全由使用者提供，未串接即時蓄水、庫容或官方入流預報，非預測、非官方乾旱/洪水警戒；正式資訊以水利署公告為準",
        "note_en": "Hypothetical what-if only: all parameters are caller-supplied, no live storage, capacity or official inflow forecast is ingested; not a forecast and not an official drought/flood warning — WRA notices prevail"
    })
}

fn round2(v: f64) -> f64 { (v * 100.0).round() / 100.0 }

pub async fn api_scenario(Query(q): Query<HashMap<String, String>>) -> Json<Value> {
    Json(simulate(&q))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn q(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }
    #[test]
    fn trajectory_and_thresholds() {
        let v = simulate(&q(&[("initial_storage_pct", "50"), ("daily_inflow_pct", "0.5"),
            ("daily_outflow_pct", "2"), ("days", "30")]));
        assert_eq!(v["status"], "ok");
        assert_eq!(v["hypothetical"], true);
        assert_eq!(v["official"], false);
        assert_eq!(v["final_storage_pct"], 5.0);
        assert_eq!(v["first_day_below_20_pct"], 21);
        assert_eq!(v["series"].as_array().unwrap().len(), 31);
    }
    #[test]
    fn clamp_overflow_and_rainfall() {
        let v = simulate(&q(&[("initial_storage_pct", "95"), ("daily_inflow_pct", "1"),
            ("daily_outflow_pct", "0"), ("days", "10"),
            ("rainfall_mm_per_day", "10"), ("rainfall_to_storage_pct_per_mm", "0.1")]));
        assert_eq!(v["final_storage_pct"], 100.0);
        assert_eq!(v["cumulative_overflow_pct"], 15.0);
    }
    #[test]
    fn missing_or_invalid_is_cannot_judge() {
        let v = simulate(&q(&[("initial_storage_pct", "50")]));
        assert_eq!(v["status"], "cannot_judge");
        assert_eq!(v["missing_or_invalid"].as_array().unwrap().len(), 2);
        let v = simulate(&q(&[("initial_storage_pct", "150"), ("daily_inflow_pct", "1"),
            ("daily_outflow_pct", "1")]));
        assert_eq!(v["status"], "cannot_judge");
        // Rainfall without a caller-supplied coefficient is cannot-judge.
        let v = simulate(&q(&[("initial_storage_pct", "50"), ("daily_inflow_pct", "1"),
            ("daily_outflow_pct", "1"), ("rainfall_mm_per_day", "20")]));
        assert_eq!(v["status"], "cannot_judge");
    }
}
