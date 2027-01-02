# Taiwan Water Hub

Part of the Taiwan disaster-resilience & civic-tech open-data suite (water and drought data). See [Taiwan Disaster Resilience & Civic Tech Open Data](https://thorughbred78ai-svg.github.io/resilience.html). `cannot_judge` never means safe.

## Docker (one command)

```bash
docker run --rm -p 127.0.0.1:8936:8936 ghcr.io/thorughbred78ai-svg/taiwan-water-hub:latest
# then open http://127.0.0.1:8936/
```

Or build locally: `docker compose up --build`. The container binds
`0.0.0.0:8936` internally; the example publishes on loopback only.
This service has no login by default — do not expose it to the public
internet without a reverse proxy / access control. Docker 一鍵啟動如上；
預設僅綁本機，對外暴露前請加存取控制。


[繁體中文](README.md) | [English](README.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Français](README.fr.md) | [Deutsch](README.de.md)

<!-- hh-flagship-demo-v1 -->
> **Static hosted demo:** [https://thorughbred78ai-svg.github.io/flagship-demo.html#taiwan-water-hub](https://thorughbred78ai-svg.github.io/flagship-demo.html#taiwan-water-hub) — screenshot + synthetic sample output, no backend/live data. **Local trial:** `cargo run --release` → http://127.0.0.1:8936

[![CI](https://github.com/thorughbred78ai-svg/taiwan-water-hub/actions/workflows/ci.yml/badge.svg)](https://github.com/thorughbred78ai-svg/taiwan-water-hub/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-axum-orange.svg)](https://www.rust-lang.org/)
[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.25892126.svg)](https://doi.org/10.5281/zenodo.25892126)

Unified water-resources GIS for Taiwan in one Rust service: sixteen
categories on a MapLibre GL map with keyword / county / district /
category search, a category-grouped list, per-category statistics and
CSV export, plus OGC API - Features, WFS 2.0 and WMS 1.3 standard
interfaces (v1.4.0), time-series charts (v1.5.0: reservoir hourly,
effluent history, sewer monthly, annual water-use/desalination series;
river/groundwater history cannot be judged from the latest-only IoW feed),
and a drought/flood indicator dashboard (v1.6.0 storage reference bands,
lowest reservoirs, completeness; v1.7.0 adds SPI-1/3/6 from Open-Meteo
ERA5 reanalysis — 1991-2020 baseline, gamma fit, five representative
points, not CWA official and not an official drought warning — and
flood warning-level judgement matching WRA warning levels (200
stations) to IoW realtime river levels by normalised name + basin
disambiguation; unmatched/ambiguous/stale stations are cannot-judge,
never safe), and WRA official water pages (v1.8.0: major-reservoir
daily level/storage hydrographs — this year / last year / five-year
average for Xinshan, Feitsui, Shihmen, Baoshan, Baoshan II and combined
Baoshan storage; drought early-warning publication date + official map
image, with structured regional lights cannot-judge because they exist
only in the image; river warning stations by county/basin with current
level and level 1/2/3 thresholds, no fragment timestamp; latest-water
official subpage links), and live cameras (v1.9.0: official entry links only — tw.live/wra WRA disaster-prevention live imagery for rivers, sluice gates and detention ponds, plus the tw.live portal; no structured points, coordinates or streams are ingested, the category is cannot-judge with count 0, which is not a camera count). English mode was full-page CJK-scanned in v1.7.0: only
proper nouns (plant/station names, basemap labels) and the language
toggle remain in Chinese. "All categories" interleaves every category so the map,
list and statistics all represent every category (fixed in v1.3.0).
Bilingual zh-TW / English UI; in English mode only proper nouns
(plant/station names) stay in Chinese. Creator: HHHuang. MIT.

![Screenshot](docs/screenshot.png)

## Use cases / When to use

- Check Taiwan reservoir storage, river and groundwater conditions in one map.
- Query water layers through OGC API Features, WFS, WMS or STAC-style endpoints.
- Review drought indices and source coverage, with gaps labelled cannot_judge.
- Find official live-camera and agency links for water events.

Not for: Not an official agency system and not a flood forecast; unavailable or stale data is cannot_judge, never zero or safe.

## Architecture

![Taiwan Water Hub architecture: official water data, ERA5 reanalysis and tw.live links feed one Rust service with a 16-category collector, MapLibre GIS, indicators and OGC/WFS/WMS interfaces, serving a bilingual browser map, GIS clients and API consumers; gaps are cannot_judge.](docs/architecture.png)

<details>
<summary>Architecture diagram source (Mermaid)</summary>

```mermaid
flowchart LR
  SRC[Official water data + ERA5 + tw.live links] --> HUB[Rust service: 16-category collector]
  HUB --> GIS[MapLibre GIS + indicators]
  HUB --> OGC[OGC Features / WFS / WMS]
  GIS --> WEB[Bilingual browser map]
  OGC --> CLIENT[GIS clients / API consumers]
```

</details>


## Quick start

```bash
cargo run --release        # http://127.0.0.1:8936
# PORT=9000 BIND_ADDR=127.0.0.1:9000 ./target/release/taiwan-water-hub
curl -s http://127.0.0.1:8936/api/health
curl -s "http://127.0.0.1:8936/api/points?category=all"
curl -s "http://127.0.0.1:8936/api/points?category=tap_plant&q=plant"
curl -s "http://127.0.0.1:8936/api/timeseries?category=reservoir&id=all&metric=storage_pct"
curl -s http://127.0.0.1:8936/api/indicators
curl -s "http://127.0.0.1:8936/api/wra-water?reservoir=shihmen&metric=level&county=68"
curl -s http://127.0.0.1:8936/api/live-cameras
curl -s http://127.0.0.1:8936/ogc/collections
curl -s "http://127.0.0.1:8936/ogc/collections/reservoir/items?limit=5"
curl -s "http://127.0.0.1:8936/wfs?service=WFS&version=2.0.0&request=GetCapabilities"
curl -s "http://127.0.0.1:8936/wms?service=WMS&version=1.3.0&request=GetCapabilities"
```

## Data sources (probed live 2026-12-27, keyless unless noted)

| Category | Source | Status |
|---|---|---|
| Reservoir storage | WRA open data status + daily operations, ArcGIS GIC_WMS layer 86 points | Live |
| Water rights | WRA open data, central-authority valid rights, monthly snapshot | Snapshot, county aggregate |
| River level | WRA IoW river stations (1,712) | Live |
| Groundwater | WRA IoW groundwater stations (782) | Live |
| Subsurface flow | No keyless dataset found | Cannot judge, official link |
| Effluent | NCHC CKAN wra04 → STA wastewater-discharge sensors (17) | Live, freshness varies |
| Reclaimed water | No keyless dataset found | Cannot judge, official link |
| Desalination | WRA annual designed capacity (data.gov.tw 139023, 25 plants) | Snapshot, no coordinates |
| Sewer plants | NLMA sewer cloud: live roster + national statistics, coordinates/design CMD snapshot (85) | Live + snapshot |
| Industrial water | WRA industrial use by source (58691, DD008), latest approved 2020, 5 regions | Snapshot; county breakdown cannot judge (58692 payload identical upstream) |
| Domestic water | WRA domestic use statistics (58694, DD010), latest approved 2020, by county | Snapshot; 2 duplicated county codes cannot judge |
| Tap water | Tap-water domestic consumption (8316, DD018), 2025, 22 counties | Snapshot; supply coverage (DD019) cannot judge |
| Desalination plants | Plant operation (62990, DD020), 2025 actual production, 26 plants | Snapshot, no coordinates |
| River flow | Flow-station registry (22223, DD026), 100 existing stations | Locations only; realtime flow cannot judge |
| Tap-water plants | Taiwan Water Corp plant list (36602, 487 plants, TWD97) + realtime quality (48 plants) | Live quality (turbidity), no feed timestamp |
| SPI-1/3/6 | Open-Meteo ERA5 archive daily precipitation, Taipei/Taichung/Tainan/Kaohsiung/Hualien grid points, 1991-2020 baseline | Reanalysis, not CWA official; not an official drought warning |
| Reservoir hydrographs | WRA major-reservoir daily level/storage JSON (6 series incl. combined) | Live; this/last year + five-year average |
| Drought early-warning lights | WRA EarlyWarning page + official map image | Live date/map; structured regional lights cannot judge |
| River warning information | WRA RiverWarning county/basin fragments | Live stations/thresholds; no timestamp |
| Latest water information | WRA latest-water index page | Live official subpage links |
| Live cameras | tw.live/wra (WRA disaster-prevention live imagery: rivers, sluice gates, detention ponds) + tw.live portal, official entry links only | Cannot judge, count 0 (not a camera count); no points/coordinates/streams ingested |
| Flood warning levels | WRA warning-level dataset (200 stations) × IoW realtime river levels | Matched by name+basin; unmatched/ambiguous/>24h-stale = cannot judge |

The water-use group follows the reference catalogue at
<https://maoredman.github.io/water_alliance_data_platform/pages/data_resource_use.html>;
its old `data.wra.gov.tw` JSON links probed HTTP 000 (dead host), so the
modern data.gov.tw-traced equivalents above are used instead.

"Cannot judge" never means safe, normal or compliant. Aggregate markers
are approximate county/region centres, not withdrawal or factory
locations, and no holder personal data is shown. Unofficial tool;
official notices from the Water Resources Agency, NLMA, Taiwan Water
Corp and other authorities prevail.

## API

`GET /api/health` · `GET /api/sources` ·
`GET /api/points?category=all|…&county=&district=&q=&limit=` ·
`GET /api/stats` · `GET /api/sewer` · `GET /api/wra-water` · `GET /api/live-cameras` · `GET /api/export.csv` ·
OGC API - Features (`/ogc`, `/ogc/collections/{id}/items` GeoJSON) ·
WFS 2.0 (`/wfs`, GeoJSON/GML) · WMS 1.3 (`/wms`, SVG/BMP GetMap +
JSON GetFeatureInfo) — see
[docs/API.md](docs/API.md), [docs/OGC-STAC.md](docs/OGC-STAC.md) (English OGC/STAC guide), [SKILL.md](SKILL.md),
[mcp/README.md](mcp/README.md), [telegram/README.md](telegram/README.md).

Runs on 127.0.0.1:8936 with systemd socket activation and 600s idle
exit, mimalloc, graceful bind-failure exit(1), `BIND_ADDR`/`PORT`
overrides. See docs/BUILD.md, SECURITY.md, docs/SIGNING.md.

---

## 台灣統一水資源 GIS 圖台

單一 Rust axum 服務彙整十六類水資源：水庫蓄水、水權、河川水位、地下水、
伏流、放流水、再生水、海淡水、下水道污水廠，以及水資源利用類別——
工業用水、生活用水、自來水、海水淡化廠、河川流量、自來水廠、即時影像。
MapLibre GL 地圖（縮放/拖曳/popup）、關鍵字＋縣市＋區＋類別搜尋、
依類別分組清單、每類統計、CSV 匯出，雙語介面（英文模式僅專有名詞
如廠名/站名保留中文）。「全部類別」以交錯排序確保地圖/清單/統計
每類均有代表（v1.3.0 修復）。

- 即時：水庫水情、IoW 河川/地下水、放流水感測、下水道清單與全國統計、
  自來水廠即時產水水質（48 廠，feed 無時間戳、新鮮度無法判讀）。
- 快照：水權縣市彙總、海淡設計出水量、下水道座標/設計 CMD、
  工業用水 2020 區域彙總（縣市拆分無法判讀）、生活用水 2020 縣市彙總
  （2 個縣市代碼上游重複者無法判讀）、自來水 2025 縣市每人每日用水量
  （供水普及率無法判讀）、海水淡化廠 2025 實際造水量（無座標）、
  河川流量現存測站位置（即時流量無法判讀）、台水淨水場清單。
- 水利署水情（v1.8.0）：主要水庫水位/蓄水量日歷線（新山/翡翠/石門/
  寶山/寶二及寶山+寶二合併蓄水量，今年/去年/五年平均）；水情燈號官方
  發布日期與枯旱預警圖（分區燈號僅圖檔，結構化狀態無法判讀）；河川水情
  依縣市流域站名/目前水位/一二三級警戒（官方片段無時間戳）；最新水情
  五個官方子頁入口。
- 指標儀表板（v1.7.0）：SPI-1/3/6 以 Open-Meteo ERA5 再分析日雨量計算
  （北中南東五代表點、1991-2020 同期基準、gamma 擬合；非氣象署官方
  觀測、非官方乾旱警戒）；洪水以水利署警戒水位值（200 站）比對 IoW
  河川即時水位判定一/二/三級警戒或未達警戒（站名正規化＋流域消歧，
  未比對/歧義/逾 24 小時舊值標無法判讀，絕不標安全）。英文模式已全頁
  CJK 掃描，僅專有名詞（廠站名、底圖地名）與語言切換鈕保留中文。
- 即時影像（v1.9.0）：僅官方入口連結——tw.live/wra 水利署防災即時影像（河川、水門、滯洪池）與 tw.live 總入口，新分頁開啟並標示來源；未串接結構化點位/座標/串流，類別無法判讀、點位數 0 非影像支數。
- 伏流/再生水：未找到免金鑰資料，標無法判讀並附官方入口，絕不假造、
  絕不標示安全/正常/合格。彙總標記為約略中心，非取水/工廠位置。
- 參考目錄舊 `data.wra.gov.tw` 連結實測失效（HTTP 000），改用
  data.gov.tw 溯源之現行水利署/台水開放資料；非官方工具，
  正式資訊以各機關公告為準。

## 情境模擬 / Scenario simulation

`GET /api/scenario?initial_storage_pct=50&daily_inflow_pct=0.5&daily_outflow_pct=2&days=30`
（可選 `rainfall_mm_per_day` + `rainfall_to_storage_pct_per_mm`，雨量係數須由使用者提供）

假設性 what-if 試算：`storage(t+1)=clamp(storage(t)+入流-出流+雨量×係數,0,100)`，參數全由使用者提供，未串接即時蓄水、庫容或官方入流預報，非預測、非官方乾旱/洪水警戒。缺參數或超出範圍回 `cannot_judge` 並列明欄位，不假造預設值、不代表安全。輸出含逐日序列、最終蓄水率、累積溢流/缺口、首次低於 20%/10% 之日。

Hypothetical what-if only: all parameters are caller-supplied, no live storage, capacity or official inflow forecast is ingested; not a forecast and not an official warning. Missing/out-of-range parameters return `cannot_judge` naming the fields — never defaulted, never means safe.

## Geo formats batch 1 / 地理格式批次 1 (unreleased / 未發布)

STAC 1.0 (`/stac`, `/stac/collections`, `/stac/search`), MVT 2.1 vector
tiles (`/tiles/{id}/{z}/{x}/{y}.mvt`, `/tilejson/{id}`), GeoParquet 1.1
export (`/ogc/collections/{id}/items.parquet`), and 3D Tiles 1.1
(`/3dtiles/{id}/tileset.json` + `points.glb`). Self-tested only, not
certified; unknowns are `cannot_judge`, never guessed. See
[docs/GEO-FORMATS.md](docs/GEO-FORMATS.md).

STAC 1.0 目錄/集合/搜尋、MVT 2.1 向量圖磚、GeoParquet 1.1 匯出與
3D Tiles 1.1 tileset + GLB 點雲。僅本機自測、未認證；未知值
`cannot_judge` 不臆測。詳見 [docs/GEO-FORMATS.md](docs/GEO-FORMATS.md)。

---

## Unified collector / 統一收集器 (`tw-collector/1`)

Every point/source carries evidence （實測 observed / 衛星 satellite /
模型 model / 登錄 registry / 統計 statistics / 無法判讀 cannot_judge),
datum, unit and quality fields; `GET /api/collector` publishes the
schema and declared source catalog. Satellite has no integrated
source yet and is declared `cannot_judge`, never fabricated;
river/groundwater station datums and units vary and are not
directly comparable. See [docs/COLLECTOR.md](docs/COLLECTOR.md).

每筆點位/來源都帶證據、基準、單位與品質欄位；`GET /api/collector`
公布 schema 與宣告來源目錄。衛星目前無來源、明示 `cannot_judge`
不假造；河川/地下水各站基準與單位不一，不可直接比較。

## Offline behaviour / 離線行為

- 繁體中文：本機服務可離線啟動，但前端 CDN 資源與地圖圖磚需連網，離線時地圖可能空白、部分前端功能不可用；上游即時資料亦需連線至官方來源，斷網或來源失敗時資料無法更新、可能缺漏或過期，不得視為即時狀態或安全結論（無法判讀不等於安全）。本套未提供 service worker 離線快取。
- English: The local service starts offline, but CDN assets and map tiles need connectivity, so offline the map may be blank and some front-end features unavailable; upstream realtime data also requires reaching the official sources, and when the network or a source fails the data cannot update and may be missing or stale — never treat it as live state or a safety conclusion (cannot-judge is not safe). No service-worker offline cache is provided.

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

## Local AI features / 本機 AI 功能

摘要/分類/問答/異常偵測/報告草稿，本機 Ollama qwen 優先、信心<0.80或複雜才升級雲端（機密永不升級、無雲端金鑰 cannot_judge、高風險人工確認、負載自動調整、啟停閘門）。詳見 [docs/AI.md](docs/AI.md)。Local-first AI tasks via ai-router/ai-guardrails; see docs/AI.md.

## Demo / 示範

- [Demo guide / 示範文件](docs/DEMO.md) — local trial, screenshot, honest hosted-demo status. 本機試用、截圖與託管 demo 誠實狀態。
