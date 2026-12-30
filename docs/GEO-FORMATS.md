# Geo Formats Batch 1 / 地理格式批次 1

STAC 1.0, Mapbox Vector Tiles (MVT 2.1), GeoParquet 1.1, and
3D Tiles 1.1 — minimal complete implementations in pure Rust with no
new dependencies (`geo-formats`, canonical source in
`taiwan-shared-crates/crates/geo-formats`, vendored byte-identical
until a shared-crates release tag including it is published).

STAC 1.0、MVT 2.1 向量圖磚、GeoParquet 1.1 與 3D Tiles 1.1 的最小
完整實作，純 Rust、零新依賴（`geo-formats`，canonical 來源為
`taiwan-shared-crates/crates/geo-formats`，在 shared-crates 發布含
此 crate 的 release tag 前以 byte-identical 方式 vendored）。

## Endpoints / 端點

| Endpoint | Description |
|---|---|
| `GET /stac` | STAC 1.0 Catalog / STAC 目錄 |
| `GET /stac/collections` | STAC Collections / 集合清單 |
| `GET /stac/collections/{id}` | One STAC Collection / 單一集合 |
| `GET /stac/collections/{id}/items?bbox=&limit=&offset=` | STAC Items / 項目 |
| `GET /stac/search?collections=&bbox=&limit=&offset=` | STAC item search (GET) / 項目搜尋 |
| `GET /tilejson/{id}` | TileJSON 3.0.0 |
| `GET /tiles/{id}/{z}/{x}/{y}.mvt` | MVT 2.1 vector tile, WebMercatorQuad XYZ (z 0–18) / 向量圖磚 |
| `GET /ogc/collections/{id}/items.parquet` | GeoParquet 1.1 export (WKB) / 匯出 |
| `GET /3dtiles/{id}/tileset.json` | 3D Tiles 1.1 tileset / tileset |
| `GET /3dtiles/{id}/points.glb` | glTF 2.0 binary point cloud / GLB 點雲 |

OGC API – Features / WFS / WMS endpoints are unchanged.
既有 OGC API – Features / WFS / WMS 端點不變。

## Honesty rules / 誠實原則

- Self-tested locally only (unit tests, runtime smoke, independent
  MVT decoder and Parquet reader round-trips). No official OGC /
  STAC / 3D Tiles conformance suite has been run and **no
  certification is claimed** (`x-certification: not_certified`).
  僅本機自測（單元測試、runtime smoke、獨立 MVT 解碼器與 Parquet
  讀取器往返驗證）；未跑官方符合性測試，**不宣稱任何認證**。
- Unknown license / extent / datetime / elevation is
  `cannot_judge`, never guessed. STAC unknown license uses
  `"various"` + `x-license-status: cannot_judge`; unknown extent
  uses null bbox + `x-extent-status: cannot_judge`.
  未知授權/範圍/時間/高程一律 `cannot_judge`，絕不臆測。
- Features without geometry are never placed at invented
  coordinates: excluded from tiles/GeoParquet/GLB and counted
  (`x-geoparquet-excluded-no-geometry` header). Absence of data
  never means safe/normal/compliant.
  無幾何圖徵絕不放到捏造座標：自圖磚/GeoParquet/GLB 排除並計數；
  無資料不代表安全/正常/合格。

## Limitations / 限制

- MVT: no clipping or simplification; buffer is 1/16 tile, geometry
  may extend into the buffer zone. Polygon winding is normalized;
  MultiPolygon inner-ring detection beyond ring order is
  approximated. Scalar properties only (others JSON-stringified).
  MVT 未做裁切/簡化，緩衝 1/16 圖磚；屬性僅純量（其餘 JSON 字串化）。
- GeoParquet: PLAIN encoding, uncompressed, required columns
  `id` / `properties` (JSON) / `geometry` (WKB, CRS84 default).
  Exports cap at 50,000 features (`x-truncated` header).
  GeoParquet 為 PLAIN、未壓縮，欄位 `id`/`properties`/`geometry`；
  匯出上限 50,000 圖徵（`x-truncated` 標頭明示）。
- 3D Tiles: single tileset + GLB POINTS on the WGS84 ellipsoid
  surface (height 0); feature elevation is unknown
  (`x-height-status: cannot_judge`), no buildings/terrain are
  fabricated. No point features → 404 cannot-judge, not empty 3D.
  3D Tiles 為單一 tileset + 橢球面 GLB 點雲；高程未知標示
  cannot_judge，不捏造建物/地形；無點圖徵回 404 cannot-judge。
- STAC search is GET-only with `collections`/`bbox`/`limit`/
  `offset`; no POST search, no datetime/query extensions.
  STAC 搜尋僅 GET（collections/bbox/limit/offset），無 POST 與
  datetime/query 擴充。
