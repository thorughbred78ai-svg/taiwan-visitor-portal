# UI 主題共用範本：Primer + Linear + 日間／夜間切換 / Shared UI Theme

- 版本：`hh-theme-v1`（2026-12-31 批次3）
- 已實作：`taiwan-geosecure`、`taiwan-water-hub`、`taiwan-gis-ai`、
  Pages 入口 `thorughbred78ai-svg.github.io`、`taiwan-visitor-portal`（範本頁）。
- 其餘產品套（共 56 套）尚未逐套套用；本文件即批次說明，逐套改版時照下方步驟附加，
  不必一次全改。套用前先看該 repo `git status`：有 dirty／xlsx／.bak 的檔案不碰、先回報。
- 設計：Primer（GitHub）色彩 token（light `#fff/#f6f8fa/#1f2328/#d0d7de/#0969da`；
  dark `#0d1117/#161b22/#e6edf3/#30363d/#4493f8`）+ Linear 式緊字距（`-.011em`／標題 `-.02em`）、
  圓角 12/8/6px、輕陰影、系統字型（無 CDN，離線可用）。無 header logo（既有規則）。
- 行為：`localStorage["hhhuang-theme"]` 存使用者選擇（`light`/`dark`，跨同源頁面共用）；
  未選擇時跟隨系統 `prefers-color-scheme`，且系統切換時即時跟隨；一旦手動切換即以儲存值為準。
  `<head>` 內 pre-paint script 在 body 繪製前設定 `data-theme`，避免閃爍。
  按鈕文字雙語：日間顯示「☾ 夜間 / Dark」、夜間顯示「☀ 日間 / Light」，含 `aria-pressed`／`aria-label`。
- 例外（刻意不改）：地圖圖磚（MapLibre/NLSC 底圖不隨主題切換）、canvas 圖表白底、
  狀態色 badge（live/snapshot/cannot_judge/ok）、截圖。深色下這些區塊維持原色，屬已知限制，
  不得宣稱全頁深色。`cannot_judge` 語意不變。

## 附加步驟（每套）

1. 將下方 HEAD 片段貼在 `</head>` 前（最後一個 `<style>` 之後，覆寫層才生效）。
2. 在 header／topbar 語言按鈕旁加切換按鈕：
   `<button id="themeToggle" type="button" aria-label="日間／夜間切換 Theme toggle">夜間 / Dark</button>`
3. 將下方 TOGGLE 片段貼在 `</body>` 前。
4. 若頁面有寫死淺色 inline `style="background:#..."` 的容器，改用 `var(--surface)`／`var(--subtle)`，
   或在 CSS 加 `div[style*="background:#xxxxxx"]{background:var(--surface)!important}`（旗艦已示範）。
5. 建置重啟後 curl 驗證（見下），畫面需人工確認後才可宣稱完成。

## HEAD 片段

```html
<script>/* hh-theme-v1 pre-paint: stored choice wins, else system preference */
(function(){try{var t=localStorage.getItem("hhhuang-theme");
if(t!=="light"&&t!=="dark"){t=window.matchMedia("(prefers-color-scheme: dark)").matches?"dark":"light";}
document.documentElement.dataset.theme=t;}catch(e){
document.documentElement.dataset.theme=window.matchMedia("(prefers-color-scheme: dark)").matches?"dark":"light";}})();
</script>
<style>/* hh-theme-v1: Primer (GitHub) colour tokens + Linear type/radius/shadow.
   Shared by geosecure / water-hub / gis-ai / Pages index / service template.
   Canonical copy + rollout for the other 56: taiwan-shared-crates/docs/UI-THEME.md */
:root{color-scheme:light;--bg:#f6f8fa;--canvas:#fff;--surface:#fff;--surface2:#eef1f4;--subtle:#f6f8fa;--text:#1f2328;--fg:#1f2328;--muted:#59636e;--border:#d0d7de;--accent:#0969da;--accent-bg:#ddf4ff;--ok:#1a7f37;--warn:#9a6700;--warn-bg:#fff8c5;--radius:12px;--shadow:0 1px 2px rgba(31,35,40,.06),0 8px 24px rgba(31,35,40,.06)}
:root[data-theme="dark"]{color-scheme:dark;--bg:#0d1117;--canvas:#0d1117;--surface:#161b22;--surface2:#1a2029;--subtle:#161b22;--text:#e6edf3;--fg:#e6edf3;--muted:#9198a1;--border:#30363d;--accent:#4493f8;--accent-bg:#0c2d6b;--ok:#3fb950;--warn:#d29922;--warn-bg:#2a2110;--shadow:none}
body{background:var(--bg)!important;color:var(--text)!important;font-family:-apple-system,BlinkMacSystemFont,"Segoe UI","Noto Sans TC","PingFang TC",system-ui,sans-serif;letter-spacing:-.011em;transition:background-color .15s ease,color .15s ease}
header,.topbar{background:var(--surface)!important;color:var(--text)!important;border-bottom:1px solid var(--border)}
h1,h2,h3{letter-spacing:-.02em}
.card,.geo-card,section.panel,.stat,.searchbox{background:var(--surface)!important;color:var(--text)!important;border-color:var(--border)!important;border-radius:var(--radius);box-shadow:var(--shadow)}
button,select,input,textarea{background:var(--subtle)!important;color:var(--text)!important;border:1px solid var(--border)!important;border-radius:8px}
button:hover,select:hover{border-color:var(--accent)!important;color:var(--accent)!important}
button#ask,button#report,.btn.primary{background:var(--accent)!important;border-color:var(--accent)!important;color:#fff!important}
#themeToggle{font-weight:600;cursor:pointer;padding:6px 12px;white-space:nowrap}
.searchbox input{background:transparent!important;border:0!important}
a{color:var(--accent)}
code,pre{background:var(--subtle)!important;color:var(--text)!important;border-color:var(--border)!important;border-radius:6px}
small,.small,.sub,.desc,.repo{color:var(--muted)!important}
#bar,#ogcbar{background:var(--subtle)!important;color:var(--text)!important;border-color:var(--border)!important}
.warn{background:var(--warn-bg)!important;color:var(--text)!important}
.chip,.tag,.geo-links a{background:var(--surface)!important;color:var(--text)!important;border-color:var(--border)!important}
.chip[aria-pressed="true"]{background:var(--text)!important;color:var(--bg)!important}
.geo-badge,.mod,.badge:not(.live):not(.snapshot):not(.cannot_judge):not(.ok){background:var(--accent-bg)!important;color:var(--accent)!important}
div[style*="background:#f6f8fa"],div[style*="background:#ecfeff"],div[style*="background:#fff7ed"],div[style*="background:#f0fdf4"],div[style*="background:#fdf2f8"]{background:var(--surface)!important;color:var(--text)!important;border-color:var(--border)!important}
:focus-visible{outline:2px solid var(--accent);outline-offset:2px}
@media(prefers-reduced-motion:reduce){body{transition:none}}
</style>
```

## TOGGLE 片段

```html
<script>/* hh-theme-v1 toggle: 日間/夜間, persisted in localStorage, follows system until user chooses */
(function(){var KEY="hhhuang-theme",btn=document.getElementById("themeToggle");if(!btn)return;
function render(){var dark=document.documentElement.dataset.theme==="dark";
btn.textContent=dark?"\u2600 \u65e5\u9593 / Light":"\u263e \u591c\u9593 / Dark";
btn.setAttribute("aria-pressed",dark?"true":"false");
btn.title=dark?"\u5207\u63db\u70ba\u65e5\u9593\u6a21\u5f0f / Switch to light mode":"\u5207\u63db\u70ba\u591c\u9593\u6a21\u5f0f / Switch to dark mode";}
btn.addEventListener("click",function(){var next=document.documentElement.dataset.theme==="dark"?"light":"dark";
document.documentElement.dataset.theme=next;try{localStorage.setItem(KEY,next);}catch(e){}render();});
try{window.matchMedia("(prefers-color-scheme: dark)").addEventListener("change",function(ev){
var stored=null;try{stored=localStorage.getItem(KEY);}catch(e){}
if(stored!=="light"&&stored!=="dark"){document.documentElement.dataset.theme=ev.matches?"dark":"light";render();}});}catch(e){}
render();})();
</script>
```

## 驗證（curl，不等於畫面驗證）

```sh
curl -s http://127.0.0.1:<port>/ | grep -c 'hh-theme-v1'          # 預期 >=2
curl -s http://127.0.0.1:<port>/ | grep -o 'themeToggle\|hhhuang-theme\|prefers-color-scheme' | sort | uniq -c
# 按鈕/JS 內含「日間」「夜間」文字（JS 以 \uXXXX 跳脫時 grep 日間 可能只中按鈕 aria-label，屬正常）
```

人工畫面確認清單：切換即時生效、重新整理保留選擇、清除 localStorage 後跟隨系統、
語言切換不覆蓋主題按鈕、地圖/圖表/狀態色可讀、鍵盤 focus 可見。
