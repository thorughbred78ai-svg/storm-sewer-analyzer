# SS-1DHA｜雨水下水道水理分析（Storm Sewer Hydraulic Analyzer）

桃園市雨水下水道一維水理分析平台，依內政部國土管理署《雨水下水道設計指南》（109 年 12 月）以曼寧法計算斷面水理。原為單檔 HTML，現改為 Rust axum 單一服務，前端內嵌 binary，案件資料後端持久化。

**創作者：HHHuang**，MIT 授權。

## 功能

- 斷面資料輸入（矩形／圓形／梯形）、新增／刪除／依累距排序
- 曼寧法全部計算：水深、流速、弗勞數、充滿度、能量線／水面線高程、狀態判讀（OK／警告／NG）
- 計算結果表、水面線圖、智慧警示、最佳化建議
- 桃園真實情境案例一鍵載入（幹線＋支線，集水面積約 82 ha）
- AI 智慧分析：產製提示詞複製至 ChatGPT（無需 API Key，本工具不連外 AI）
- CSV／JSON 匯出、JSON 載入
- 後端自動存檔：案件與斷面資料自動保存至 `data/state.json`，重新開啟還原

## 架構

- Rust axum 單一服務，預設 `127.0.0.1:8899`
- systemd socket activation＋閒置 600 秒自動停止（`systemd/` 內附 unit 範例），首次連入自動喚醒
- 全域記憶體分配器 mimalloc（`--no-default-features` 可關閉）
- API：`GET /`、`GET /api/health`、`GET/PUT/DELETE /api/state`（上限 10MB、結構驗證、原子寫入）

## 建置與執行

```bash
cargo build --release
./target/release/storm-sewer-analyzer
# 開啟 http://127.0.0.1:8899
```

環境變數：`BIND_ADDR`（預設 `127.0.0.1:8899`）、`DATA_DIR`（預設 `data`）、`IDLE_TIMEOUT_SECS`（預設 600，0 為常駐）。

socket activation 部署：將 `systemd/` 兩個 unit 複製至 `~/.config/systemd/user/` 後 `systemctl --user enable --now storm-sewer-analyzer.socket`。

## 限制

- 僅綁本機、無登入驗證；對外提供服務需自行加反向代理與驗證
- Google Fonts 走 CDN，離線時字型退回系統字型，計算功能不受影響
- 計算結果為設計輔助，須經專業技師檢核；AI 分析輸出須經專業判斷，不得作為行政處分或設計核定唯一依據
- 頁首機關標誌已移除，僅保留文字標題

## 授權

MIT License，Copyright (c) HHHuang。設計指南條文著作權歸主管機關，本程式僅依其方法計算。
