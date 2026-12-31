# Strengths / 優勢強化

- Performance / 效能: Rust + mimalloc, socket activation where applicable; run `python3 scripts/strength_check.py` for binary size and local checks. Dated local benchmark: [BENCHMARK.md](BENCHMARK.md) (2026-12-31, warm localhost; cold-start cannot_judge).
- Security / 資安: RustSec (`cargo audit`), secret scan before push, localhost default, cannot_judge instead of fake safe.
- Offline / 離線: local execution and bundled UI; upstream data gaps are labelled cannot_judge.
- Evidence / 證據: source, licence, freshness and limitations must accompany results; unknown is never presented as safe.
