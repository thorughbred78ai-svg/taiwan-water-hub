# Benchmarks / 效能量測

Lightweight std-only harness: `examples/bench.rs`
(`just bench`, `BENCH_ITERS` to scale). No criterion dependency,
so release binaries and `cargo audit` surface stay unchanged.
Numbers are local smoke signals on the machine that ran them,
not cross-machine performance claims. Criterion remains an
option if statistical regression tracking is ever needed.

輕量 std 量測，不加 criterion 相依；數字僅供本機參考。
