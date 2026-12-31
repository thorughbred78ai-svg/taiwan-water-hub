//! Source catalog + Taiwan-wide coverage (hh-spec-v4,
//! tw-source-catalog/1). Coverage counts real runtime points per
//! county/category; zero points = cannot_judge (never safe/normal,
//! never "no water/no risk"). Creator: HHHuang. License: MIT.
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub fn catalog_doc() -> Value {
    json!({"schema":"tw-source-catalog/1","spec":"hh-spec-v4",
      "required_fields":["id","publisher","licence","coverage","evidence",
                         "freshness","key_required","cannot_judge_when"],
      "evidence_kinds":["observed","satellite","model","registry",
                        "statistics","mixed","cannot_judge"],
      "collector_catalog":"/api/collector",
      "coverage":"/api/coverage/taiwan",
      "reference_patterns":[
        "hk-open-data-skills: no-key official-source skills",
        "dutch-data: MCP/CLI/skills source directory",
        "living-montreal: publisher/licence/coverage per dataset",
        "AquaScope: unified collector/schema (tw-collector/1 here)"],
      "note_zh":"來源目錄欄位規格見 taiwan-shared-crates/docs/SOURCE-CATALOG.md；無免金鑰來源標 cannot_judge，不假造、不代表安全",
      "note_en":"Catalog field spec: taiwan-shared-crates/docs/SOURCE-CATALOG.md; no keyless source = cannot_judge, never fabricated, never safe",
      "creator":"HHHuang","license":"MIT"})
}

/// counties: (zh, en) for all 22; points: runtime point objects with
/// county/category fields. Returns per-county counts + status.
pub fn coverage(counties: &[(&str, &str)], points: &[Value]) -> Value {
    let mut by_county: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    let mut unknown = 0usize;
    for p in points {
        let county = p.get("county").and_then(|v| v.as_str()).unwrap_or("");
        let cat = p.get("category").and_then(|v| v.as_str()).unwrap_or("unknown");
        if counties.iter().any(|c| c.0 == county) {
            *by_county.entry(county.into()).or_default().entry(cat.into()).or_default() += 1;
        } else { unknown += 1; }
    }
    let rows: Vec<Value> = counties.iter().map(|(zh, en)| {
        let cats = by_county.get(*zh);
        let total: usize = cats.map(|m| m.values().sum()).unwrap_or(0);
        json!({"county":zh,"county_en":en,"points":total,
               "by_category":cats.cloned().unwrap_or_default(),
               "status": if total > 0 { "covered" } else { "cannot_judge" },
               "note": if total > 0 { "" } else {
                   "no runtime points: cannot_judge, not safe/normal/no-risk" }})
    }).collect();
    let covered = rows.iter().filter(|r| r["status"] == "covered").count();
    json!({"schema":"tw-coverage/1","spec":"hh-spec-v4","scope":"taiwan_22_counties",
        "counties_total":counties.len(),"counties_covered":covered,
        "counties_cannot_judge":counties.len()-covered,
        "points_total":points.len(),"points_unknown_county":unknown,
        "counties":rows,
        "note_zh":"以即時點位實數盤點全台22縣市；0點=cannot_judge（無免金鑰來源或未串接），絕不代表安全/正常/無風險；縣市名為資料內容",
        "note_en":"Real runtime point counts for all 22 counties; zero = cannot_judge (no keyless source or not integrated), never safe/normal/no-risk",
        "creator":"HHHuang","license":"MIT"})
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn zero_county_is_cannot_judge() {
        let counties = [("甲市","A"),("乙縣","B")];
        let pts = vec![json!({"county":"甲市","category":"river"})];
        let v = coverage(&counties, &pts);
        assert_eq!(v["counties_covered"], 1);
        assert_eq!(v["counties"][1]["status"], "cannot_judge");
    }
}
