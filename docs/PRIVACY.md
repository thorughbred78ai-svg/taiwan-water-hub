# Privacy

No accounts, no tracking, no personal data stored or returned.
Water-rights records are aggregated by county before display; holder
names are never parsed into output. Optional Telegram example reads its
token from the environment only. Logs contain no keys.

Upstream keyless fetches (server-side, cached 600s): opendata.wra.gov.tw,
maps.wra.gov.tw, iot.wra.gov.tw, sta.colife.org.tw, scloud.nlma.gov.tw,
www.water.gov.tw. No user data is sent upstream beyond generic
dataset requests.

上游免金鑰抓取（伺服器端、快取 600 秒）如上；不傳送使用者資料。

## Personal data protection (hh-pii-v1, hh-spec-v5)
- Collect nothing by default; keep the data inventory in this file current (fields/purpose/source/retention/deletion; unknown retention = `cannot_judge`, never assumed safe). Follow `docs/PERSONAL-DATA-PROTECTION.md`: zero-trust API (authn + object-level authz per request, deny by default, fail closed 503 `cannot_judge` when keys unconfigured, bind 127.0.0.1 default), rate limit + cumulative anomaly detection against low-and-slow scraping, bulk-export caps and kill switch, DLP scan/redact before logs/AI prompts/exports/errors/commits (`scripts/check_pii.py`, values never printed), mask personal data in UI/logs, keys in env files mode 600, confidential/personal/unknown never to cloud AI. One clean scan never proves safe.
- 預設不蒐集個資；資料清冊（欄位／目的／來源／保留／刪除）須保持最新，未知保留期 = `cannot_judge`。依 `docs/PERSONAL-DATA-PROTECTION.md` 執行 API 零信任、限流與累積量異常偵測、出口 DLP 掃描遮蔽；機密／個資／未知永不送雲端 AI；單一掃描乾淨不代表安全。
