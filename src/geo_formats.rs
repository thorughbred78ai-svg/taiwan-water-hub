//! Geo formats batch 1: STAC 1.0, Mapbox Vector Tiles (MVT 2.1),
//! GeoParquet 1.1 (WKB), and 3D Tiles 1.1 tileset + glTF binary points.
//!
//! Canonical source: `taiwan-shared-crates/crates/geo-formats`. The same
//! file is vendored into taiwan-geosecure / taiwan-water-hub /
//! taiwan-gis-ai until a shared-crates release tag including this crate
//! is published (those repos pin a git tag and must build standalone).
//! Keep the copies byte-identical; fix here first, then re-copy.
//!
//! Honesty rules (all repos): self-tested locally only, no official
//! conformance suite has been run and no certification is claimed.
//! Unknown license / extent / datetime / elevation is reported as
//! `cannot_judge`, never guessed. Features without geometry are never
//! placed at invented coordinates.
//!
//! 雙語說明：本模組提供 STAC 1.0 目錄/集合/項目、MVT 2.1 向量圖磚、
//! GeoParquet 1.1（WKB 幾何欄）與 3D Tiles 1.1 tileset + GLB 點雲的
//! 最小完整實作。僅本機自測，未跑官方符合性測試，不宣稱任何認證。
//! 未知授權/範圍/時間/高程一律標示 cannot_judge，不臆測；無幾何的
//! 圖徵絕不放到捏造座標。

use serde_json::{json, Value};
use std::collections::BTreeMap;

pub const STAC_VERSION: &str = "1.0.0";
pub const NOT_CERTIFIED_EN: &str =
    "Self-tested locally only; no official conformance suite run, no certification claimed. Unknown values are cannot_judge, never guessed.";
pub const NOT_CERTIFIED_ZH: &str =
    "僅本機自測，未執行官方符合性測試，不宣稱任何認證；未知值標示 cannot_judge，絕不臆測。";

/// Collection metadata shared by STAC / tiles / export endpoints.
#[derive(Clone, Debug)]
pub struct CollectionMeta {
    pub id: String,
    pub title: String,
    pub description: String,
    /// [min_lon, min_lat, max_lon, max_lat] in CRS84, if actually known.
    pub bbox: Option<[f64; 4]>,
    /// SPDX id if actually known; None = cannot_judge.
    pub license: Option<String>,
    pub item_count: Option<usize>,
}

impl CollectionMeta {
    pub fn new(id: &str, title: String, description: String) -> Self {
        Self {
            id: id.to_string(),
            title,
            description,
            bbox: None,
            license: None,
            item_count: None,
        }
    }
}

/// Bounding box of a GeoJSON geometry, CRS84. None if no valid position.
pub fn geometry_bbox(geom: &Value) -> Option<[f64; 4]> {
    fn walk(v: &Value, bb: &mut [f64; 4], found: &mut bool) {
        if let Some(a) = v.as_array() {
            if a.len() >= 2 && a[0].is_number() && a[1].is_number() {
                if let (Some(x), Some(y)) = (a[0].as_f64(), a[1].as_f64()) {
                    if x.is_finite() && y.is_finite() && x.abs() <= 180.0 && y.abs() <= 90.0 {
                        bb[0] = bb[0].min(x);
                        bb[1] = bb[1].min(y);
                        bb[2] = bb[2].max(x);
                        bb[3] = bb[3].max(y);
                        *found = true;
                    }
                }
            } else {
                for c in a {
                    walk(c, bb, found);
                }
            }
        }
    }
    let mut bb = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    let mut found = false;
    if let Some(c) = geom.get("coordinates") {
        walk(c, &mut bb, &mut found);
    }
    if let Some(gs) = geom.get("geometries").and_then(Value::as_array) {
        for g in gs {
            if let Some(b) = geometry_bbox(g) {
                bb[0] = bb[0].min(b[0]);
                bb[1] = bb[1].min(b[1]);
                bb[2] = bb[2].max(b[2]);
                bb[3] = bb[3].max(b[3]);
                found = true;
            }
        }
    }
    found.then_some(bb)
}

pub fn features_bbox(features: &[Value]) -> Option<[f64; 4]> {
    let mut out: Option<[f64; 4]> = None;
    for f in features {
        if let Some(b) = f.get("geometry").and_then(geometry_bbox) {
            out = Some(match out {
                None => b,
                Some(mut o) => {
                    o[0] = o[0].min(b[0]);
                    o[1] = o[1].min(b[1]);
                    o[2] = o[2].max(b[2]);
                    o[3] = o[3].max(b[3]);
                    o
                }
            });
        }
    }
    out
}

pub fn bbox_intersects(a: [f64; 4], b: [f64; 4]) -> bool {
    a[0] <= b[2] && a[2] >= b[0] && a[1] <= b[3] && a[3] >= b[1]
}

// ---------------------------------------------------------------- STAC

pub fn stac_catalog(
    id: &str,
    title: &str,
    description: &str,
    collections: &[CollectionMeta],
) -> Value {
    let mut links = vec![
        json!({"href": "/stac", "rel": "self", "type": "application/json"}),
        json!({"href": "/stac", "rel": "root", "type": "application/json"}),
        json!({"href": "/stac/collections", "rel": "data", "type": "application/json", "title": "Collections"}),
        json!({"href": "/stac/search", "rel": "search", "type": "application/geo+json", "title": "Item search (GET: collections, bbox, limit, offset)"}),
    ];
    for c in collections {
        links.push(
            json!({"href": format!("/stac/collections/{}", c.id), "rel": "child",
            "type": "application/json", "title": c.title}),
        );
    }
    json!({
        "type": "Catalog",
        "stac_version": STAC_VERSION,
        "id": id,
        "title": title,
        "description": description,
        // Classes actually implemented here; declaration is not certification.
        "conformsTo": [
            "https://api.stacspec.org/v1.0.0/core",
            "https://api.stacspec.org/v1.0.0/collections",
            "https://api.stacspec.org/v1.0.0/item-search"
        ],
        "links": links,
        "x-certification": "not_certified",
        "conformance_claimed": false,
        "x-note_en": NOT_CERTIFIED_EN,
        "x-note_zh": NOT_CERTIFIED_ZH,
    })
}

pub fn stac_collections(collections: &[CollectionMeta]) -> Value {
    json!({
        "collections": collections.iter().map(stac_collection).collect::<Vec<_>>(),
        "links": [
            {"href": "/stac/collections", "rel": "self", "type": "application/json"},
            {"href": "/stac", "rel": "root", "type": "application/json"}
        ],
        "x-certification": "not_certified",
        "conformance_claimed": false,
    })
}

pub fn stac_collection(c: &CollectionMeta) -> Value {
    // STAC requires extent + license. Unknown spatial extent uses nulls
    // (allowed by the spec) and unknown license uses "various"; both are
    // additionally flagged cannot_judge instead of being invented.
    let spatial_bbox: Value = match c.bbox {
        Some(b) => json!([b]),
        None => json!([[null, null, null, null]]),
    };
    let mut col = json!({
        "type": "Collection",
        "stac_version": STAC_VERSION,
        "id": c.id,
        "title": c.title,
        "description": c.description,
        "license": c.license.clone().unwrap_or_else(|| "various".to_string()),
        "extent": {
            "spatial": {"bbox": spatial_bbox},
            "temporal": {"interval": [[null, null]]}
        },
        "links": [
            {"href": format!("/stac/collections/{}", c.id), "rel": "self", "type": "application/json"},
            {"href": "/stac", "rel": "root", "type": "application/json"},
            {"href": format!("/stac/collections/{}/items", c.id), "rel": "items", "type": "application/geo+json"},
            {"href": format!("/tiles/{}/{{z}}/{{x}}/{{y}}.mvt", c.id), "rel": "tiles",
             "type": "application/vnd.mapbox-vector-tile", "templated": true,
             "title": "Vector tiles (MVT 2.1, WebMercatorQuad XYZ)"},
            {"href": format!("/ogc/collections/{}/items.parquet", c.id), "rel": "enclosure",
             "type": "application/vnd.apache.parquet", "title": "GeoParquet 1.1 export (WKB)"},
            {"href": format!("/3dtiles/{}/tileset.json", c.id), "rel": "enclosure",
             "type": "application/json", "title": "3D Tiles 1.1 tileset (points on ellipsoid surface)"}
        ],
        "x-certification": "not_certified",
        "conformance_claimed": false,
    });
    if c.license.is_none() {
        col["x-license-status"] = json!("cannot_judge");
    }
    if c.bbox.is_none() {
        col["x-extent-status"] = json!("cannot_judge");
    }
    if let Some(n) = c.item_count {
        col["x-item-count"] = json!(n);
    }
    col
}

/// One GeoJSON feature as a STAC Item. `properties.datetime` comes from
/// an `observed_at`/`datetime` property when present, else null with a
/// cannot_judge flag (STAC allows null datetime with start/end present).
pub fn stac_item(feature: &Value, collection_id: &str) -> Value {
    let id = feature
        .get("id")
        .map(|v| match v {
            Value::String(s) => s.clone(),
            other => other.to_string(),
        })
        .unwrap_or_default();
    let geometry = feature.get("geometry").cloned().unwrap_or(Value::Null);
    let mut props = feature
        .get("properties")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let datetime = props
        .get("datetime")
        .or_else(|| props.get("observed_at"))
        .and_then(Value::as_str)
        .map(str::to_string);
    match &datetime {
        Some(dt) => {
            props.insert("datetime".into(), json!(dt));
        }
        None => {
            props.insert("datetime".into(), Value::Null);
            props.insert("start_datetime".into(), Value::Null);
            props.insert("end_datetime".into(), Value::Null);
            props.insert("x-datetime-status".into(), json!("cannot_judge"));
        }
    }
    let mut item = json!({
        "type": "Feature",
        "stac_version": STAC_VERSION,
        "id": id,
        "geometry": geometry,
        "properties": Value::Object(props),
        "links": [
            {"href": format!("/stac/collections/{collection_id}/items"), "rel": "collection", "type": "application/geo+json"},
            {"href": "/stac", "rel": "root", "type": "application/json"}
        ],
        "assets": {},
        "collection": collection_id,
    });
    if let Some(b) = item.get("geometry").and_then(geometry_bbox) {
        item["bbox"] = json!(b);
    }
    item
}

pub fn stac_item_collection(
    items: Vec<Value>,
    number_matched: usize,
    self_href: &str,
    next_href: Option<String>,
) -> Value {
    let returned = items.len();
    let mut links = vec![
        json!({"href": self_href, "rel": "self", "type": "application/geo+json"}),
        json!({"href": "/stac", "rel": "root", "type": "application/json"}),
    ];
    if let Some(next) = next_href {
        links.push(json!({"href": next, "rel": "next", "type": "application/geo+json"}));
    }
    json!({
        "type": "FeatureCollection",
        "stac_version": STAC_VERSION,
        "features": items,
        "numberMatched": number_matched,
        "numberReturned": returned,
        "links": links,
        "x-certification": "not_certified",
        "conformance_claimed": false,
    })
}

/// Minimal structural self-check (not an official validator).
/// Used by tests and crate consumers; vendored module copies may not call it.
#[allow(dead_code)]
pub fn validate_stac(v: &Value) -> Vec<String> {
    let mut issues = Vec::new();
    if v.get("stac_version").and_then(Value::as_str) != Some(STAC_VERSION) {
        issues.push("stac_version missing or not 1.0.0".into());
    }
    match v.get("type").and_then(Value::as_str) {
        Some("Catalog") | Some("Collection") => {
            if v.get("id").and_then(Value::as_str).unwrap_or("").is_empty() {
                issues.push("id missing".into());
            }
            if v.get("description").is_none() {
                issues.push("description missing".into());
            }
            if v.get("type").and_then(Value::as_str) == Some("Collection") {
                if v.get("license").is_none() {
                    issues.push("license missing".into());
                }
                if v.pointer("/extent/spatial/bbox").is_none() {
                    issues.push("extent.spatial.bbox missing".into());
                }
                if v.pointer("/extent/temporal/interval").is_none() {
                    issues.push("extent.temporal.interval missing".into());
                }
            }
        }
        Some("Feature") => {
            if v.get("geometry").is_none() {
                issues.push("geometry missing".into());
            }
            if v.pointer("/properties/datetime").is_none() {
                issues.push("properties.datetime missing".into());
            }
            if v.get("assets").is_none() {
                issues.push("assets missing".into());
            }
        }
        Some("FeatureCollection") => {
            if v.get("features").and_then(Value::as_array).is_none() {
                issues.push("features missing".into());
            }
        }
        _ => issues.push("type missing or unknown".into()),
    }
    if v.get("links").and_then(Value::as_array).is_none() {
        issues.push("links missing".into());
    }
    issues
}

// ------------------------------------------------- vector tiles (MVT)

pub const MVT_EXTENT: u32 = 4096;
pub const MAX_TILE_ZOOM: u32 = 18;

/// WebMercatorQuad (XYZ) tile bbox in CRS84 degrees.
pub fn mercator_tile_bbox(z: u32, x: u32, y: u32) -> Option<[f64; 4]> {
    if z > MAX_TILE_ZOOM {
        return None;
    }
    let n = f64::from(1u32 << z);
    if f64::from(x) >= n || f64::from(y) >= n {
        return None;
    }
    let lon = |tx: f64| tx / n * 360.0 - 180.0;
    let lat = |ty: f64| {
        (std::f64::consts::PI * (1.0 - 2.0 * ty / n))
            .sinh()
            .atan()
            .to_degrees()
    };
    Some([
        lon(f64::from(x)),
        lat(f64::from(y) + 1.0),
        lon(f64::from(x) + 1.0),
        lat(f64::from(y)),
    ])
}

fn lonlat_to_tile(lon: f64, lat: f64, z: u32, x: u32, y: u32) -> (i32, i32) {
    let n = f64::from(1u32 << z);
    let gx = (lon + 180.0) / 360.0 * n;
    let lat_rad = lat.clamp(-85.051_128_78, 85.051_128_78).to_radians();
    let gy = (1.0 - (lat_rad.tan() + 1.0 / lat_rad.cos()).ln() / std::f64::consts::PI) / 2.0 * n;
    (
        ((gx - f64::from(x)) * f64::from(MVT_EXTENT)).round() as i32,
        ((gy - f64::from(y)) * f64::from(MVT_EXTENT)).round() as i32,
    )
}

fn pb_varint(out: &mut Vec<u8>, mut v: u64) {
    loop {
        let b = (v & 0x7f) as u8;
        v >>= 7;
        if v == 0 {
            out.push(b);
            break;
        }
        out.push(b | 0x80);
    }
}
fn pb_tag(out: &mut Vec<u8>, field: u32, wire: u32) {
    pb_varint(out, u64::from(field << 3 | wire));
}
fn pb_bytes(out: &mut Vec<u8>, field: u32, data: &[u8]) {
    pb_tag(out, field, 2);
    pb_varint(out, data.len() as u64);
    out.extend_from_slice(data);
}
fn pb_packed_u32(out: &mut Vec<u8>, field: u32, vals: &[u32]) {
    let mut buf = Vec::new();
    for v in vals {
        pb_varint(&mut buf, u64::from(*v));
    }
    pb_bytes(out, field, &buf);
}
fn zigzag32(v: i32) -> u32 {
    ((v << 1) ^ (v >> 31)) as u32
}

/// Geometry parts as paths of (lon, lat); returns MVT geom type
/// (1 point, 2 linestring, 3 polygon).
type Paths = Vec<Vec<(f64, f64)>>;

fn geometry_paths(geom: &Value) -> Option<(u32, Paths)> {
    fn pos(v: &Value) -> Option<(f64, f64)> {
        let a = v.as_array()?;
        Some((a.first()?.as_f64()?, a.get(1)?.as_f64()?))
    }
    fn path(v: &Value) -> Vec<(f64, f64)> {
        v.as_array()
            .map(|a| a.iter().filter_map(pos).collect())
            .unwrap_or_default()
    }
    fn paths(v: &Value) -> Vec<Vec<(f64, f64)>> {
        v.as_array()
            .map(|a| a.iter().map(path).collect())
            .unwrap_or_default()
    }
    let coords = geom.get("coordinates")?;
    match geom.get("type").and_then(Value::as_str)? {
        "Point" => Some((1, vec![vec![pos(coords)?]])),
        "MultiPoint" => Some((1, vec![path(coords)])),
        "LineString" => Some((2, vec![path(coords)])),
        "MultiLineString" | "Polygon" => {
            let t = if geom["type"] == "Polygon" { 3 } else { 2 };
            Some((t, paths(coords)))
        }
        "MultiPolygon" => {
            let mut rings = Vec::new();
            if let Some(polys) = coords.as_array() {
                for p in polys {
                    rings.extend(paths(p));
                }
            }
            Some((3, rings))
        }
        _ => None,
    }
}

/// Encode one MVT layer. Features whose bbox does not intersect the
/// tile (expanded by a 1/16-tile buffer) are omitted; geometry is not
/// clipped or simplified (documented limitation), coordinates may lie
/// in the buffer zone as the MVT spec allows. Polygon ring winding is
/// normalized (outer clockwise, inner counter-clockwise in tile space).
/// Returns None for out-of-range tile coordinates.
pub fn encode_mvt(layer_name: &str, features: &[Value], z: u32, x: u32, y: u32) -> Option<Vec<u8>> {
    let tb = mercator_tile_bbox(z, x, y)?;
    let buf_x = (tb[2] - tb[0]) / 16.0;
    let buf_y = (tb[3] - tb[1]) / 16.0;
    let expanded = [tb[0] - buf_x, tb[1] - buf_y, tb[2] + buf_x, tb[3] + buf_y];

    let mut keys: Vec<String> = Vec::new();
    let mut values: Vec<Vec<u8>> = Vec::new();
    let mut value_index: BTreeMap<String, u32> = BTreeMap::new();
    let mut encoded_features: Vec<Vec<u8>> = Vec::new();

    for f in features {
        let Some(geom) = f.get("geometry") else {
            continue;
        };
        let Some(fb) = geometry_bbox(geom) else {
            continue;
        };
        if !bbox_intersects(fb, expanded) {
            continue;
        }
        let Some((gtype, paths)) = geometry_paths(geom) else {
            continue;
        };
        // Geometry command stream.
        let mut cmds: Vec<u32> = Vec::new();
        let (mut cx, mut cy) = (0i32, 0i32);
        for (ring_idx, path) in paths.iter().enumerate() {
            let mut pts: Vec<(i32, i32)> = path
                .iter()
                .map(|(lon, lat)| lonlat_to_tile(*lon, *lat, z, x, y))
                .collect();
            if gtype == 3 {
                // Drop duplicated closing point; ClosePath re-closes.
                if pts.len() > 1 && pts.first() == pts.last() {
                    pts.pop();
                }
                if pts.len() < 3 {
                    continue;
                }
                let area2: i64 = pts
                    .iter()
                    .zip(pts.iter().cycle().skip(1))
                    .map(|(a, b)| i64::from(a.0) * i64::from(b.1) - i64::from(b.0) * i64::from(a.1))
                    .sum();
                // Tile space y grows downward: outer ring clockwise
                // means positive signed area; inner rings opposite.
                // (MultiPolygon inner/outer beyond first ring of each
                // polygon is approximated by ring order.)
                let want_positive = ring_idx == 0;
                if (area2 > 0) != want_positive && area2 != 0 {
                    pts.reverse();
                }
            }
            if pts.is_empty() {
                continue;
            }
            if gtype == 1 {
                cmds.push(1 | ((pts.len() as u32) << 3)); // MoveTo x N
                for (px, py) in &pts {
                    cmds.push(zigzag32(px - cx));
                    cmds.push(zigzag32(py - cy));
                    cx = *px;
                    cy = *py;
                }
            } else {
                cmds.push(1 | (1 << 3)); // MoveTo x1
                cmds.push(zigzag32(pts[0].0 - cx));
                cmds.push(zigzag32(pts[0].1 - cy));
                cx = pts[0].0;
                cy = pts[0].1;
                if pts.len() > 1 {
                    cmds.push(2 | (((pts.len() - 1) as u32) << 3)); // LineTo
                    for (px, py) in &pts[1..] {
                        cmds.push(zigzag32(px - cx));
                        cmds.push(zigzag32(py - cy));
                        cx = *px;
                        cy = *py;
                    }
                }
                if gtype == 3 {
                    cmds.push(7 | (1 << 3)); // ClosePath
                    cx = pts[0].0;
                    cy = pts[0].1;
                }
            }
        }
        if cmds.is_empty() {
            continue;
        }
        // Properties -> tags (scalar only; others JSON-stringified so
        // nothing is silently dropped).
        let mut tags: Vec<u32> = Vec::new();
        if let Some(props) = f.get("properties").and_then(Value::as_object) {
            for (k, v) in props {
                if v.is_null() {
                    continue;
                }
                let mut val = Vec::new();
                match v {
                    Value::String(s) => pb_bytes(&mut val, 1, s.as_bytes()),
                    Value::Bool(b) => {
                        pb_tag(&mut val, 7, 0);
                        pb_varint(&mut val, u64::from(*b));
                    }
                    Value::Number(n) => {
                        if let Some(i) = n.as_i64() {
                            // int_value is int64 (not sint64): plain
                            // two's-complement varint, no zigzag.
                            pb_tag(&mut val, 4, 0);
                            pb_varint(&mut val, i as u64);
                        } else if let Some(u) = n.as_u64() {
                            pb_tag(&mut val, 5, 0);
                            pb_varint(&mut val, u);
                        } else if let Some(d) = n.as_f64() {
                            pb_tag(&mut val, 3, 1);
                            val.extend_from_slice(&d.to_le_bytes());
                        }
                    }
                    other => pb_bytes(&mut val, 1, other.to_string().as_bytes()),
                }
                let vkey = format!("{val:?}");
                let vidx = *value_index.entry(vkey).or_insert_with(|| {
                    values.push(val);
                    (values.len() - 1) as u32
                });
                let kidx = match keys.iter().position(|ek| ek == k) {
                    Some(i) => i as u32,
                    None => {
                        keys.push(k.clone());
                        (keys.len() - 1) as u32
                    }
                };
                tags.push(kidx);
                tags.push(vidx);
            }
        }
        // MVT feature message: id=1, tags=2, type=3, geometry=4.
        let mut feat = Vec::new();
        if let Some(id) = f.get("id").and_then(|v| {
            v.as_u64()
                .or_else(|| v.as_str().and_then(|s| s.parse::<u64>().ok()))
        }) {
            pb_tag(&mut feat, 1, 0);
            pb_varint(&mut feat, id);
        }
        if !tags.is_empty() {
            pb_packed_u32(&mut feat, 2, &tags);
        }
        pb_tag(&mut feat, 3, 0); // type
        pb_varint(&mut feat, u64::from(gtype));
        pb_packed_u32(&mut feat, 4, &cmds);
        encoded_features.push(feat);
    }

    let mut layer = Vec::new();
    pb_tag(&mut layer, 15, 0); // version = 2
    pb_varint(&mut layer, 2);
    pb_bytes(&mut layer, 1, layer_name.as_bytes());
    for feat in &encoded_features {
        pb_bytes(&mut layer, 2, feat);
    }
    for k in &keys {
        pb_bytes(&mut layer, 3, k.as_bytes());
    }
    for v in &values {
        pb_bytes(&mut layer, 4, v);
    }
    pb_tag(&mut layer, 5, 0); // extent
    pb_varint(&mut layer, u64::from(MVT_EXTENT));

    let mut tile = Vec::new();
    pb_bytes(&mut tile, 3, &layer);
    Some(tile)
}

pub fn tilejson(collection_id: &str, title: &str, bbox: Option<[f64; 4]>) -> Value {
    let mut tj = json!({
        "tilejson": "3.0.0",
        "name": title,
        "tiles": [format!("/tiles/{collection_id}/{{z}}/{{x}}/{{y}}.mvt")],
        "minzoom": 0,
        "maxzoom": MAX_TILE_ZOOM,
        "vector_layers": [{"id": collection_id, "fields": {}}],
        "x-certification": "not_certified",
        "conformance_claimed": false,
        "x-note_en": "MVT 2.1, WebMercatorQuad XYZ, no clipping/simplification; buffer 1/16 tile.",
        "x-note_zh": "MVT 2.1、WebMercatorQuad XYZ；未做裁切/簡化，緩衝 1/16 圖磚。",
    });
    match bbox {
        Some(b) => tj["bounds"] = json!(b),
        None => tj["x-bounds-status"] = json!("cannot_judge"),
    }
    tj
}

// ------------------------------------------------------------- WKB

/// ISO WKB (little-endian) for Point/LineString/Polygon/Multi*.
pub fn geometry_wkb(geom: &Value) -> Option<Vec<u8>> {
    fn pos(v: &Value) -> Option<(f64, f64)> {
        let a = v.as_array()?;
        Some((a.first()?.as_f64()?, a.get(1)?.as_f64()?))
    }
    fn write_pos(out: &mut Vec<u8>, p: (f64, f64)) {
        out.extend_from_slice(&p.0.to_le_bytes());
        out.extend_from_slice(&p.1.to_le_bytes());
    }
    fn write_path(out: &mut Vec<u8>, v: &Value) {
        let pts: Vec<(f64, f64)> = v
            .as_array()
            .map(|a| a.iter().filter_map(pos).collect())
            .unwrap_or_default();
        out.extend_from_slice(&(pts.len() as u32).to_le_bytes());
        for p in pts {
            write_pos(out, p);
        }
    }
    fn header(out: &mut Vec<u8>, code: u32) {
        out.push(1); // little-endian
        out.extend_from_slice(&code.to_le_bytes());
    }
    let coords = geom.get("coordinates")?;
    let mut out = Vec::new();
    match geom.get("type").and_then(Value::as_str)? {
        "Point" => {
            header(&mut out, 1);
            write_pos(&mut out, pos(coords)?);
        }
        "LineString" => {
            header(&mut out, 2);
            write_path(&mut out, coords);
        }
        "Polygon" => {
            header(&mut out, 3);
            let rings = coords.as_array()?;
            out.extend_from_slice(&(rings.len() as u32).to_le_bytes());
            for r in rings {
                write_path(&mut out, r);
            }
        }
        "MultiPoint" => {
            header(&mut out, 4);
            let pts = coords.as_array()?;
            out.extend_from_slice(&(pts.len() as u32).to_le_bytes());
            for p in pts {
                header(&mut out, 1);
                write_pos(&mut out, pos(p)?);
            }
        }
        "MultiLineString" => {
            header(&mut out, 5);
            let lines = coords.as_array()?;
            out.extend_from_slice(&(lines.len() as u32).to_le_bytes());
            for l in lines {
                header(&mut out, 2);
                write_path(&mut out, l);
            }
        }
        "MultiPolygon" => {
            header(&mut out, 6);
            let polys = coords.as_array()?;
            out.extend_from_slice(&(polys.len() as u32).to_le_bytes());
            for p in polys {
                header(&mut out, 3);
                let rings = p.as_array()?;
                out.extend_from_slice(&(rings.len() as u32).to_le_bytes());
                for r in rings {
                    write_path(&mut out, r);
                }
            }
        }
        _ => return None,
    }
    Some(out)
}

// ------------------------------------------------------- GeoParquet
// Minimal Parquet writer: PLAIN encoding, UNCOMPRESSED, required
// BYTE_ARRAY columns (id, properties JSON, geometry WKB), DataPageV1,
// Thrift-compact footer with GeoParquet `geo` key-value metadata.
// Features without encodable geometry are excluded and counted by the
// caller via `geoparquet_excluded` semantics: this function returns
// (bytes, written, excluded).

struct ThriftCompact {
    out: Vec<u8>,
    stack: Vec<i16>,
}
impl ThriftCompact {
    fn new() -> Self {
        Self {
            out: Vec::new(),
            stack: vec![0],
        }
    }
    fn begin_struct(&mut self) {
        self.stack.push(0);
    }
    fn end_struct(&mut self) {
        self.out.push(0);
        self.stack.pop();
    }
    fn field(&mut self, id: i16, ty: u8) {
        let last = *self.stack.last().unwrap();
        let delta = id - last;
        if (1..=15).contains(&delta) {
            self.out.push(((delta as u8) << 4) | ty);
        } else {
            self.out.push(ty);
            self.write_i16(id);
        }
        *self.stack.last_mut().unwrap() = id;
    }
    fn varint(&mut self, mut v: u64) {
        loop {
            let b = (v & 0x7f) as u8;
            v >>= 7;
            if v == 0 {
                self.out.push(b);
                break;
            }
            self.out.push(b | 0x80);
        }
    }
    fn write_i16(&mut self, v: i16) {
        self.varint(((i32::from(v) << 1) ^ (i32::from(v) >> 31)) as u32 as u64);
    }
    fn i32_field(&mut self, id: i16, v: i32) {
        self.field(id, 5);
        self.varint(((v << 1) ^ (v >> 31)) as u32 as u64);
    }
    fn i64_field(&mut self, id: i16, v: i64) {
        self.field(id, 6);
        self.varint(((v << 1) ^ (v >> 63)) as u64);
    }
    fn binary_field(&mut self, id: i16, data: &[u8]) {
        self.field(id, 8);
        self.varint(data.len() as u64);
        self.out.extend_from_slice(data);
    }
    fn string_field(&mut self, id: i16, s: &str) {
        self.binary_field(id, s.as_bytes());
    }
    fn list_header(&mut self, size: usize, elem_ty: u8) {
        if size < 15 {
            self.out.push(((size as u8) << 4) | elem_ty);
        } else {
            self.out.push(0xf0 | elem_ty);
            self.varint(size as u64);
        }
    }
}

const T_STRUCT: u8 = 12;
const T_LIST: u8 = 9;
const T_BINARY: u8 = 8;
const T_I32: u8 = 5;

fn parquet_column_chunk(values: &[Vec<u8>], offset: i64) -> (Vec<u8>, i64) {
    // Page data: PLAIN BYTE_ARRAY (u32 LE length + bytes each).
    let mut page = Vec::new();
    for v in values {
        page.extend_from_slice(&(v.len() as u32).to_le_bytes());
        page.extend_from_slice(v);
    }
    // PageHeader (thrift compact): type=DATA_PAGE(0), sizes, data header.
    let mut h = ThriftCompact::new();
    h.begin_struct();
    h.i32_field(1, 0);
    h.i32_field(2, page.len() as i32);
    h.i32_field(3, page.len() as i32);
    h.field(5, T_STRUCT);
    h.begin_struct();
    h.i32_field(1, values.len() as i32);
    h.i32_field(2, 0); // PLAIN
    h.i32_field(3, 3); // def levels RLE (none: required)
    h.i32_field(4, 3); // rep levels RLE (none)
    h.end_struct();
    h.end_struct();
    let mut chunk = h.out;
    chunk.extend_from_slice(&page);
    let total = chunk.len() as i64;
    let _ = offset;
    (chunk, total)
}

pub fn write_geoparquet(features: &[Value]) -> (Vec<u8>, usize, usize) {
    let mut ids: Vec<Vec<u8>> = Vec::new();
    let mut props: Vec<Vec<u8>> = Vec::new();
    let mut geoms: Vec<Vec<u8>> = Vec::new();
    let mut geom_types: Vec<String> = Vec::new();
    let mut written_features: Vec<Value> = Vec::new();
    let mut excluded = 0usize;
    for (i, f) in features.iter().enumerate() {
        let wkb = f.get("geometry").and_then(geometry_wkb);
        match wkb {
            Some(w) => {
                let id = f
                    .get("id")
                    .map(|v| match v {
                        Value::String(s) => s.clone(),
                        other => other.to_string(),
                    })
                    .unwrap_or_else(|| format!("f{i}"));
                ids.push(id.into_bytes());
                props.push(
                    f.get("properties")
                        .cloned()
                        .unwrap_or_else(|| json!({}))
                        .to_string()
                        .into_bytes(),
                );
                if let Some(t) = f.pointer("/geometry/type").and_then(Value::as_str) {
                    if !geom_types.iter().any(|x| x == t) {
                        geom_types.push(t.to_string());
                    }
                }
                geoms.push(w);
                written_features.push(f.clone());
            }
            None => excluded += 1,
        }
    }
    let rows = ids.len();
    let columns: [(&str, &Vec<Vec<u8>>, bool); 3] = [
        ("id", &ids, true),
        ("properties", &props, true),
        ("geometry", &geoms, false),
    ];

    let mut file: Vec<u8> = b"PAR1".to_vec();
    let mut col_metas: Vec<(String, i64, i64)> = Vec::new(); // name, offset, total size
    for (name, values, _) in &columns {
        let offset = file.len() as i64;
        let (chunk, total) = parquet_column_chunk(values, offset);
        file.extend_from_slice(&chunk);
        col_metas.push((name.to_string(), offset, total));
    }

    // GeoParquet metadata. CRS omitted = OGC:CRS84 default per spec.
    let mut geo_col = json!({
        "encoding": "WKB",
        "geometry_types": geom_types,
    });
    if let Some(b) = features_bbox(&written_features) {
        geo_col["bbox"] = json!(b);
    }
    let geo_meta = json!({
        "version": "1.1.0",
        "primary_column": "geometry",
        "columns": {"geometry": geo_col}
    })
    .to_string();

    // Footer: FileMetaData.
    let mut t = ThriftCompact::new();
    t.begin_struct();
    t.i32_field(1, 1); // version
    t.field(2, T_LIST); // schema
    t.list_header(4, T_STRUCT);
    // root element
    t.begin_struct();
    t.string_field(4, "schema");
    t.i32_field(5, 3);
    t.end_struct();
    for (name, _, is_string) in &columns {
        t.begin_struct();
        t.i32_field(1, 6); // BYTE_ARRAY
        t.i32_field(3, 0); // REQUIRED
        t.string_field(4, name);
        if *is_string {
            t.i32_field(6, 0); // converted_type UTF8
            t.field(10, T_STRUCT); // logicalType
            t.begin_struct();
            t.field(1, T_STRUCT); // STRING
            t.begin_struct();
            t.end_struct();
            t.end_struct();
        }
        t.end_struct();
    }
    t.i64_field(3, rows as i64);
    t.field(4, T_LIST); // row_groups
    t.list_header(1, T_STRUCT);
    t.begin_struct();
    t.field(1, T_LIST); // columns
    t.list_header(col_metas.len(), T_STRUCT);
    for (name, offset, total) in &col_metas {
        t.begin_struct(); // ColumnChunk
        t.i64_field(2, offset + total); // file_offset
        t.field(3, T_STRUCT); // meta_data
        t.begin_struct();
        t.i32_field(1, 6); // BYTE_ARRAY
        t.field(2, T_LIST); // encodings [PLAIN, RLE]
        t.list_header(2, T_I32);
        t.varint(0); // zigzag(PLAIN=0)
        t.varint(6); // zigzag(RLE=3)
        t.field(3, T_LIST); // path_in_schema
        t.list_header(1, T_BINARY);
        t.varint(name.len() as u64);
        t.out.extend_from_slice(name.as_bytes());
        t.i32_field(4, 0); // codec UNCOMPRESSED
        t.i64_field(5, rows as i64);
        t.i64_field(6, *total);
        t.i64_field(7, *total);
        t.i64_field(9, *offset); // data_page_offset
        t.end_struct();
        t.end_struct();
    }
    let total_byte_size: i64 = col_metas.iter().map(|c| c.2).sum();
    t.i64_field(2, total_byte_size);
    t.i64_field(3, rows as i64);
    t.end_struct(); // row group
    t.field(5, T_LIST); // key_value_metadata
    t.list_header(1, T_STRUCT);
    t.begin_struct();
    t.string_field(1, "geo");
    t.string_field(2, &geo_meta);
    t.end_struct();
    t.string_field(
        6,
        "geo-formats GeoParquet 1.1.0 writer (self-tested, not certified)",
    );
    t.end_struct();

    let footer = t.out;
    file.extend_from_slice(&footer);
    file.extend_from_slice(&(footer.len() as u32).to_le_bytes());
    file.extend_from_slice(b"PAR1");
    (file, rows, excluded)
}

// --------------------------------------------------------- 3D Tiles

fn lonlat_to_ecef(lon_deg: f64, lat_deg: f64, height_m: f64) -> [f64; 3] {
    // WGS84 ellipsoid.
    let a = 6_378_137.0_f64;
    let f = 1.0 / 298.257_223_563;
    let e2 = f * (2.0 - f);
    let (lon, lat) = (lon_deg.to_radians(), lat_deg.to_radians());
    let n = a / (1.0 - e2 * lat.sin().powi(2)).sqrt();
    [
        (n + height_m) * lat.cos() * lon.cos(),
        (n + height_m) * lat.cos() * lon.sin(),
        (n * (1.0 - e2) + height_m) * lat.sin(),
    ]
}

/// 3D Tiles 1.1 tileset whose single content is a GLB point cloud.
/// Heights are ellipsoid-surface (0 m): elevation is unknown for these
/// features and is flagged cannot_judge, never invented.
pub fn tileset_json(bbox: Option<[f64; 4]>, content_uri: &str, point_count: usize) -> Value {
    let region: Value = match bbox {
        Some(b) => json!([
            b[0].to_radians(),
            b[1].to_radians(),
            b[2].to_radians(),
            b[3].to_radians(),
            0.0,
            0.0
        ]),
        None => json!([
            -std::f64::consts::PI,
            -std::f64::consts::FRAC_PI_2,
            std::f64::consts::PI,
            std::f64::consts::FRAC_PI_2,
            0.0,
            0.0
        ]),
    };
    let mut ts = json!({
        "asset": {"version": "1.1", "tilesetVersion": "geo-formats-batch1"},
        "geometricError": 1000.0,
        "root": {
            "boundingVolume": {"region": region},
            "geometricError": 0.0,
            "refine": "ADD",
            "content": {"uri": content_uri}
        },
        "x-point-count": point_count,
        "x-height-status": "cannot_judge",
        "x-note_en": "Points lie on the WGS84 ellipsoid surface (height 0); feature elevation is unknown and not invented. Self-tested only, no 3D Tiles certification claimed.",
        "x-note_zh": "點位於 WGS84 橢球面（高程 0）；圖徵實際高程未知、標示 cannot_judge，不捏造。僅本機自測，不宣稱 3D Tiles 認證。",
        "x-certification": "not_certified",
        "conformance_claimed": false,
    });
    if bbox.is_none() {
        ts["x-region-status"] = json!("cannot_judge");
    }
    ts
}

/// GLB (glTF 2.0 binary) POINTS primitive from point features.
/// Returns None when there are no point positions.
pub fn glb_points(features: &[Value]) -> Option<Vec<u8>> {
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut ids: Vec<String> = Vec::new();
    for f in features {
        let Some(geom) = f.get("geometry") else {
            continue;
        };
        let Some((gtype, paths)) = geometry_paths(geom) else {
            continue;
        };
        if gtype != 1 {
            continue;
        }
        for path in &paths {
            for (lon, lat) in path {
                let e = lonlat_to_ecef(*lon, *lat, 0.0);
                positions.push([e[0] as f32, e[1] as f32, e[2] as f32]);
                ids.push(
                    f.get("id")
                        .map(|v| match v {
                            Value::String(s) => s.clone(),
                            other => other.to_string(),
                        })
                        .unwrap_or_default(),
                );
            }
        }
    }
    if positions.is_empty() {
        return None;
    }
    let mut bin: Vec<u8> = Vec::new();
    let (mut min, mut max) = ([f32::MAX; 3], [f32::MIN; 3]);
    for p in &positions {
        for i in 0..3 {
            min[i] = min[i].min(p[i]);
            max[i] = max[i].max(p[i]);
            bin.extend_from_slice(&p[i].to_le_bytes());
        }
    }
    let gltf = json!({
        "asset": {"version": "2.0", "generator": "geo-formats (self-tested, not certified)"},
        "scene": 0,
        "scenes": [{"nodes": [0]}],
        "nodes": [{"mesh": 0, "name": "points", "extras": {"feature_ids": ids,
            "height_status": "cannot_judge (ellipsoid surface, elevation unknown)"}}],
        "meshes": [{"primitives": [{"attributes": {"POSITION": 0}, "mode": 0}]}],
        "accessors": [{"bufferView": 0, "componentType": 5126, "count": positions.len(),
                       "type": "VEC3", "min": min, "max": max}],
        "bufferViews": [{"buffer": 0, "byteOffset": 0, "byteLength": bin.len(), "target": 34962}],
        "buffers": [{"byteLength": bin.len()}]
    });
    let mut json_chunk = gltf.to_string().into_bytes();
    json_chunk.resize(json_chunk.len() + (4 - json_chunk.len() % 4) % 4, b' ');
    let mut bin_chunk = bin;
    bin_chunk.resize(bin_chunk.len() + (4 - bin_chunk.len() % 4) % 4, 0);
    let total = 12 + 8 + json_chunk.len() + 8 + bin_chunk.len();
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(b"glTF");
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&(total as u32).to_le_bytes());
    out.extend_from_slice(&(json_chunk.len() as u32).to_le_bytes());
    out.extend_from_slice(b"JSON");
    out.extend_from_slice(&json_chunk);
    out.extend_from_slice(&(bin_chunk.len() as u32).to_le_bytes());
    out.extend_from_slice(b"BIN\0");
    out.extend_from_slice(&bin_chunk);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn demo_features() -> Vec<Value> {
        vec![
            json!({"type":"Feature","id":"demo-taipei",
                   "geometry":{"type":"Point","coordinates":[121.5654,25.0330]},
                   "properties":{"name_en":"Demo Taipei","demo":true}}),
            json!({"type":"Feature","id":"demo-unknown","geometry":null,
                   "properties":{"name_en":"Demo unknown","status":"cannot_judge"}}),
        ]
    }

    #[test]
    fn stac_unknowns_are_cannot_judge() {
        let meta = CollectionMeta::new("demo", "Demo".into(), "desc".into());
        let col = stac_collection(&meta);
        assert!(validate_stac(&col).is_empty(), "{:?}", validate_stac(&col));
        assert_eq!(col["x-license-status"], "cannot_judge");
        assert_eq!(col["x-extent-status"], "cannot_judge");
        assert_eq!(col["extent"]["spatial"]["bbox"][0][0], Value::Null);
        let cat = stac_catalog("x", "X", "d", &[meta]);
        assert!(validate_stac(&cat).is_empty());
        let item = stac_item(&demo_features()[0], "demo");
        assert!(
            validate_stac(&item).is_empty(),
            "{:?}",
            validate_stac(&item)
        );
        assert_eq!(item["properties"]["x-datetime-status"], "cannot_judge");
        assert_eq!(item["bbox"][0], 121.5654);
    }

    #[test]
    fn mercator_tile_math_taipei() {
        // Taipei at z10 is tile x=857, y=438 (XYZ).
        let bb = mercator_tile_bbox(10, 857, 438).unwrap();
        assert!(bb[0] <= 121.5654 && 121.5654 <= bb[2], "{bb:?}");
        assert!(bb[1] <= 25.0330 && 25.0330 <= bb[3], "{bb:?}");
        assert!(mercator_tile_bbox(19, 0, 0).is_none());
        assert!(mercator_tile_bbox(2, 4, 0).is_none());
    }

    #[test]
    fn mvt_encodes_point_layer() {
        let tile = encode_mvt("demo", &demo_features(), 10, 857, 438).unwrap();
        // Layer name present; unknown-geometry feature excluded.
        assert!(tile.windows(4).any(|w| w == b"demo"));
        assert!(tile.windows(10).any(|w| w == b"Demo Taipe"));
        // Empty tile still yields a valid layer message.
        let empty = encode_mvt("demo", &demo_features(), 10, 0, 0).unwrap();
        assert!(empty.windows(4).any(|w| w == b"demo"));
        assert!(encode_mvt("demo", &[], 19, 0, 0).is_none());
    }

    #[test]
    fn mvt_polygon_close_path() {
        let f = vec![json!({"type":"Feature","id":7,
            "geometry":{"type":"Polygon","coordinates":[[[121.5,25.0],[121.6,25.0],[121.6,25.1],[121.5,25.0]]]},
            "properties":{"n":1}})];
        let tile = encode_mvt("poly", &f, 10, 857, 438).unwrap();
        assert!(tile.len() > 20);
    }

    #[test]
    fn wkb_point_layout() {
        let w = geometry_wkb(&json!({"type":"Point","coordinates":[121.5654,25.0330]})).unwrap();
        assert_eq!(w.len(), 21);
        assert_eq!(w[0], 1);
        assert_eq!(u32::from_le_bytes(w[1..5].try_into().unwrap()), 1);
        assert_eq!(f64::from_le_bytes(w[5..13].try_into().unwrap()), 121.5654);
        assert!(geometry_wkb(&Value::Null).is_none());
    }

    #[test]
    fn geoparquet_structure_and_geo_metadata() {
        let (bytes, written, excluded) = write_geoparquet(&demo_features());
        assert_eq!((written, excluded), (1, 1));
        assert_eq!(&bytes[0..4], b"PAR1");
        assert_eq!(&bytes[bytes.len() - 4..], b"PAR1");
        let footer_len =
            u32::from_le_bytes(bytes[bytes.len() - 8..bytes.len() - 4].try_into().unwrap())
                as usize;
        assert!(footer_len > 0 && footer_len < bytes.len());
        let text = String::from_utf8_lossy(&bytes);
        assert!(
            text.contains("\"primary_column\":\"geometry\""),
            "geo metadata missing"
        );
        assert!(text.contains("\"version\":\"1.1.0\""));
        assert!(text.contains("demo-taipei"));
    }

    #[test]
    fn tileset_and_glb_points() {
        let ts = tileset_json(Some([121.0, 24.0, 122.0, 25.5]), "points.glb", 1);
        assert_eq!(ts["asset"]["version"], "1.1");
        let region = ts["root"]["boundingVolume"]["region"].as_array().unwrap();
        assert!((region[0].as_f64().unwrap() - 121.0_f64.to_radians()).abs() < 1e-12);
        assert_eq!(ts["x-height-status"], "cannot_judge");
        let glb = glb_points(&demo_features()).unwrap();
        assert_eq!(&glb[0..4], b"glTF");
        assert_eq!(
            u32::from_le_bytes(glb[8..12].try_into().unwrap()) as usize,
            glb.len()
        );
        assert!(glb_points(&[demo_features()[1].clone()]).is_none());
    }
}
