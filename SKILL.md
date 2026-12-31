# SKILL — taiwan-visitor-portal

For AI agents working with this template or a service derived from it.

## What this is
Shared Rust service template: `crates/service-core` (bind config, idle
tracking, health payload, bilingual helpers) + axum skeleton with
systemd socket activation, 600s idle exit, mimalloc, bilingual UI.

## Use it
- Run: `cargo run --release` → `http://127.0.0.1:8939` (`/healthz`, `/api/info`).
- Config: `BIND_ADDR` > `PORT` > `127.0.0.1:8939`; `IDLE_TIMEOUT_SECS=600` default, `0` = never.
- New service: copy repo, rename package/`SERVICE`/`DEFAULT_PORT`/systemd units,
  add routes + data source, keep service-core unchanged where possible.

## Rules (do not break)
1. Every user-visible string in zh-TW **and** English, data-driven lists included.
2. Unreadable data = "cannot determine" (無法判讀), never "safe/good/ok".
3. No secrets/personal data/header logos in the repo; keys via env files (mode 600).
   Secret-scan full history before first push. Creator: HHHuang, MIT.
4. Bind/runtime errors exit gracefully with a message — never panic
   (release `panic=abort` → SIGABRT coredump). Don't test-launch a binary
   whose systemd `.socket` already holds the port; curl the running service.
5. Default bind stays loopback; widening is an explicit operator decision.
6. `cargo test --locked`, `cargo fmt --check`, clippy `-D warnings` before push.
