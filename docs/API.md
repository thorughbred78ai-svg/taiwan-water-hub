# API — taiwan-water-hub

Base: `http://127.0.0.1:8936` (no login, localhost only)

| Method | Path | Description |
|---|---|---|
| GET | `/` | Bilingual MapLibre UI / 雙語圖台 |
| GET | `/api/health` | Health |
| GET | `/api/sources` | Nine categories: live/snapshot/cannot_judge + official URL |
| GET | `/api/points?category=&county=&district=&q=&limit=` | Unified points |
| GET | `/api/stats` | Counts by category/county |
| GET | `/api/sewer` | NLMA sewer-cloud national statistics, monthly series, GHG inventory, county-coverage cannot-judge |
| GET | `/api/export.csv` | CSV (same filters) |

Point: `id, category, name, county, district, lat, lon, value, unit,
status(ok|cannot_judge), detail, observed_at, source`.
Categories: `reservoir, water_rights, river, groundwater, effluent,
desalination, sewer, subsurface, reclaimed`. Effluent = STA wastewater-discharge
sensors (GIS points, county/district empty). Desalination = annual
snapshot (lat/lon null, unit empty — not in dataset; list/search only).
Sewer = 85 NLMA public wastewater plants (live roster from
scloud.nlma.gov.tw SewageInfoWeb/list; coordinates/design CMD
snapshot 2026-12-27; value = design average CMD, not actual flow).
`/api/sewer` returns StatisticsWeb national latest month, list_nos
monthly series, list_ghgi GHG inventory, and county coverage rate
as cannot_judge (not in public API). Subsurface/reclaimed have no
points; see sources (cannot_judge).
