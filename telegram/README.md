# Telegram example (not pre-connected)

Creator: HHHuang. MIT. Token from environment only; never commit it.

```bash
export TELEGRAM_BOT_TOKEN=...   # your own bot token
export TELEGRAM_ALLOWED_CHAT_IDS=123456
python3 telegram/bot.py --dry-run   # test against local API, no Telegram
python3 telegram/bot.py
```

Commands: `/water [category]`, `/sources`, `/id`. Cannot-judge categories
are reported as unknown, never as safe/normal/compliant.
