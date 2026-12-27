#!/usr/bin/env bash
set -euo pipefail
BASE="${BASE:-http://127.0.0.1:8936}"
curl -s "$BASE/api/health"; echo
curl -s "$BASE/api/sources"; echo
curl -s "$BASE/api/points?category=reservoir&limit=5"; echo
curl -s "$BASE/api/stats"; echo
curl -s "$BASE/api/points?category=sewer&county=桃園市&limit=5"; echo
curl -s "$BASE/api/sewer"; echo
