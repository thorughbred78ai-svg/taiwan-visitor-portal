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
