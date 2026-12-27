# Audit

CI runs `cargo test`, typos/taplo lint and a scheduled cargo-audit
workflow (.github/workflows/audit.yml). Run locally: `just audit`,
`just lint`, `just test`. Secret scan before release: grep for tokens /
keys; this repo contains none.
