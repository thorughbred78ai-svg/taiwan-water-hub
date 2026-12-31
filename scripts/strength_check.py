#!/usr/bin/env python3
"""Low-cost local strength check: files, binary size, CDN markers. No network."""
import pathlib, sys
root=pathlib.Path(__file__).resolve().parent.parent
checks={}
for name in ["README.md","SECURITY.md","docs/DEMO.md","docs/STRENGTHS.md"]:
    checks[name]=(root/name).exists()
bins=list((root/"target/release").glob("*")) if (root/"target/release").exists() else []
bins=[b for b in bins if b.is_file() and b.suffix not in {".d",".rlib"}]
checks["release_binary_bytes"]=max((b.stat().st_size for b in bins),default=0)
html=" ".join(p.read_text(errors="ignore") for p in root.glob("src/*.html"))
checks["cdn_marker"]=any(x in html for x in ["cdn.jsdelivr","unpkg.com","cdnjs.cloudflare"])
print(checks)
print("WARN cdn_marker" if checks["cdn_marker"] else "OK no cdn")
sys.exit(0 if all(v for k,v in checks.items() if k not in {"cdn_marker","release_binary_bytes"}) else 1)
