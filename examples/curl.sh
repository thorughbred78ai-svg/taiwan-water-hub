#!/usr/bin/env bash
set -euo pipefail
BASE="${BASE:-http://127.0.0.1:8936}"
curl -s "$BASE/api/health"; echo
curl -s "$BASE/api/collector"; echo
curl -s "$BASE/api/sources"; echo
curl -s "$BASE/api/points?category=all&limit=15"; echo
curl -s "$BASE/api/points?category=tap_plant&limit=5"; echo
curl -s "$BASE/api/stats"; echo
curl -s "$BASE/api/indicators"; echo
curl -s "$BASE/api/wra-water?reservoir=shihmen&metric=level&county=68"; echo
curl -s "$BASE/api/live-cameras"; echo
