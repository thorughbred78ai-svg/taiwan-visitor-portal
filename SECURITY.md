# Security Policy / 資安政策

## Reporting / 回報
Report vulnerabilities via GitHub Security Advisories on this repository.
Do not open a public issue with exploit details before a fix is available.
請透過本 repo 的 GitHub Security Advisories 回報漏洞；修復前勿公開揭露利用細節。

## Rules this template enforces / 本模板規範
- No secrets in the repo, ever. API keys and bot tokens come from environment
  files outside the repo (mode 600, e.g. `~/.config/taiwan-open/<service>.env`)
  loaded via systemd `EnvironmentFile`. `.env.example` holds names only.
  金鑰與 token 只放 repo 外的環境檔（mode 600），repo 內只有變數名範例。
- Default bind is loopback (`127.0.0.1`). Exposing beyond localhost is an
  explicit operator decision (`BIND_ADDR`), and then a reverse proxy with
  TLS + auth is the operator's responsibility — the skeleton has no auth.
  預設只綁 loopback；對外暴露是維運者的明確決定，需自行加反向代理 TLS 與驗證。
- No telemetry, no analytics, no third-party calls in the skeleton.
  骨架無遙測、無分析、無第三方呼叫。
- Dependencies: Dependabot weekly (cargo + GitHub Actions), `cargo audit`
  in CI (`.github/workflows/audit.yml`), builds use `--locked`.
  依賴由 Dependabot 每週更新、CI 跑 cargo audit、建置用 --locked。
- Before first publish of a derived service: secret-scan the full history,
  confirm no personal data, no header logos, creator credited as HHHuang.
  衍生服務首次公開前：全歷史 secret scan、確認無個資、無 header logo、署名 HHHuang。


## Portal security
No personal data/credential collection, no agency submission, official .gov.tw links only, localStorage-only tracker. Report issues privately; never send credentials or ID numbers.
