# OGC / STAC / WFS / WMS endpoints (English)

Taiwan Water Hub serves 16 categories of Taiwan water data from one Rust
binary (default `http://127.0.0.1:8936`). The geospatial endpoints below
are implemented and self-tested locally; **no official OGC certification
is claimed**. Unknown or missing values are `cannot_judge` — never zero,
never "safe". The hosted demo is static (screenshot + synthetic sample,
no backend/live data):
https://thorughbred78ai-svg.github.io/flagship-demo.html#taiwan-water-hub

## OGC API - Features
- `GET /ogc` — landing page
- `GET /ogc/collections` — collection list (one per water category)
- `GET /ogc/collections/{id}/items?limit=5` — GeoJSON items, bbox/limit
- `GET /ogc/collections/{id}/items.parquet` — GeoParquet 1.1 export

## WFS 2.0 / WMS 1.3
- `GET /wfs?service=WFS&version=2.0.0&request=GetCapabilities` — GeoJSON/GML
- `GET /wms?service=WMS&version=1.3.0&request=GetCapabilities` — SVG/BMP
  GetMap, JSON GetFeatureInfo

## STAC 1.0 and tiles
- `GET /stac`, `GET /stac/collections`, `GET /stac/search`
- MVT 2.1 vector tiles: `/tiles/{id}/{z}/{x}/{y}.mvt`, `/tilejson/{id}`
- 3D Tiles 1.1: `/3dtiles/{id}/tileset.json` + `points.glb`
- Details and limits: [GEO-FORMATS.md](GEO-FORMATS.md)

## Try it locally
```bash
cargo run --release
curl -s http://127.0.0.1:8936/ogc/collections
curl -s "http://127.0.0.1:8936/ogc/collections/reservoir/items?limit=5"
curl -s "http://127.0.0.1:8936/wfs?service=WFS&version=2.0.0&request=GetCapabilities"
curl -s "http://127.0.0.1:8936/wms?service=WMS&version=1.3.0&request=GetCapabilities"
curl -s http://127.0.0.1:8936/stac/collections
```

Data provenance, freshness and per-category limits are documented in the
README data-source table; several categories are snapshots or
`cannot_judge` where no keyless source exists. Unofficial tool — Water
Resources Agency and other authorities' notices prevail.
