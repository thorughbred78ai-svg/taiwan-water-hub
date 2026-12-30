# Unified collector / 統一收集器 — `tw-collector/1`

AquaScope-style unified collector contract shared by
taiwan-water-hub and taiwan-gov-data-mcp: every record/source
carries the same evidence / datum / unit / quality fields, so a
consumer never has to guess what a value is, what datum it uses,
or whether values may be compared.

統一收集器契約（與 taiwan-gov-data-mcp 共用）：每筆資料/每個
來源都帶相同的證據/基準/單位/品質欄位，消費者不需猜測數值
意義、基準或可否比較。

## Endpoints / 端點

- `GET /api/collector` — schema doc + declared source catalog
  (22 entries: 16 categories + 4 WRA extras + SPI model +
  satellite gap) + runtime source status.
- `GET /api/sources` — runtime sources, each annotated.
- `GET /api/points` — unified points, each annotated.
- `GET /api/export.csv` — collector columns appended
  (`schema, source_id, evidence_kind, evidence_label_zh,
  datum_horizontal, datum_vertical_or_reference, quality_status,
  quality_flags, comparable_across_stations`).
- OGC/STAC/WFS GeoJSON feature properties carry the same fields.
- `/api/timeseries`, `/api/indicators` (`drought.spi`),
  `/api/live-cameras` carry the same fields at top level.

## Record fields / 記錄欄位

Legacy fields are unchanged. Added per point/source:

```json
{
  "schema": "tw-collector/1",
  "source_id": "wra_iow_river",
  "evidence": {"kind": "observed", "label_zh": "實測", "label_en": "Observed"},
  "datum": {"horizontal": "EPSG:4326_as_published_crs_not_stated",
            "vertical_or_reference": "station_datum_mixed_relative_absolute"},
  "unit_meta": {"symbol": "m", "name_zh": "公尺（水位，基準依站）",
                "name_en": "metre (level, station datum)",
                "si_equivalent": "m", "stated": true},
  "quality": {"status": "ok", "flags": ["datum_mixed", "unit_varies_by_station"],
              "comparable_across_stations": false, "freshness": "as_observed_at"}
}
```

## Evidence kinds / 證據種類

| kind | 標示 | meaning |
|---|---|---|
| `observed` | 實測 | sensor/gauge/realtime feed measurement |
| `satellite` | 衛星 | satellite remote-sensing derived — **no satellite source is integrated yet**; catalog entry is `cannot_judge`, never fabricated |
| `model` | 模型 | model/reanalysis/computed index (ERA5 SPI); not official observation/warning |
| `registry` | 登錄/設計 | official registry, design capacity, notices |
| `statistics` | 統計申報 | annual/periodic reported aggregates |
| `mixed` | 混合證據 | aggregate; read each record's own evidence |
| `cannot_judge` | 無法判讀 | no keyless data or missing value; **never safe/normal/compliant** |

## Rules / 規則

- Missing value ⇒ `evidence.kind = "cannot_judge"` and
  `quality.status = "cannot_judge"`; the would-be kind is kept in
  `evidence.underlying_kind`. A missing measurement is never
  dressed up as an observation.
  值缺失 ⇒ 證據與品質一律 `cannot_judge`，原種類保留在
  `underlying_kind`，不把缺值包裝成實測。
- Unstated unit or missing `observed_at` ⇒ `quality.status =
  "degraded"` (e.g. desalination designed capacity has no unit
  upstream; tap-plant realtime quality has no feed timestamp).
  單位未標示或無觀測時間 ⇒ `degraded`。
- `datum_mixed` / `unit_varies_by_station` /
  `comparable_across_stations: false`: river and groundwater
  stations mix relative/absolute datums (and m/cm units) — values
  are **not directly comparable** across stations.
  河川/地下水各站基準（相對/絕對）與單位不一，不可直接比較。
- Horizontal datum is stated honestly: `EPSG:4326`,
  `TWD97_converted_to_EPSG:4326`,
  `EPSG:4326_as_published_crs_not_stated`,
  `approximate_county_centre_not_withdrawal_location`,
  `no_coordinates_in_dataset`, or `cannot_judge` — never upgraded
  beyond what upstream states.
  水平基準如實標示，不超出來源所述。
- Satellite is a declared gap, not a feature: integrating a real
  satellite source later only changes that catalog entry's
  status/evidence; the schema already carries it.
  衛星為明示缺口而非功能；日後串接真實來源僅需更新目錄狀態。

Creator: HHHuang · License: MIT
