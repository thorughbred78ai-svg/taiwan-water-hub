# Changelog

All notable changes to taiwan-water-hub are documented here.
Format: Keep a Changelog; versioning: SemVer.

## [Unreleased]
- docs: flagship strengthening — static hosted demo link, expanded ja/ko/fr/de README summaries, demo guide update (no behaviour change).

- Homepage entry card for recently added API features (synthetic editable example, bilingual, cannot_judge labelled).
- Simplified SPI/SPEI/SGI/SSFI standardized drought indices endpoint.
- hh-spec-v2 unified-spec migration (docs/CI/checker; no behaviour change).

## Unreleased

## [1.9.1](https://github.com/thorughbred78ai-svg/taiwan-water-hub/releases/tag/v1.9.1) - 2027-01-02

### Added

- Docker one-command install, GHCR workflow on tag

### Other

- add Zenodo DOI badge and citation
- disaster resilience and civic-tech theme
- allow manual Docker publish
- hh-vpn-v1: VPN/private-network access rules in hh-spec-v5 (WireGuard mesh/Tailscale, tailnet ACL least privilege, no public exposure, VPN != authorization). 2026-12-31.
- hh-spec-v5 (hh-pii-v1): personal-data protection checklist, `scripts/check_pii.py` DLP scanner, checker `pii:*` + verify pii-scan gate; zero-trust API / rate-limit / cumulative-anomaly guidance. 2026-12-31 fleet revamp.
- docs: dated local benchmark (docs/BENCHMARK.md, 2026-12-31 warm localhost; no behaviour change).

- Six-language UI fix (hh-i18n-v2): unified zh-TW/en/ja/ko/fr/de switcher translating visible UI text; untranslated proper nouns/upstream data may remain original or English, cannot_judge never means safe.

- docs: demo/screenshot/docs entry strengthening (DEMO guide, refreshed screenshot).
- hh-spec-v3: verification gate script, AI default qwen3.5:0.8b think:false, low-cost analysis/visual rules.
- hh-spec-v4: /api/source-catalog (tw-source-catalog/1) + /api/coverage/taiwan (22-county real point counts, zero=cannot_judge).

- docs: strengths check (performance/security/offline/evidence)
