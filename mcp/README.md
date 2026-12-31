# MCP example / MCP 範例

This template does not ship an MCP server; it documents how derived
services expose one, following the series convention (see
[taiwan-gov-data-mcp](https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp)
for a full Rust stdio MCP server).

Pattern: a thin stdio MCP wrapper whose tools call the local HTTP API,
so the service stays the single source of truth.

```json
{
  "mcpServers": {
    "taiwan-visitor-portal": {
      "command": "your-mcp-wrapper",
      "env": { "SERVICE_BASE_URL": "http://127.0.0.1:8939" }
    }
  }
}
```

Suggested tools for a derived service:
- `health` → `GET /healthz`
- `info` → `GET /api/info`
- one read-only tool per public API endpoint; no write tools by default;
  never pass keys through MCP arguments — the service reads its own env file.

## 繁體中文
本模板不內建 MCP server；此處記錄衍生服務的慣例：薄 stdio MCP 包裝層呼叫本機
HTTP API，服務本身是唯一真相來源。工具預設唯讀；金鑰由服務自己的環境檔讀取，
不經 MCP 參數傳遞。完整範例見 taiwan-gov-data-mcp。
