# Audit / 依賴稽核

- `cargo audit` runs in CI on push/PR and weekly (`.github/workflows/audit.yml`,
  rustsec/audit-check). A known-vulnerable dependency fails the workflow.
- Dependabot proposes weekly cargo + GitHub Actions updates
  (`.github/dependabot.yml`); review, let CI pass, merge.
- Local check: `cargo install cargo-audit && cargo audit`.

## 繁體中文
CI 在 push/PR 與每週跑 `cargo audit`，已知漏洞依賴會讓 workflow 失敗；
Dependabot 每週提出 cargo 與 GitHub Actions 更新，經 CI 通過後合併。
本機檢查：`cargo install cargo-audit && cargo audit`。
