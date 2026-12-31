# API — taiwan-water-hub

Base: `http://127.0.0.1:8936` (no login, localhost only)

| Method | Path | Description |
|---|---|---|
| GET | `/` | Bilingual MapLibre UI / 雙語圖台 |
| GET | `/api/health` | Health + version |
| GET | `/api/sources` | Sixteen categories: live/snapshot/cannot_judge + official URL + bilingual notes; each source carries tw-collector/1 evidence/datum/unit_meta/quality |
| GET | `/api/collector` | Unified collector contract (tw-collector/1): schema doc + declared source catalog (16 categories + WRA extras + SPI model + satellite gap cannot_judge) + runtime sources; see COLLECTOR.md |
| GET | `/api/points?category=&county=&district=&q=&limit=` | Unified points; `category=all` or empty = every category, interleaved so a truncated response still contains every category |
| GET | `/api/stats` | Counts by category (all sixteen, incl. zero) and county |
| GET | `/api/sewer` | NLMA sewer national statistics + county coverage cannot-judge |
| GET | `/api/export.csv` | CSV (same filters, bilingual columns) |
| GET | `/api/timeseries` | Time-series catalogue |
| GET | `/api/timeseries?category=reservoir&id=res-{id}\|all&metric=storage_pct` | Reservoir hourly series (~24 timestamps); also effluent STA history, sewer monthly/GHG, annual industrial/domestic/tap/desalination series. River/groundwater history = cannot_judge (latest only) |
| GET | `/api/timeseries.csv?category=&id=&metric=` | Time series CSV |
| GET | `/api/wra-water?reservoir=shihmen&metric=level\|storage&county=68` | WRA official pages: major-reservoir daily hydrograph (this/last year + five-year average, 365 points), drought early-warning date/map, river warning stations by county/basin, latest-water links |
| GET | `/api/live-cameras` | Live-camera official entry links only (tw.live/wra + tw.live); status cannot_judge, count 0 (not a camera count), points empty |
| GET | `/api/indicators` | Drought/flood dashboard: storage reference bands (unofficial), lowest reservoirs, 24h mean change, completeness, effluent staleness, `drought.spi` SPI-1/3/6 (ERA5), `flood` warning-level judgement (WRA thresholds × IoW), `measurement_distribution` |
| GET | `/ogc` | OGC API - Features landing page (links) |
| GET | `/ogc/conformance` | OGC conformance classes |
| GET | `/ogc/collections` | Sixteen collections (one per category) |
| GET | `/ogc/collections/{id}` | Collection metadata + extent |
| GET | `/ogc/collections/{id}/items?limit=&offset=&bbox=minLon,minLat,maxLon,maxLat&q=&county=&district=` | GeoJSON FeatureCollection, numberMatched/Returned, next/prev links |
| GET | `/ogc/collections/{id}/items/{featureId}` | Single GeoJSON Feature |
| GET | `/wfs?service=WFS&version=2.0.0&request=GetCapabilities\|DescribeFeatureType\|GetFeature&typeNames=waterhub:reservoir&count=&startIndex=&bbox=&outputFormat=application/geo+json` | WFS 2.0; GetFeature GeoJSON or GML (default) |
| GET | `/wms?service=WMS&version=1.3.0&request=GetCapabilities\|GetMap\|GetFeatureInfo&layers=reservoir,river&bbox=&crs=CRS:84&width=&height=&format=image/svg+xml` | WMS 1.3 point layers; GetMap SVG/BMP, GetFeatureInfo JSON nearest feature. EPSG:4326 bbox is lat,lon per WMS 1.3; CRS:84 is lon,lat |

OGC/WFS/WMS layers are the sixteen categories. Cannot-judge
categories (subsurface, reclaimed, live_camera) publish empty collections/layers;
absence never means safe/normal/compliant. Features without
coordinates have `geometry: null` and are excluded by `bbox`.

Point: `id, category, name, name_en, county, county_en, district,
district_en, lat, lon, value, unit, unit_en, status(ok|cannot_judge),
detail, detail_en, observed_at, source, source_en` plus unified
collector fields (tw-collector/1): `schema, source_id,
evidence{kind: observed|satellite|model|registry|statistics|mixed|cannot_judge,
label_zh, label_en, underlying_kind?}, datum{horizontal,
vertical_or_reference}, unit_meta{symbol,name_zh,name_en,si_equivalent,stated},
quality{status: ok|degraded|cannot_judge, flags,
comparable_across_stations, freshness}`. Missing value is always
evidence/quality cannot_judge; satellite has no integrated source
yet (declared cannot_judge in /api/collector, never fabricated);
river/groundwater datums and units vary by station and are not
directly comparable. See [COLLECTOR.md](COLLECTOR.md).
`name_en` is empty for proper nouns (plant/station names).
`/api/points` also returns `total, matched, returned, by_category`
(matched counts per category), `returned_by_category`, `sources`,
`counties`, `counties_en`. Keyword `q` matches zh and English fields;
`county`/`district` accept zh or English names.

Categories: `reservoir, water_rights, river, groundwater, subsurface,
effluent, reclaimed, desalination, sewer, industrial_water,
domestic_water, tap_water, desalination_plant, river_flow, tap_plant, live_camera`.
Subsurface/reclaimed/live_camera have no points (cannot judge, see sources; live_camera official links via `/api/live-cameras`);
river_flow points have `value: null` (flow cannot be judged);
desalination/desalination_plant have no coordinates (list/search).

`/api/indicators.drought.spi`: `status ok|cannot_judge`, primary SPI-3
plus `scales.spi_1/spi_3/spi_6` per point (Taipei/Taichung/Tainan/
Kaohsiung/Hualien): `spi, class_zh/en, rain_mm, period, baseline`
(1991-2020 same window), `baseline_mean_mm, baseline_n, gamma_alpha/
beta, zero_probability`; top-level `method/method_zh, source,
note_zh/en, cache_age_secs` (24h in-memory cache). ERA5 reanalysis via
Open-Meteo — not CWA official, not an official drought warning.
`/api/indicators.flood`: `status ok|cannot_judge, threshold_stations,
river_stations, matched, unmatched, ambiguous,
matched_no_plausible_value, stale_over_24h_cannot_judge, judged,
stale_over_3h, variant_station_judged, cannot_judge, levels{none,level3,level2,level1},
alerts[]` (station, river_station, basin, river, county(_en),
value_m, threshold_m, level, level1/2/3_m, observed_at, age_secs, match_type),
`unmatched_stations[]` with reasons, bilingual notes. Matching:
normalised name (parentheses/-NB/variant characters) + basin/river
disambiguation; latest plausible non-forecast measurement;
unmatched/ambiguous/implausible/>24h-stale = cannot judge, never safe.

`/api/wra-water`: `reservoir_hydrograph{status,reservoir,name_zh/en,metric,unit,year,points[{mmdd,this_year,last_year,five_year_avg,is_fake}],latest,latest_non_fake,reservoirs[],official_url,data_urls[],note_zh/en}` (level m; storage million m3 converted from upstream 10k m3; combined Baoshan is storage only), `early_warning{status,published_roc_date,published_date,map_image_url,download_url,regional_status=cannot_judge,definitions[]}` (regional lights only in official image), `river_warning{status,county_code,county(_en),counties[],basins[{basin,stations[{river,station,current_level_m,level1_m,level2_m,level3_m,status,observed_at=null}]}],station_count,alert_count,cannot_judge_count}`, `latest_water{status,links[5]}`. County accepts WRA code, zh or English name; default Taoyuan (68).
指標：SPI 為 ERA5 再分析（非氣象署官方/官方乾旱警戒），1991-2020
基準 gamma 擬合；洪水為警戒水位比對判定，未比對/歧義/舊值無法
判讀。類別共十六類（見上，含即時影像官方入口）；`category=all` 為全部類別交錯回傳；
無法判讀 ≠ 安全/正常/合格，限制詳見 README 與 `/api/sources` 雙語說明。

## PMTiles + six-language UI (batch1, 2026-12-31)

- `GET /pmtiles/{collection}.pmtiles?max_zoom=10` — single-file PMTiles v3
  archive (MVT, uncompressed, generated on demand, deduplicated contents).
  Example: `curl -o out.pmtiles http://127.0.0.1:8936/pmtiles/reservoir.pmtiles`
- `GET /api/pmtiles` — endpoint documentation and collection list (JSON).
- Single-range requests are supported (206), so pmtiles.js / MapLibre GL
  protocol handlers can stream the archive.
- Limitations (cannot_judge): features without geometry are excluded and
  never guessed; a collection with no geometry, `max_zoom` outside 0–14, or
  a tile count over the 8192 cap returns `cannot_judge` JSON — never an
  empty archive, and never "safe". Geometry is not clipped/simplified
  beyond the existing MVT encoder. Self-tested locally only, not certified.
- Homepage language switcher: 繁體中文 / English / 日本語 / 한국어 /
  Français / Deutsch (`?lang=ja|ko|fr|de`, persisted in localStorage).
  Partial translation: homepage main copy only; untranslated content stays
  in Traditional Chinese / English and is labelled as such in the UI.

## Local AI features / 本機 AI 功能（批次 2）

- `GET /api/ai/status` · `POST /api/ai/start|stop|task` — summary/classify/qa/anomaly/report_draft, local Ollama qwen first (confidence ≥0.80), cloud escalation only on low confidence/complex and never for confidential/personal data; no cloud key = `cannot_judge`; high risk requires human confirmation; load-adaptive model/concurrency/timeout; start/stop toggles this service's gate only. See `docs/AI.md`.
- MCP: tools `ai_status`/`ai_task`/`ai_start`/`ai_stop`（gov-data-mcp）。
