# Observability, benchmarks & fuzzing / 可觀測性、效能與模糊測試

## OpenTelemetry (optional, default off / 可選、預設關閉)

```sh
cargo build --release --features otel          # opt-in build
OTEL_TRACES_EXPORTER=console ./target/release/<binary>   # spans to stdout
OTEL_SERVICE_NAME=my-service ...               # optional override
```

- Default builds link no OpenTelemetry dependency; `src/telemetry.rs`
  compiles to a no-op and behaviour is unchanged.
- With `otel`, a `tracing` subscriber is bridged to an OpenTelemetry
  SDK tracer provider. Spans export only with
  `OTEL_TRACES_EXPORTER=console` (stdout, local debugging); otherwise
  they are recorded and dropped. Nothing is sent to a network
  endpoint by this code; wiring an OTLP collector (endpoint,
  credentials, sampling) is deployer policy.
- 預設不連結 OpenTelemetry、行為不變；啟用後也只有設定
  `OTEL_TRACES_EXPORTER=console` 才輸出至 stdout，不自行外送資料。

## Benchmarks (lightweight / 輕量)

```sh
just bench            # = cargo run --release --example bench
BENCH_ITERS=2000 just bench
```

Std-only timing harness in `examples/bench.rs` (no criterion
dependency, nothing added to the release binary). It reports
ns/op for the hot pure functions; treat numbers as local,
machine-dependent smoke signals, not published performance claims.
若未來需要統計嚴謹的迴歸追蹤，再評估 criterion。

## Property / fuzz testing

```sh
just fuzz-test        # = cargo test --test property (proptest)
PROPTEST_CASES=1024 cargo test --test property
```

`tests/property.rs` uses proptest (dev-dependency only) over the
pure input parsers/transforms: generated inputs must never panic,
and round-trip / range invariants must hold. See `fuzz/README.md`
for the cargo-fuzz (nightly + libFuzzer) upgrade path; it is not
required for the stable toolchain used here.

## Documentation site / 文件站

```sh
just docs             # = mdbook build   (requires mdbook)
just docs-serve       # local preview
```

mdBook source lives in `docs/src/` (`book.toml` at repo root);
output goes to `docs/book/` (git-ignored). The existing reference
docs in `docs/*.md` remain the detailed source of truth.
