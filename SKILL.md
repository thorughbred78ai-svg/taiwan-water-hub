---
name: taiwan-water-hub
description: Query Taiwan reservoir storage, water rights county aggregates, river/groundwater stations, wastewater-discharge (effluent) sensors, desalination plant annual snapshot, NLMA sewer-cloud public wastewater plants and national sewer statistics, and cannot-judge subsurface flow/reclaimed water. Use when asked about Taiwan water resources GIS, reservoir levels, stations, effluent, desalination or sewer/wastewater plants and receiver households.
---

# Taiwan Water Hub / 台灣統一水資源 GIS 圖台

Creator: HHHuang. License: MIT. Unofficial tool.

## Start
```bash
cargo run --release        # http://127.0.0.1:8936
```

## API (see docs/API.md)
- `GET /api/health`
- `GET /api/sources` nine categories with live/snapshot/cannot_judge status
- `GET /api/points?category=reservoir|water_rights|river|groundwater|effluent|desalination|sewer&county=&district=&q=&limit=`
- `GET /api/stats`, `GET /api/export.csv`
- `GET /api/sewer` national sewer statistics + monthly series + GHG inventory + county-coverage cannot-judge

## Limits
Cannot judge never means safe/normal/compliant. Effluent = STA
wastewater-discharge sensors (17 keyless GIS points, freshness varies,
volume is not quality compliance). Desalination = WRA annual snapshot
(2025, 25 plants, no coordinates/unit, list/search only). Subsurface
Sewer = NLMA sewer cloud scloud.nlma.gov.tw keyless public API
(probed 2026-12-27): 85 public wastewater plants (live roster,
coordinates/design CMD snapshot 2026-12-27) and national monthly
statistics (ROC 115/11: 368 x10k t/day, 429 x10k receiver
households); design CMD is not actual flow or effluent quality;
county coverage rate is not in the public API (cannot judge, do not
derive from national households); login/captcha member functions
unused. Subsurface flow and reclaimed water have no keyless feed (probed 2026-12-27 via
WRA open-data landing cl.aspx?n=4027); only official links. Water rights are central-
authority monthly snapshots aggregated by county, no holder data.
