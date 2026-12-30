# Operations / 營運

- Run: `cargo run --release` (binds `127.0.0.1:8936`), or the
  systemd unit in `systemd/` with socket activation.
- OpenTelemetry is an opt-in Cargo feature (`otel`, default off);
  spans export only with `OTEL_TRACES_EXPORTER=console`. See
  `docs/OBSERVABILITY.md`.
- Benchmarks: `just bench` (lightweight std harness).
- Property/fuzz tests: `just fuzz-test` (proptest).
- Audit: `just audit` (RustSec `cargo audit`).
- Docs site: `just docs` (mdBook; output `docs/book/`, git-ignored).
