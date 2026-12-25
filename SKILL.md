---
name: storm-sewer-analyzer
description: 操作本機 SS-1DHA 雨水下水道水理分析服務（storm-sewer-analyzer，127.0.0.1:8899）。當使用者要啟動/檢查此工具、讀取或備份其案件與斷面狀態 JSON、或詢問其 API/MCP 整合方式時使用。水理計算在前端執行，後端僅持久化狀態，無計算 API。
---

# SS-1DHA｜雨水下水道水理分析 / Storm Sewer Hydraulic Analyzer

創作者 Creator：HHHuang，MIT 授權。依內政部國土管理署《雨水下水道設計指南》（109 年 12 月）以曼寧法計算斷面水理的設計輔助工具。
Design aid computing storm-sewer section hydraulics by Manning's method per Taiwan's *Storm Sewer Design Guidelines* (NLMA, Dec 2020).

## 用途 / Purpose

- 斷面資料輸入（矩形／圓形／梯形）、曼寧法計算（水深、流速、弗勞數、充滿度、能量線／水面線高程、OK／警告／NG 判讀）、水面線圖、智慧警示與最佳化建議、桃園案例載入、CSV／JSON 匯出（繁中／EN）。
- **重要：計算全部在前端頁面執行；後端只持久化案件與斷面狀態 JSON，沒有計算 API。** Agent 無法透過 HTTP 取得水理計算結果，只能讀寫狀態；要計算須由使用者在瀏覽器操作，或改用有計算 API 的工具（如 taiwan-1d-hydraulics）。
- All hydraulics run in the front end; the backend only persists project/section state JSON. There is no computation API.

## 安裝與啟動 / Install & run

本專案目前**無預編譯 Release binary**，請由原始碼建置：
No prebuilt release binary is published for this project; build from source:

```bash
git clone https://github.com/thorughbred78ai-svg/storm-sewer-analyzer.git
cd storm-sewer-analyzer
cargo build --release
./target/release/storm-sewer-analyzer   # http://127.0.0.1:8899
```

環境變數：`BIND_ADDR`（預設 `127.0.0.1:8899`）、`DATA_DIR`（預設 `data`，狀態存 `data/state.json`）、`IDLE_TIMEOUT_SECS`（預設 600，閒置自動停止；0 為常駐）。支援 systemd socket activation，unit 範例見 `systemd/`。

啟動後先驗證：`curl http://127.0.0.1:8899/api/health` 應回 `{"status":"ok","service":"storm-sewer-analyzer"}`。

## API 端點 / Endpoints

完整說明見 [docs/API.md](docs/API.md)。

| 方法 | 路徑 | 用途 | 寫入？ |
|---|---|---|---|
| GET | `/` | 前端頁面（HTML，計算在此執行） | 否 |
| GET | `/api/health` | 健康檢查 | 否 |
| GET | `/api/state` | 讀取案件/斷面狀態 JSON（無狀態時 404） | 否 |
| PUT | `/api/state` | 覆寫狀態（須含 `rows` 陣列，上限 10MB） | **是** |
| DELETE | `/api/state` | 清除狀態 | **是（破壞性）** |

```bash
curl http://127.0.0.1:8899/api/health
curl http://127.0.0.1:8899/api/state            # 404 {"error":"no state"} 表示尚未存檔
# 以下寫入前必須先取得使用者明確確認，並先備份現有狀態：
curl http://127.0.0.1:8899/api/state -o state-backup.json
curl -X PUT http://127.0.0.1:8899/api/state -H 'content-type: application/json' \
  --data-binary @state-backup.json
curl -X DELETE http://127.0.0.1:8899/api/state  # 破壞性，務必確認
```

## 輸入輸出 / I/O

- 狀態 JSON 結構由前端定義（案件欄位 `proj`、斷面列 `rows` 等）；後端僅驗證頂層含 `rows` 陣列，其餘欄位不驗證、不詮釋。還原時應使用先前 GET 取得的完整內容原樣 PUT 回去，不要自行捏造欄位。
- PUT 成功回 `{"status":"saved","bytes":N}`；錯誤：400 `invalid json`／`missing rows`、413 `too large`、500 `write failed`。

## 限制與安全 / Limitations & safety

- 僅綁 `127.0.0.1`、**無登入驗證**：能連到該 port 的本機程序都能讀寫狀態。對外提供服務前須自行加反向代理與驗證；Agent 不得擅自改綁 `0.0.0.0` 或對外暴露。
- **寫入端點（PUT/DELETE `/api/state`）執行前必須取得使用者明確確認**，PUT 前先 GET 備份；DELETE 會清除全部案件/斷面資料且無復原機制。
- 計算結果為設計輔助，須經專業技師檢核；AI 分析輸出須經專業判斷，不得作為行政處分或設計核定唯一依據。本工具不連外 AI（僅產製提示詞供複製）。
- Google Fonts 走 CDN，離線時字型退回系統字型，計算不受影響。

## MCP

本專案**未內建 MCP server**。建議 tool 映射與 HTTP-to-MCP wrapper 範例見 [mcp/README.md](mcp/README.md)。
No built-in MCP server; see [mcp/README.md](mcp/README.md) for a suggested tool mapping and wrapper example.
