# Telegram example (not pre-connected)

Creator: HHHuang. MIT. Token from environment only; never commit it.

```bash
export TELEGRAM_BOT_TOKEN=...   # your own bot token
export TELEGRAM_ALLOWED_CHAT_IDS=123456
python3 telegram/bot.py --dry-run   # test against local API, no Telegram
python3 telegram/bot.py
```

Commands: `/water [category]`, `/sources`, `/id`. Categories include
the water-use group: industrial_water, domestic_water, tap_water,
desalination_plant, river_flow, tap_plant (fifteen in total).
Cannot-judge categories are reported as unknown, never as
safe/normal/compliant.

指令同上；共十五類（含水資源利用六類）；無法判讀絕不報為安全/正常/合格。
