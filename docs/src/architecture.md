# Architecture / 架構

- Single axum binary (`src/main.rs`) with a library crate exposing the pure scenario model (`src/scenario.rs`) and telemetry; live keyless sources are fetched with cache.
- Scenario simulation is a caller-parameterised what-if only — no live storage/capacity/forecast is ingested, missing parameters are `cannot_judge`.
- Bind: systemd socket activation or `127.0.0.1:8936` (`PORT`/`BIND_ADDR` override).

See `ARCHITECTURE.md` in the repository for detail.
