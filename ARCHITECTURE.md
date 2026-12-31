# Architecture — taiwan-visitor-portal

Single-binary Rust (axum) service, socket activation, mimalloc,
127.0.0.1 bind, graceful bind exit (BIND_ADDR > PORT > default).
Shared crates via taiwan-shared-crates (service-core, ai-router,
ai-guardrails, geo-formats...). UI: src/index.html, hh-spec-v1 markers
(hh-theme-v1/hh-i18n-v1/hh-ai-v1), no CDN. AI: /api/ai/status|start|stop
gate only, shared Ollama untouched. Evidence: /api/evidence.
Creator: HHHuang. License: MIT.
