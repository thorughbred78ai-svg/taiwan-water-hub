---
name: taiwan-water-hub
description: Query Taiwan reservoir storage, water rights county aggregates, river and groundwater realtime stations, and the cannot-judge status of subsurface flow, effluent, reclaimed water and desalination. Use when asked about Taiwan water resources GIS, reservoir levels, river/groundwater stations or water rights.
---

# Taiwan Water Hub / 台灣統一水資源 GIS 圖台

Creator: HHHuang. License: MIT. Unofficial tool.

## Start
```bash
cargo run --release        # http://127.0.0.1:8936
```

## API (see docs/API.md)
- `GET /api/health`
- `GET /api/sources` eight categories with live/snapshot/cannot_judge status
- `GET /api/points?category=reservoir|water_rights|river|groundwater&county=&district=&q=&limit=`
- `GET /api/stats`, `GET /api/export.csv`

## Limits
Cannot judge never means safe/normal/compliant. Subsurface flow, effluent,
reclaimed water and desalination have no keyless realtime feed (probed
2026-12-27); only official links are given. Water rights are central-
authority monthly snapshots aggregated by county, no holder data.
