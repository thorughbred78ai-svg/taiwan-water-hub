# Taiwan Water Hub

[![CI](https://github.com/thorughbred78ai-svg/taiwan-water-hub/actions/workflows/ci.yml/badge.svg)](https://github.com/thorughbred78ai-svg/taiwan-water-hub/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-axum-orange.svg)](https://www.rust-lang.org/)

Unified water-resources GIS for Taiwan in one Rust service: reservoir
storage, water rights, river level, groundwater, subsurface flow,
effluent, reclaimed water and desalination on a MapLibre GL map with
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
| Subsurface flow | No keyless realtime/snapshot dataset found | Cannot judge, official link |
| Effluent | MOENV needs API key; IoW uswg HTTP 401 | Cannot judge, official link |
| Reclaimed water | No keyless realtime dataset found | Cannot judge, official link |
| Desalination | No keyless realtime dataset found | Cannot judge, official link |

"Cannot judge" never means safe, normal or compliant. Water-rights
markers are approximate county centres, not withdrawal locations, and no
holder personal data is shown. Unofficial tool; official notices from
the Water Resources Agency and other authorities prevail.

## API

`GET /api/health` · `GET /api/sources` · `GET /api/points?category=&county=&district=&q=&limit=`
· `GET /api/stats` · `GET /api/export.csv` — see [docs/API.md](docs/API.md),
[SKILL.md](SKILL.md), [mcp/README.md](mcp/README.md),
[telegram/README.md](telegram/README.md).

Runs on 127.0.0.1:8936 with systemd socket activation and 600s idle
exit, mimalloc, graceful bind-failure exit(1), `BIND_ADDR`/`PORT`
overrides. See docs/BUILD.md, SECURITY.md, docs/SIGNING.md.

---

## 台灣統一水資源 GIS 圖台

單一 Rust axum 服務彙整八類水資源：水庫蓄水、水權、河川水位、地下水、
伏流、放流水、再生水、海淡水。MapLibre GL 地圖（縮放/拖曳/popup）、
關鍵字＋縣市＋區＋類別搜尋、清單同步、統計、CSV 匯出，雙語介面。

- 水庫：水利署開放資料水庫水情＋每日營運，對接 ArcGIS GIC_WMS 圖層 86
  水庫點位，蓄水率＝有效蓄水量/容量；缺值標無法判讀。
- 水權：中央主管機關有效水權月快照，僅縣市彙總（件數/年登記引用水量），
  不含縣市核發、不呈現水權人個資；標記為縣市約略中心，非取水位置。
  登記量非實際耗水。
- 河川水位/地下水：水利署 IoW 免金鑰即時測站。
- 伏流/放流水/再生水/海淡水：2026-12-27 實測未找到免金鑰即時資料
  （環境部需金鑰、IoW uswg 回 401），標無法判讀並附官方入口，
  絕不假造、絕不標示安全/正常/合格。
- 來源機關含水利署、地調、農水署、國土署、縣市與自來水公司之官方入口
  連結（見 /api/sources）；非官方工具，正式資訊以各機關公告為準。
