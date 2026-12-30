# Fuzzing / 模糊測試

Current setup (stable toolchain): proptest property tests in
`tests/property.rs`, run with `just fuzz-test`. Generated inputs
cover the pure parsers/transforms; invariants: never panic,
round-trip accuracy, output ranges, `cannot_judge` on
missing/invalid input (never a guessed default).

Upgrade path (not yet adopted): cargo-fuzz targets under
`fuzz/fuzz_targets/` need a nightly toolchain + libFuzzer, which
this project does not require today. If adopted, seed the targets
from the same entry points exercised by `tests/property.rs` and
keep the proptest suite as the stable-toolchain gate.

目前以 proptest（stable）為準；cargo-fuzz 需 nightly，尚未採用，
升級時沿用相同入口函數即可。
