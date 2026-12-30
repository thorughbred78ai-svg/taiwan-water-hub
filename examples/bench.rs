//! Lightweight benchmark harness (std only, no criterion).
//! Run: cargo run --release --example bench
use std::collections::HashMap;
use std::hint::black_box;
use std::time::Instant;

fn bench(name: &str, iters: u32, mut f: impl FnMut()) {
    f();
    let t = Instant::now();
    for _ in 0..iters {
        f();
    }
    let ns = t.elapsed().as_nanos() as f64 / iters as f64;
    println!("{name:<42} {ns:>12.1} ns/op  ({iters} iters)");
}

fn main() {
    let iters: u32 = std::env::var("BENCH_ITERS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(200);
    let q: HashMap<String, String> = [
        ("initial_storage_pct", "50"),
        ("daily_inflow_pct", "0.5"),
        ("daily_outflow_pct", "2"),
        ("days", "365"),
        ("rainfall_mm_per_day", "10"),
        ("rainfall_to_storage_pct_per_mm", "0.1"),
    ]
    .iter()
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .collect();
    bench("scenario::simulate 365 days", iters * 10, || {
        black_box(taiwan_water_hub::scenario::simulate(black_box(&q))["status"].clone());
    });
    let empty: HashMap<String, String> = HashMap::new();
    bench("scenario::simulate cannot_judge path", iters * 100, || {
        black_box(taiwan_water_hub::scenario::simulate(black_box(&empty))["status"].clone());
    });
}
