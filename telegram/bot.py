#!/usr/bin/env python3
"""Telegram example for taiwan-water-hub (not pre-connected).

Creator: HHHuang. License: MIT. Token from environment only.
Commands: /water [category] /sources /id
Cannot-judge is reported as unknown, never as safe/normal/compliant.
"""
import json, os, sys, urllib.request

BASE = os.environ.get("WATER_HUB_BASE", "http://127.0.0.1:8936")

def fetch(path):
    with urllib.request.urlopen(BASE + path, timeout=30) as r:
        return json.loads(r.read().decode("utf-8"))

def format_sources(data):
    lines = []
    for s in data.get("sources", []):
        lines.append(f"{s['name_zh']} {s['name_en']}: {s['status']} ({s['count']}) {s['official_url']}")
    return "\n".join(lines) or "no data / 無資料 (cannot judge)"

def format_points(data, limit=10):
    rows = data.get("points", [])[:limit]
    if not rows:
        return "no points / 無點位 (cannot judge, not safe)"
    return "\n".join(
        f"{p['name']} {p['county']}{p['district']} "
        f"{p['value'] if p['value'] is not None else '無法判讀'} {p['unit']}"
        for p in rows)

def main():
    if "--dry-run" in sys.argv:
        print(format_sources(fetch("/api/sources")))
        print(format_points(fetch("/api/points?category=reservoir&limit=5")))
        return
    token = os.environ.get("TELEGRAM_BOT_TOKEN", "")
    if not token:
        print("TELEGRAM_BOT_TOKEN not set; use --dry-run", file=sys.stderr)
        raise SystemExit(1)
    allowed = {x.strip() for x in os.environ.get("TELEGRAM_ALLOWED_CHAT_IDS", "").split(",") if x.strip()}
    offset = 0
    while True:
        url = f"https://api.telegram.org/bot{token}/getUpdates?timeout=30&offset={offset}"
        with urllib.request.urlopen(url, timeout=40) as r:
            updates = json.loads(r.read().decode("utf-8")).get("result", [])
        for u in updates:
            offset = u["update_id"] + 1
            msg = u.get("message") or {}
            chat = str((msg.get("chat") or {}).get("id", ""))
            text = (msg.get("text") or "").strip()
            if text.startswith("/id"):
                reply = f"chat id: {chat}"
            elif allowed and chat not in allowed:
                reply = "unauthorized"
            elif text.startswith("/sources"):
                reply = format_sources(fetch("/api/sources"))
            elif text.startswith("/water"):
                parts = text.split()
                cat = parts[1] if len(parts) > 1 else "reservoir"
                reply = format_points(fetch(f"/api/points?category={cat}&limit=10"))
            else:
                reply = "/water [category] /sources /id"
            body = json.dumps({"chat_id": chat, "text": reply}).encode()
            req = urllib.request.Request(
                f"https://api.telegram.org/bot{token}/sendMessage",
                data=body, headers={"Content-Type": "application/json"})
            urllib.request.urlopen(req, timeout=30).read()

if __name__ == "__main__":
    main()
