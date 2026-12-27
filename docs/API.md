# API — taiwan-water-hub

Base: `http://127.0.0.1:8936` (no login, localhost only)

| Method | Path | Description |
|---|---|---|
| GET | `/` | Bilingual MapLibre UI / 雙語圖台 |
| GET | `/api/health` | Health |
| GET | `/api/sources` | Eight categories: live/snapshot/cannot_judge + official URL |
| GET | `/api/points?category=&county=&district=&q=&limit=` | Unified points |
| GET | `/api/stats` | Counts by category/county |
| GET | `/api/export.csv` | CSV (same filters) |

Point: `id, category, name, county, district, lat, lon, value, unit,
status(ok|cannot_judge), detail, observed_at, source`.
Categories: `reservoir, water_rights, river, groundwater, effluent,
desalination, subsurface, reclaimed`. Effluent = STA wastewater-discharge
sensors (GIS points, county/district empty). Desalination = annual
snapshot (lat/lon null, unit empty — not in dataset; list/search only).
Subsurface/reclaimed have no points; see sources (cannot_judge).
