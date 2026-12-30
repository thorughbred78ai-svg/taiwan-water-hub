---
name: taiwan-water-hub
description: Query Taiwan water resources in sixteen categories — reservoir storage, water rights, river/groundwater stations, effluent sensors, desalination, sewer plants, and the water-use group (industrial water, domestic water, tap water, desalination plant operation, river-flow stations, tap-water plants, live cameras) — plus cannot-judge status for subsurface flow, reclaimed water and live cameras (official links only). Use when asked about Taiwan water GIS, water use statistics, tap-water plants, river flow stations or desalination plants.
---

# Taiwan Water Hub / 台灣統一水資源 GIS 圖台

Creator: HHHuang. License: MIT. Unofficial tool.

## Start
```bash
cargo run --release        # http://127.0.0.1:8936
```

## API (see docs/API.md)
- `GET /api/health`
- `GET /api/collector` unified collector contract (tw-collector/1): schema + declared source catalog (incl. satellite gap cannot_judge, SPI model) + runtime sources; every point/source carries evidence （實測/衛星/模型/登錄/統計/cannot_judge)/datum/unit_meta/quality — see docs/COLLECTOR.md
- `GET /api/sources` sixteen categories with live/snapshot/cannot_judge status
- `GET /api/points?category=all|reservoir|water_rights|river|groundwater|subsurface|effluent|reclaimed|desalination|sewer|industrial_water|domestic_water|tap_water|desalination_plant|river_flow|tap_plant|live_camera&county=&district=&q=&limit=`
  (`all`/empty interleaves every category; response includes
  `by_category` matched statistics and bilingual `*_en` fields)
- `GET /api/stats`, `GET /api/sewer`, `GET /api/export.csv`
- `GET /api/wra-water?reservoir=xinshan|feitsui|shihmen|baoshan|baoshan2|baoshan_combined&metric=level|storage&county={code|zh|en}` WRA official pages: reservoir daily hydrograph (this/last year, five-year average; combined is storage only), drought early-warning date + official map (structured regional lights cannot_judge), river warning stations by county/basin (current + level1/2/3 thresholds, no timestamp), latest-water official links
- `GET /api/live-cameras` official entry links only: tw.live/wra (WRA disaster-prevention live imagery: rivers, sluice gates, detention ponds) + tw.live portal; status cannot_judge, count 0 (not a camera count), points empty — no structured points/coordinates/streams ingested
- `GET /api/timeseries` catalogue; `?category=reservoir&id=all|res-{id}&metric=storage_pct|water_level|effective_storage|inflow|outflow`, effluent/sewer/annual series; river/groundwater history cannot_judge
- `GET /api/indicators` drought/flood dashboard: storage reference bands
  (unofficial), `drought.spi` SPI-1/3/6 (ERA5 reanalysis via Open-Meteo,
  1991-2020 baseline, gamma fit; status ok with per-point spi/period/
  baseline/rain_mm/method; not CWA official, not an official drought
  warning; cannot_judge when data missing), `flood` warning-level
  judgement (WRA 200 threshold stations × IoW river levels, name+basin
  matching; matched/unmatched/ambiguous/judged counts, levels
  none/level3/level2/level1, alerts list; unmatched/stale = cannot
  judge, never safe)
- OGC API - Features: `GET /ogc`, `/ogc/conformance`, `/ogc/collections`,
  `/ogc/collections/{category}/items?limit=&offset=&bbox=&q=` (GeoJSON),
  `/ogc/collections/{category}/items/{id}`
- WFS 2.0: `GET /wfs?service=WFS&version=2.0.0&request=GetCapabilities|DescribeFeatureType|GetFeature&typeNames=waterhub:{category}&outputFormat=application/geo+json`
- WMS 1.3: `GET /wms?service=WMS&version=1.3.0&request=GetCapabilities|GetMap|GetFeatureInfo&layers={category}&bbox=&crs=CRS:84&format=image/svg+xml`

## Limits / 限制
Cannot judge never means safe/normal/compliant. Live cameras are official entry links only (tw.live/wra + tw.live) with no ingested points/coordinates/streams. Subsurface flow and
reclaimed water have no keyless feed; river-flow stations show
locations only (realtime flow cannot be judged); industrial water is
2020 regional aggregates (county breakdown cannot be judged);
domestic water is 2020 county aggregates (two duplicated upstream
county codes cannot be judged); tap-water supply coverage cannot be
judged; desalination designed capacity and desalination-plant actual
production are different datasets — do not sum them; tap-plant
realtime quality has no feed timestamp. SPI is ERA5 reanalysis, not
CWA official observation or an official drought warning; flood
"none" only means below the lowest threshold set for that station,
and unmatched/ambiguous/stale stations cannot be judged. WRA hydrographs cover six major/combined series only; early-warning
regional lights exist only in the official map image; river-warning
fragments have no timestamp and below_warning is never safe. Aggregate markers are
approximate centres, not withdrawal/factory locations.

無法判讀絕不代表安全/正常/合格。即時影像僅官方入口連結（tw.live/wra＋tw.live），未串接點位/座標/串流，點位數 0 非影像支數。水利署歷線僅六座主要/合併水庫；水情燈號分區僅官方圖檔；河川水情片段無時間戳，未達警戒不代表安全。伏流/再生水無免金鑰資料；河川流量
僅測站位置、即時流量無法判讀；工業用水為 2020 區域彙總、縣市拆分
無法判讀；生活用水為 2020 縣市彙總、2 個重複縣市代碼無法判讀；
自來水供水普及率無法判讀；海淡設計量與海淡廠實際造水量為不同資料集
勿混加；自來水廠即時水質 feed 無時間戳。SPI 為 ERA5 再分析，非氣象署官方觀測/官方乾旱警戒；洪水未達警戒僅指低於該站最低門檻，未比對/歧義/舊值無法判讀。
