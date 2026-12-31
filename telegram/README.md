# Telegram example / Telegram 推播範例

`bot.py` is a minimal, dependency-free (stdlib only) example: it polls
`/healthz` and sends a Telegram message only when the status changes.
It is an example, not a connected bot — nothing runs until you configure it.

## Setup
1. Create a bot with @BotFather; keep the token out of the repo.
2. Put credentials in an env file outside the repo, mode 600:
   `~/.config/taiwan-open/telegram.env` with `TELEGRAM_BOT_TOKEN=` and
   `TELEGRAM_CHAT_ID=` (see `.env.example` for names only).
3. Run: `set -a; . ~/.config/taiwan-open/telegram.env; set +a; python3 telegram/bot.py`
4. Tests (no network, no real token): `python3 telegram/test_bot.py`

Rules: token only from the environment, never logged, never committed;
send only on change (no padding, no stale repeats).

## 繁體中文
`bot.py` 為零依賴範例：輪詢 `/healthz`，狀態改變時才推播 Telegram。
未設定前不會連線任何 bot。Token 只從 repo 外環境檔（mode 600）讀取，
不記錄、不進版控；只在變化時推播，不墊稿、不重複舊訊息。
