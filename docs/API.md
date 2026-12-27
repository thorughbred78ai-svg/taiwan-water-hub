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
Categories: `reservoir, water_rights, river, groundwater, subsurface,
effluent, reclaimed, desalination` (last four have no points; see sources).
