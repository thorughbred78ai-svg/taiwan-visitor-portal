# Privacy / 隱私

- The skeleton collects nothing: no telemetry, no analytics, no cookies,
  no accounts, no persistence, no third-party requests. The only stored
  value is the UI language preference in the browser's `localStorage`.
- Logs go to stderr (listen address, shutdown reason). Request contents,
  keys, and tokens are never logged.
- Derived services must update this file when they add data sources:
  name each upstream, what is fetched, what is cached locally, and for
  how long. Keys stay in environment files (mode 600), never in the repo,
  never sent anywhere except their official endpoint.

## 繁體中文
- 骨架不蒐集任何資料：無遙測、無分析、無 cookie、無帳號、無持久化、無第三方請求；
  唯一儲存的是瀏覽器 `localStorage` 的介面語言偏好。
- Log 只寫 stderr（監聽位址、關閉原因），不記錄請求內容、金鑰或 token。
- 衍生服務新增資料來源時必須更新本檔：列明上游、抓取內容、本機快取與保留時間；
  金鑰只放環境檔（mode 600），只送往其官方端點。

## Personal data protection (hh-pii-v1, hh-spec-v5)
- Collect nothing by default; keep the data inventory in this file current (fields/purpose/source/retention/deletion; unknown retention = `cannot_judge`, never assumed safe). Follow `docs/PERSONAL-DATA-PROTECTION.md`: zero-trust API (authn + object-level authz per request, deny by default, fail closed 503 `cannot_judge` when keys unconfigured, bind 127.0.0.1 default), rate limit + cumulative anomaly detection against low-and-slow scraping, bulk-export caps and kill switch, DLP scan/redact before logs/AI prompts/exports/errors/commits (`scripts/check_pii.py`, values never printed), mask personal data in UI/logs, keys in env files mode 600, confidential/personal/unknown never to cloud AI. One clean scan never proves safe.
- 預設不蒐集個資；資料清冊（欄位／目的／來源／保留／刪除）須保持最新，未知保留期 = `cannot_judge`。依 `docs/PERSONAL-DATA-PROTECTION.md` 執行 API 零信任、限流與累積量異常偵測、出口 DLP 掃描遮蔽；機密／個資／未知永不送雲端 AI；單一掃描乾淨不代表安全。
