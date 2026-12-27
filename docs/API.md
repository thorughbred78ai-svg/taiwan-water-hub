# API — taiwan-water-hub

Base: `http://127.0.0.1:8936` (no login, localhost only)

| Method | Path | Description |
|---|---|---|
| GET | `/` | Bilingual MapLibre UI / 雙語圖台 |
| GET | `/api/health` | Health + version |
| GET | `/api/sources` | Fifteen categories: live/snapshot/cannot_judge + official URL + bilingual notes |
| GET | `/api/points?category=&county=&district=&q=&limit=` | Unified points; `category=all` or empty = every category, interleaved so a truncated response still contains every category |
| GET | `/api/stats` | Counts by category (all fifteen, incl. zero) and county |
| GET | `/api/sewer` | NLMA sewer national statistics + county coverage cannot-judge |
| GET | `/api/export.csv` | CSV (same filters, bilingual columns) |
| GET | `/api/timeseries` | Time-series catalogue |
| GET | `/api/timeseries?category=reservoir&id=res-{id}\|all&metric=storage_pct` | Reservoir hourly series (~24 timestamps); also effluent STA history, sewer monthly/GHG, annual industrial/domestic/tap/desalination series. River/groundwater history = cannot_judge (latest only) |
| GET | `/api/timeseries.csv?category=&id=&metric=` | Time series CSV |
| GET | `/api/indicators` | Drought/flood indicator dashboard: reservoir storage reference bands (unofficial), lowest reservoirs, 24h mean change, completeness, effluent staleness. SPI and flood risk = cannot_judge (no keyless rainfall baseline / warning thresholds), never safe |
| GET | `/ogc` | OGC API - Features landing page (links) |
| GET | `/ogc/conformance` | OGC conformance classes |
| GET | `/ogc/collections` | Fifteen collections (one per category) |
| GET | `/ogc/collections/{id}` | Collection metadata + extent |
| GET | `/ogc/collections/{id}/items?limit=&offset=&bbox=minLon,minLat,maxLon,maxLat&q=&county=&district=` | GeoJSON FeatureCollection, numberMatched/Returned, next/prev links |
| GET | `/ogc/collections/{id}/items/{featureId}` | Single GeoJSON Feature |
| GET | `/wfs?service=WFS&version=2.0.0&request=GetCapabilities\|DescribeFeatureType\|GetFeature&typeNames=waterhub:reservoir&count=&startIndex=&bbox=&outputFormat=application/geo+json` | WFS 2.0; GetFeature GeoJSON or GML (default) |
| GET | `/wms?service=WMS&version=1.3.0&request=GetCapabilities\|GetMap\|GetFeatureInfo&layers=reservoir,river&bbox=&crs=CRS:84&width=&height=&format=image/svg+xml` | WMS 1.3 point layers; GetMap SVG/BMP, GetFeatureInfo JSON nearest feature. EPSG:4326 bbox is lat,lon per WMS 1.3; CRS:84 is lon,lat |

OGC/WFS/WMS layers are the fifteen categories. Cannot-judge
categories (subsurface, reclaimed) publish empty collections/layers;
absence never means safe/normal/compliant. Features without
coordinates have `geometry: null` and are excluded by `bbox`.

Point: `id, category, name, name_en, county, county_en, district,
district_en, lat, lon, value, unit, unit_en, status(ok|cannot_judge),
detail, detail_en, observed_at, source, source_en`.
`name_en` is empty for proper nouns (plant/station names).
`/api/points` also returns `total, matched, returned, by_category`
(matched counts per category), `returned_by_category`, `sources`,
`counties`, `counties_en`. Keyword `q` matches zh and English fields;
`county`/`district` accept zh or English names.

Categories: `reservoir, water_rights, river, groundwater, subsurface,
effluent, reclaimed, desalination, sewer, industrial_water,
domestic_water, tap_water, desalination_plant, river_flow, tap_plant`.
Subsurface/reclaimed have no points (cannot judge, see sources);
river_flow points have `value: null` (flow cannot be judged);
desalination/desalination_plant have no coordinates (list/search).

類別共十五類（見上）；`category=all` 為全部類別交錯回傳；
無法判讀 ≠ 安全/正常/合格，限制詳見 README 與 `/api/sources` 雙語說明。
