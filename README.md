# Taiwan Storm Sewer Analyzer — 1D hydraulic checks for drainage

> **Pain point:** Storm-sewer capacity checks need quick hydraulics. This SS-1DHA analyzer computes Manning flow, sections and water-surface profiles.

[English](#english) | [繁體中文](#zh-tw)

**One-line install:** `git clone https://github.com/thorughbred78ai-svg/storm-sewer-analyzer && cd storm-sewer-analyzer && cargo run --release → http://127.0.0.1:8899`

![Screenshot](docs/screenshot.png)

**Ecosystem:** [Taiwan GIS AI](https://github.com/thorughbred78ai-svg/taiwan-gis-ai) · [Gov Data MCP](https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp) · [Showcase](https://thorughbred78ai-svg.github.io/)

---

<a id="zh-tw"></a>

# SS-1DHA｜雨水下水道水理分析（Storm Sewer Hydraulic Analyzer）

[繁體中文](#繁體中文) | [English](#english)

## 繁體中文

雨水下水道一維水理分析平台，依內政部國土管理署《雨水下水道設計指南》（109 年 12 月）以曼寧法計算斷面水理。原為單檔 HTML，現改為 Rust axum 單一服務，前端內嵌 binary，案件資料後端持久化。

**創作者：HHHuang**，MIT OR Apache-2.0 雙授權。

### 功能

- 繁中／EN 即時切換（頁首切換鈕，localStorage 記憶語言）：介面、智慧警示與最佳化建議全文、桃園案例名稱／標籤／說明（專名音譯）、水面線圖 canvas 標籤、toast 與確認對話英譯；選項 value 與儲存資料不變
- 英文模式匯出：CSV 標籤英文、資料原樣；JSON 為儲存資料本身，不翻譯。AI 提示詞模板、資料標籤與快捷問題英譯，使用者自訂問題與案件欄位值原樣帶入提示詞
- 案件欄位值（案件名稱／設計人／重現期）屬儲存資料，英文模式仍顯示原值，不改寫存檔
- 斷面資料輸入（矩形／圓形／梯形）、新增／刪除／依累距排序
- 曼寧法全部計算：水深、流速、弗勞數、充滿度、能量線／水面線高程、狀態判讀（OK／警告／NG）
- 計算結果表、水面線圖、智慧警示、最佳化建議
- 桃園真實情境案例一鍵載入（幹線＋支線，集水面積約 82 ha）
- AI 智慧分析：產製提示詞複製至 ChatGPT（無需 API Key，本工具不連外 AI）
- CSV／JSON 匯出、JSON 載入
- 後端自動存檔：案件與斷面資料自動保存至 `data/state.json`，重新開啟還原

### 架構

- Rust axum 單一服務，預設 `127.0.0.1:8899`
- systemd socket activation＋閒置 600 秒自動停止（`systemd/` 內附 unit 範例），首次連入自動喚醒
- 全域記憶體分配器 mimalloc（`--no-default-features` 可關閉）
- API：`GET /`、`GET /api/health`、`GET/PUT/DELETE /api/state`（上限 10MB、結構驗證、原子寫入）

### Telegram 查詢與推播範例

[`telegram/`](telegram/) 提供標準函式庫 Python Bot 範例：`/status`、`/subscribe` 指令查詢與訂閱推播（去重）。token 只走 `TELEGRAM_BOT_TOKEN` 環境變數、chat id 白名單，詳見 [telegram/README.md](telegram/README.md)。

### 建置與執行

```bash
cargo build --release
./target/release/storm-sewer-analyzer
# 開啟 http://127.0.0.1:8899
```

環境變數：`BIND_ADDR`（預設 `127.0.0.1:8899`）、`DATA_DIR`（預設 `data`）、`IDLE_TIMEOUT_SECS`（預設 600，0 為常駐）。

socket activation 部署：將 `systemd/` 兩個 unit 複製至 `~/.config/systemd/user/` 後 `systemctl --user enable --now storm-sewer-analyzer.socket`。

### 限制

- 僅綁本機、無登入驗證；對外提供服務需自行加反向代理與驗證
- Google Fonts 走 CDN，離線時字型退回系統字型，計算功能不受影響
- 計算結果為設計輔助，須經專業技師檢核；AI 分析輸出須經專業判斷，不得作為行政處分或設計核定唯一依據
- 頁首機關標誌已移除，僅保留文字標題
- 英文介面為字典式即時翻譯；使用者輸入值與儲存資料不翻譯、不改寫

### 授權

MIT License，Copyright (c) HHHuang。設計指南條文著作權歸主管機關，本程式僅依其方法計算。

## English

A 1D hydraulic analysis platform for storm sewers in Taoyuan City. Section hydraulics are computed with Manning's method per the *Storm Sewer Design Guidelines* of the National Land Management Agency, Ministry of the Interior (December 2020). Originally a single-file HTML page, it is now a single Rust axum service with the frontend embedded in the binary and project data persisted on the backend.

**Creator: HHHuang**, MIT License.

### Features

- Instant Traditional Chinese / English toggle (header switch, language remembered in localStorage): the interface, the full smart-alert and optimization text, Taoyuan case names / tags / descriptions (proper names transliterated), canvas labels on the water-surface profile chart, toasts, and confirmation dialogs are translated; option values and stored data never change
- Exports in English mode: CSV labels in English with data exactly as stored; JSON is the stored data itself and is not translated. The AI prompt template, data labels, and quick questions are translated, while the user's own question and project field values are passed into the prompt exactly as entered
- Project field values (project name / designer / return period) are stored data, so they still display their original values in English mode and the save file is never rewritten
- Section data input (rectangular / circular / trapezoidal), add / delete / sort by station
- Full Manning calculation: depth, velocity, Froude number, fill ratio, energy-line / water-surface elevations, and status checks (OK / warning / NG)
- Results table, water-surface profile chart, smart alerts, and optimization recommendations
- One-click loading of real Taoyuan cases (trunk + branches, catchment area about 82 ha)
- AI analysis: generates a prompt to copy into ChatGPT (no API key needed; this tool does not call any external AI)
- CSV / JSON export and JSON loading
- Backend autosave: project and section data are saved automatically to `data/state.json` and restored on reopening

### Architecture

- Single Rust axum service, default `127.0.0.1:8899`
- systemd socket activation plus automatic stop after 600 idle seconds (example units in `systemd/`); the first connection wakes it up
- mimalloc global allocator (can be disabled with `--no-default-features`)
- API: `GET /`, `GET /api/health`, `GET/PUT/DELETE /api/state` (10 MB limit, structure validation, atomic write)

### Telegram query & push example

[`telegram/`](telegram/) contains a standard-library Python bot example: `/status`, `/subscribe` queries plus deduplicated subscription pushes. Token via `TELEGRAM_BOT_TOKEN` environment only, chat-ID allow-list; see [telegram/README.md](telegram/README.md).

### Build and run

```bash
cargo build --release
./target/release/storm-sewer-analyzer
# open http://127.0.0.1:8899
```

Environment variables: `BIND_ADDR` (default `127.0.0.1:8899`), `DATA_DIR` (default `data`), `IDLE_TIMEOUT_SECS` (default 600, 0 means always resident).

Socket-activation deployment: copy the two units in `systemd/` to `~/.config/systemd/user/`, then run `systemctl --user enable --now storm-sewer-analyzer.socket`.

### Limitations

- Binds to localhost only, with no login; add your own reverse proxy and authentication before exposing it externally
- Google Fonts load from a CDN; offline, fonts fall back to system fonts and calculations are unaffected
- Results are a design aid and must be checked by a licensed professional engineer; AI analysis output requires professional judgment and must not be the sole basis for administrative action or design approval
- The agency logo in the header has been removed; only the text title remains
- The English interface is dictionary-based instant translation; user-entered values and stored data are neither translated nor rewritten

### License

MIT License, Copyright (c) HHHuang. Copyright in the design guideline text belongs to the competent authority; this program only calculates by its method.

## AI Agent / Skill / MCP

- **Skill**：[SKILL.md](SKILL.md) — AI agent 操作指南（觸發情境、啟動方式、API、限制與安全）。服務綁 `127.0.0.1:8899`、無登入驗證。水理計算在前端執行，後端僅持久化案件/斷面狀態 JSON（`GET/PUT/DELETE /api/state`），無計算 API；寫入前須使用者確認。
- **API**：[docs/API.md](docs/API.md) — 依實際路由盤點的端點表、curl 範例與錯誤格式。
- **MCP**：本專案**未內建 MCP server**；建議 tool 映射與 HTTP-to-MCP wrapper 範例見 [mcp/README.md](mcp/README.md)。

- **Skill**: [SKILL.md](SKILL.md) — AI agent operating guide (triggers, startup, API, limitations & safety). Binds `127.0.0.1:8899`, no login. Hydraulics run in the front end; the backend only persists project/section state JSON (`GET/PUT/DELETE /api/state`). No computation API. Writes require user confirmation.
- **API**: [docs/API.md](docs/API.md) — endpoint table inventoried from the actual routes, curl examples, error formats.
- **MCP**: no built-in MCP server; see [mcp/README.md](mcp/README.md) for a suggested tool mapping and an HTTP-to-MCP wrapper example.

<!-- related-projects -->
## 相關專案 / Related projects

- 台灣水資源開放系列入口 / Taiwan Water Open Series portal: https://github.com/thorughbred78ai-svg/taiwan-water-open-series
- 全部公開專案 / All public projects: https://github.com/thorughbred78ai-svg?tab=repositories
- 創作者 / Creator: HHHuang（MIT License）

## Batch A flagship parity / 旗艦比照改版 (2026-12-31, unreleased / 未發布)

- 日夜主題：Primer 色票 + Linear 字體/圓角/陰影，右下角切換鈕（附加 CSS/JS，
  不改原版面結構與操作），localStorage `hhhuang-theme`，預設跟隨系統。
  Day/night Primer+Linear theme via additive CSS/JS; original layout/operations unchanged.
- 六語 UI（部分翻譯）：繁體中文/English/日本語/한국어/Français/Deutsch，
  僅 AI 狀態卡與主要文案；未譯內容維持繁中/英文並如實標示。README 另有
  ja/ko/fr/de 摘要存根（非全文）。Six-language UI is partial, labelled honestly.
- 本機 AI 狀態卡：`GET /api/ai/status`、`POST /api/ai/start|stop`（僅切換本服務
  AI 閘門，不啟停共用 Ollama）；負載/溫度自動降載（≥85°C 小模型、≥90°C 延後
  推論且不升級雲端）；讀不到負載/溫度 = `cannot_judge`，不代表閒置/安全。
  AI 輸出需專家最終判斷，不取代專業判斷。
- 證據/PMTiles 標示：`GET /api/evidence` 公布證據類別（observed/satellite/
  model/registry/statistics/cannot_judge）；本套非 GIS 圖台，PMTiles 不適用，明示 cannot_judge。
- 離線行為：本機服務（127.0.0.1:8899）可離線啟動；CDN/圖磚/上游即時資料
  需連網，斷網時可能空白、缺漏或過期，不得視為即時或安全結論
  （cannot_judge ≠ 安全）。未提供 service worker（除非本套另有說明）。
  Offline: local service starts offline; CDN/tiles/upstream data need connectivity.
- 截圖：docs/screenshot.png 已於入口卡上線後以本機 headless Chromium 重拍（1280×800），日夜主題外觀仍以實機為準。
- 授權/作者：MIT · HHHuang。無密鑰、無個資；金鑰一律由使用者本機填入。

## Demo / 示範

- [Demo guide / 示範文件](docs/DEMO.md) — local trial, screenshot, honest hosted-demo status. 本機試用、截圖與託管 demo 誠實狀態。


Dual-licensed under MIT OR Apache-2.0; see `LICENSE` and `LICENSE-APACHE`. 本專案採 MIT OR Apache-2.0 雙授權。
