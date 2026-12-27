# Taiwan Water Hub

[![CI](https://github.com/thorughbred78ai-svg/taiwan-water-hub/actions/workflows/ci.yml/badge.svg)](https://github.com/thorughbred78ai-svg/taiwan-water-hub/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-axum-orange.svg)](https://www.rust-lang.org/)

Unified water-resources GIS for Taiwan in one Rust service: reservoir
storage, water rights, river level, groundwater, wastewater-discharge
(effluent) sensors, desalination plants, NLMA sewer-cloud public
wastewater plants, subsurface flow and reclaimed water on a MapLibre
GL map with
keyword / county / district / category search, a synced list, statistics
and CSV export. Bilingual zh-TW / English UI. Creator: HHHuang. MIT.

![Screenshot](docs/screenshot.png)

## Quick start

```bash
cargo run --release        # http://127.0.0.1:8936
# PORT=9000 BIND_ADDR=127.0.0.1:9000 ./target/release/taiwan-water-hub
curl -s http://127.0.0.1:8936/api/health
curl -s "http://127.0.0.1:8936/api/points?category=reservoir"
```

## Data sources (probed live 2026-12-27, keyless unless noted)

| Category | Source | Status |
|---|---|---|
| Reservoir storage | WRA open data status + daily operations, ArcGIS GIC_WMS layer 86 points | Live (HTTP 200) |
| Water rights | WRA open data, central-authority valid rights, monthly snapshot | Snapshot, county aggregate only |
| River level | WRA IoW river stations (1,712) | Live (HTTP 200) |
| Groundwater | WRA IoW groundwater stations (782) | Live (HTTP 200) |
| Effluent (wastewater discharge) | NCHC CKAN wra04 resource → STA SensorThings (sta.colife.org.tw), NLMA stations | Live keyless, 17 GIS points; freshness varies; volume ≠ quality compliance |
| Desalination | WRA annual snapshot via data.gov.tw 139023 (catalogued by Twinkle Hub tw/139023) → opendata.wra.gov.tw JSON | Snapshot keyless, latest 2025, 25 plants; no coordinates/unit in dataset, list/search only |
| Sewer | NLMA sewer cloud scloud.nlma.gov.tw/web public API (StatisticsWeb + SewageInfoWeb) | Live keyless/no-login, 85 public wastewater plants GIS points + national monthly statistics (ROC 115/11: 368 x10k t/day treated, 429 x10k receiver households); coordinates/design CMD snapshot 2026-12-27; county coverage rate not in public API = cannot judge |
| Subsurface flow | WRA open-data landing cl.aspx?n=4027 → opendata.wra.gov.tw; no keyless dataset found | Cannot judge, official link |
| Reclaimed water | WRA open-data landing cl.aspx?n=4027; no keyless realtime dataset found | Cannot judge, official link |

"Cannot judge" never means safe, normal or compliant. Water-rights
markers are approximate county centres, not withdrawal locations, and no
holder personal data is shown. Unofficial tool; official notices from
the Water Resources Agency and other authorities prevail.

## API

`GET /api/health` · `GET /api/sources` · `GET /api/points?category=&county=&district=&q=&limit=`
· `GET /api/stats` · `GET /api/sewer` (national sewer statistics, monthly
series, GHG inventory, county-coverage cannot-judge) · `GET /api/export.csv` — see [docs/API.md](docs/API.md),
[SKILL.md](SKILL.md), [mcp/README.md](mcp/README.md),
[telegram/README.md](telegram/README.md).

Runs on 127.0.0.1:8936 with systemd socket activation and 600s idle
exit, mimalloc, graceful bind-failure exit(1), `BIND_ADDR`/`PORT`
overrides. See docs/BUILD.md, SECURITY.md, docs/SIGNING.md.

---

## 台灣統一水資源 GIS 圖台

單一 Rust axum 服務彙整九類水資源：水庫蓄水、水權、河川水位、地下水、
伏流、放流水、再生水、海淡水、下水道。MapLibre GL 地圖（縮放/拖曳/popup）、
關鍵字＋縣市＋區＋類別搜尋、清單同步、統計、CSV 匯出，雙語介面。

- 水庫：水利署開放資料水庫水情＋每日營運，對接 ArcGIS GIC_WMS 圖層 86
  水庫點位，蓄水率＝有效蓄水量/容量；缺值標無法判讀。
- 水權：中央主管機關有效水權月快照，僅縣市彙總（件數/年登記引用水量），
  不含縣市核發、不呈現水權人個資；標記為縣市約略中心，非取水位置。
  登記量非實際耗水。
- 河川水位/地下水：水利署 IoW 免金鑰即時測站。
- 放流水（v1.1.0）：國網中心 CKAN wra04 污水放水量感測器資源 →
  STA SensorThings 免金鑰，17 站 GIS 點位＋最新 m³（原資源篩選
  營建署回 0 筆，已改國土管理署）；各站時間不一（部分較舊），
  放水量不等於水質合格，縣市/區未提供不推測。
- 海淡水（v1.1.0）：Twinkle Hub 目錄 tw/139023 溯源 data.gov.tw
  139023 → 水利署開放資料 JSON，年報最新 2025 年 25 廠設計出水量；
  非即時產水，資料集無座標/單位，僅清單搜尋、不假造點位。
- 下水道（v1.2.0）：國土管理署公共污水處理廠智慧管理雲平台
  https://scloud.nlma.gov.tw/web 免登入/免金鑰公開 API 實測
  （2026-12-27）：85 座公共污水處理廠 GIS 點位（縣市/區/地址/生物
  處理程序/環境教育導覽/設計平均水量 CMD，座標與設計值為
  2026-12-27 快照、廠清單即時）＋全國月統計（民國115年11月：
  每日平均處理 368 萬公噸、用戶接管 429 萬戶、用電 2,906 萬度/月、
  BOD/COD/SS/氨氮削減量）＋溫室氣體盤查（114年度 31 萬公噸CO2e/年、
  0.228 公斤CO2e/m³），見 `/api/sewer` 與 `/api/points?category=sewer`。
  設計 CMD 非實際處理量/放流水質；縣市污水下水道普及率未在公開
  API 提供（僅全國接管戶數），標無法判讀、勿推算縣市普及率。
  登入/驗證碼僅會員功能，未使用、未繞過。
- 水利署開放資料入口 https://www.wra.gov.tw/cl.aspx?n=4027 連結
  opendata.wra.gov.tw 與 data.gov.tw（實測 200）。
- 伏流/再生水：未找到免金鑰資料，標無法判讀並附官方入口，
  絕不假造、絕不標示安全/正常/合格。
- 來源機關含水利署、地調、農水署、國土署、縣市與自來水公司之官方入口
  連結（見 /api/sources）；非官方工具，正式資訊以各機關公告為準。
