# API

Base URL (default): `http://127.0.0.1:8939`

| Method | Path | Description |
|---|---|---|
| GET | `/` | Bilingual UI skeleton (zh-TW / English toggle) |
| GET | `/healthz` | Health check JSON |
| GET | `/api/health` | Alias of `/healthz` |
| GET | `/api/info` | Static service info (bilingual description, endpoints) |

`GET /healthz` response:
```json
{
  "status": "ok",
  "service": "taiwan-visitor-portal",
  "version": "1.0.0",
  "uptime_secs": 42,
  "idle_secs": 3,
  "now_epoch": 1798000000
}
```
`status: "ok"` means only that this process is serving. Derived services
must not report upstream/data health as ok when data could not be read —
use an explicit "unknown / cannot determine" state (無法判讀 ≠ 安全).

Environment: `BIND_ADDR` > `PORT` > `127.0.0.1:8939`; `IDLE_TIMEOUT_SECS`
default `600`, `0` disables idle exit. See `examples/curl.sh`.

## 繁體中文
預設位址 `http://127.0.0.1:8939`。`/healthz` 的 `ok` 只代表程序本身在服務；
衍生服務讀不到資料時不可回報健康，須明示「無法判讀」。環境變數優先序
`BIND_ADDR` > `PORT` > 預設；`IDLE_TIMEOUT_SECS` 預設 600、`0` 停用。


## Portal API
- GET /api/catalog?q=&category=
- GET /api/catalog/{id} (similar)
- GET /api/checklist/{id}
- GET /api/security
- GET /api/gis/categories
- GET /api/gis/places?category=&bbox=s,w,n,e&limit=&format=geojson (OpenStreetMap/ODbL; see docs/GIS-MAP.md)
No POST application endpoint by design.
