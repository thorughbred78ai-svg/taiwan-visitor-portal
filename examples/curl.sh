#!/usr/bin/env bash
# Smoke-test a running instance. / 測試已運行的服務。
set -euo pipefail
BASE="${SERVICE_BASE_URL:-http://127.0.0.1:8939}"
curl -fsS "$BASE/healthz"; echo
curl -fsS "$BASE/api/info"; echo
curl -fsS "$BASE/" | head -5
