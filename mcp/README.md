# MCP 整合說明 / MCP Integration — storm-sewer-analyzer (SS-1DHA)

**本專案未內建 MCP server**，binary 不提供 MCP（Model Context Protocol）端點。以下為建議的 tool 映射與自行包裝 HTTP API 的範例；範例未隨專案發布、未經專案測試，採用前請自行驗證。
**This project does not ship a built-in MCP server.** Below is a suggested tool mapping and an example HTTP-to-MCP wrapper you can build yourself; the example is not shipped or tested with this project.

## 建議 tool 映射 / Suggested tool mapping

| 建議 tool | 對應 HTTP | 類型 | 說明 |
|---|---|---|---|
| `sewer_health` | `GET /api/health` | 唯讀 | 確認服務存活 |
| `sewer_get_state` | `GET /api/state` | 唯讀 | 讀取案件/斷面狀態 JSON（404 = 尚未存檔） |
| `sewer_put_state` | `PUT /api/state` | **寫入** | 覆寫全部狀態；須含 `rows` 陣列。呼叫前須使用者確認並先備份 |
| `sewer_delete_state` | `DELETE /api/state` | **寫入（破壞性）** | 清除全部狀態，無復原。呼叫前須使用者明確確認 |

注意：後端無計算 API，MCP tool 無法取得曼寧水理計算結果（計算在瀏覽器前端）；tool 僅能存取狀態。需要程式化水理計算時，請改用 taiwan-1d-hydraulics 的 `/api/section`、`/api/profile`。

## HTTP-to-MCP wrapper 範例 / Example wrapper

以 Python 官方 MCP SDK（`mcp` 套件，FastMCP）包裝本機 HTTP API 的最小範例（需自行安裝 `mcp`、`httpx`，並先啟動本服務於 `127.0.0.1:8899`）：

```python
# sewer_mcp_wrapper.py — example only, not shipped with this project
import httpx
from mcp.server.fastmcp import FastMCP

BASE = "http://127.0.0.1:8899"
mcp = FastMCP("storm-sewer-analyzer")

@mcp.tool()
def sewer_health() -> dict:
    """Check whether the local storm-sewer-analyzer service is up."""
    return httpx.get(f"{BASE}/api/health", timeout=5).json()

@mcp.tool()
def sewer_get_state() -> dict:
    """Read the saved project/section state JSON."""
    r = httpx.get(f"{BASE}/api/state", timeout=5)
    return r.json() if r.status_code == 200 else {"error": "no state"}

@mcp.tool()
def sewer_put_state(state: dict) -> dict:
    """Overwrite the whole state. WRITE: confirm with the user and back up
    the current state first. `state` must contain a `rows` array."""
    r = httpx.put(f"{BASE}/api/state", json=state, timeout=10)
    return r.json()

# sewer_delete_state intentionally omitted from this example:
# add it only behind an explicit user-confirmation step.

if __name__ == "__main__":
    mcp.run()
```

MCP client 設定範例（依各 client 格式調整）：

```json
{
  "mcpServers": {
    "storm-sewer-analyzer": {
      "command": "python3",
      "args": ["/path/to/sewer_mcp_wrapper.py"]
    }
  }
}
```

## 安全 / Safety

- Wrapper 與服務都只應在本機執行；服務無登入驗證，勿將 wrapper 或 `8899` port 對外暴露。
- 寫入 tool（put/delete）應在 client 端設為需人工核准。
- Keep both wrapper and service local-only; require human approval for write tools.
