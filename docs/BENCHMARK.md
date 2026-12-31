# Benchmark / 效能實測

Measured 2026-12-31 (Asia/Taipei) on the maintainer's Omarchy desktop
(Lenovo T14s, i7-10810U, 31 GB RAM), sequential low-parallel runs,
CPU package temperature 82°C at start (other load) falling to 62°C,
below the 90°C limit. Warm service only; cold-start/socket-activation
latency was not measured and is cannot_judge. Localhost numbers do
not represent network, upstream-API, or AI-inference latency.

| Metric | Result |
|---|---|
| Binary size | 2.75 MB |
| Homepage (warm, localhost, 7 sequential curl) median / min / max | 0.4 / 0.4 / 0.6 ms, HTTP 200 x7 |
| Homepage size | 163153 bytes |
| Resident memory (VmRSS of listening process) | 6.0 MB |

Method: `curl` timing of `GET /` x7 sequentially (median reported),
release binary file size, `/proc/<pid>/status` VmRSS. Re-run locally
before citing; numbers vary by machine and load. 實測日期與方法如上，
本機暖機數字不代表網路或上游 API 延遲，未測項目標 cannot_judge。
