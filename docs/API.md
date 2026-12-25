# API 說明 / API Reference — storm-sewer-analyzer (SS-1DHA)

依 `src/main.rs` 實際路由盤點（axum）。預設綁 `127.0.0.1:8899`（`BIND_ADDR` 可改），無登入驗證、無 API key。
Inventoried from the actual routes in `src/main.rs`. Default bind `127.0.0.1:8899`, no authentication.

**後端僅做前端狀態 JSON 持久化；水理計算在前端頁面執行，沒有計算、搜尋或案件 CRUD 端點。** 除下表外無其他路由。
The backend only persists front-end state JSON; hydraulics run in the front end. There is no computation API.

| 方法 Method | 路徑 Path | 說明 Description |
|---|---|---|
| GET | `/` | 前端頁面 HTML（內嵌於 binary，計算在此執行） |
| GET | `/api/health` | 健康檢查 |
| GET | `/api/state` | 讀取狀態 JSON |
| PUT | `/api/state` | 覆寫狀態 JSON（寫入） |
| DELETE | `/api/state` | 清除狀態（寫入，破壞性） |

## GET /api/health

```bash
curl http://127.0.0.1:8899/api/health
# {"status":"ok","service":"storm-sewer-analyzer"}
```

## GET /api/state

回傳先前 PUT 存入的完整 JSON（存於 `$DATA_DIR/state.json`，預設 `data/state.json`；前端自動存檔亦寫入此處）。尚未存檔時回 `404 {"error":"no state"}`。

```bash
curl http://127.0.0.1:8899/api/state
```

## PUT /api/state（寫入，須使用者確認）

Request body 為任意 JSON 物件，但**必須含頂層 `rows` 陣列**（斷面列；案件欄位等其餘結構後端不驗證）。上限 10MB，原子寫入（先寫暫存檔再 rename）。

```bash
curl -X PUT http://127.0.0.1:8899/api/state -H 'content-type: application/json' \
  -d '{"proj":{},"rows":[]}'
# {"status":"saved","bytes":21}
```

錯誤 Errors：`400 {"error":"invalid json"}`、`400 {"error":"missing rows"}`、`413 {"error":"too large"}`、`500 {"error":"write failed"}`。

## DELETE /api/state（寫入，破壞性，須使用者確認）

刪除狀態檔（不存在也回成功）。無復原機制，刪除前請先 GET 備份。

```bash
curl -X DELETE http://127.0.0.1:8899/api/state
# {"status":"cleared"}
```

## 環境變數 / Environment

| 變數 | 預設 | 說明 |
|---|---|---|
| `BIND_ADDR` | `127.0.0.1:8899` | 綁定位址（socket activation 時由 systemd socket 決定） |
| `DATA_DIR` | `data` | 狀態檔目錄（`state.json`） |
| `IDLE_TIMEOUT_SECS` | `600` | 閒置自動停止秒數；`0` 為常駐 |

## 安全 / Security

僅綁本機、無登入：本機任何程序皆可讀寫狀態。對外服務須自行加反向代理與驗證。計算結果為設計輔助，須經專業技師檢核。
Localhost only, no login. Add a reverse proxy and authentication before any external exposure. Results are a design aid requiring professional review.
