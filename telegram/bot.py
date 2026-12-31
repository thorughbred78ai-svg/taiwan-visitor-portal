#!/usr/bin/env python3
"""Telegram health-change notifier example (stdlib only).

Polls the local service /healthz and sends a Telegram message only when
the status changes. Token/chat id come from the environment only.
Creator: HHHuang. License: MIT.
"""
import json
import os
import sys
import urllib.request

BASE_URL = os.environ.get("SERVICE_BASE_URL", "http://127.0.0.1:8939")


def fetch_status(base_url=BASE_URL, timeout=5):
    """Return health status string, or 'unknown' when unreadable.

    Unreadable is never reported as ok (無法判讀 != 安全).
    """
    try:
        with urllib.request.urlopen(base_url + "/healthz", timeout=timeout) as r:
            data = json.load(r)
        status = data.get("status")
        return status if isinstance(status, str) and status else "unknown"
    except Exception:
        return "unknown"


def should_notify(previous, current):
    """Notify only on change; first observation establishes the baseline."""
    return previous is not None and previous != current


def format_message(service, previous, current):
    return f"[{service}] health: {previous} -> {current}"


def send_telegram(token, chat_id, text, timeout=10):
    body = json.dumps({"chat_id": chat_id, "text": text}).encode()
    req = urllib.request.Request(
        f"https://api.telegram.org/bot{token}/sendMessage",
        data=body,
        headers={"Content-Type": "application/json"},
    )
    with urllib.request.urlopen(req, timeout=timeout) as r:
        return json.load(r).get("ok") is True


def main():
    token = os.environ.get("TELEGRAM_BOT_TOKEN", "")
    chat_id = os.environ.get("TELEGRAM_CHAT_ID", "")
    if not token or not chat_id:
        print("TELEGRAM_BOT_TOKEN / TELEGRAM_CHAT_ID not set; example only, not sending.",
              file=sys.stderr)
        print("current status:", fetch_status())
        return 0
    state_path = os.path.join(os.path.dirname(__file__), ".state.json")
    previous = None
    try:
        with open(state_path) as fh:
            previous = json.load(fh).get("status")
    except Exception:
        pass
    current = fetch_status()
    if should_notify(previous, current):
        send_telegram(token, chat_id,
                      format_message("taiwan-visitor-portal", previous, current))
    with open(state_path, "w") as fh:
        json.dump({"status": current}, fh)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
