#!/usr/bin/env python3
"""Offline tests for telegram/bot.py (no network, no real token)."""
import os
import sys

sys.path.insert(0, os.path.dirname(__file__))
import bot


def main():
    assert bot.should_notify(None, "ok") is False       # baseline, no spam
    assert bot.should_notify("ok", "ok") is False       # unchanged
    assert bot.should_notify("ok", "unknown") is True   # change notifies
    assert bot.should_notify("unknown", "ok") is True
    assert "ok -> unknown" in bot.format_message("svc", "ok", "unknown")
    # Unreachable service is unknown, never ok.
    assert bot.fetch_status("http://127.0.0.1:1", timeout=1) == "unknown"
    print("telegram example tests: ok")


if __name__ == "__main__":
    main()
