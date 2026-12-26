# 選單列。鍵名用 `區域.事物`；帶 `_hint` 後綴的是懸停提示，不是標籤。

menu-outline = 大綱
menu-sidebar_hint = 側邊欄（{ $shortcut }）
menu-file = 檔案
menu-file-new = 新增
menu-file-rename = 重新命名目前分頁…
menu-file-open = 開啟檔案…
menu-file-open_folder = 開啟資料夾…
menu-file-open_settings = 開啟設定檔…
menu-file-recent = 最近開啟
menu-file-save = 儲存
menu-file-save_as = 另存新檔…
menu-file-close_tab = 關閉分頁
menu-file-quit = 結束
menu-edit = 編輯
menu-edit-undo = 復原
menu-edit-redo = 重做
menu-edit-select_all = 全選
menu-edit-find = 尋找
menu-edit-goto = 跳至行
menu-view = 檢視
menu-help_hint = 快速鍵（F1）

view-language = 介面語言
view-language-auto = 跟隨系統

notices-title = 訊息歷程 · { $count } 則

status-ready = 就緒
status-rows = { $total } 行
status-items = { $count } 項
status-wrap-index = 折行索引 { $percent }%
status-search = 搜尋 { $percent }%
status-index = 索引 { $percent }%
status-unsaved = 未儲存
status-read-only = 唯讀
status-large-file = 大檔案
status-tabs = 分頁 { $count }
status-rtl = RTL
status-disk = 磁碟 { $disk } B
status-load = 載入全篇 { $mb } MB · { $pct }%
status-needs-crlf = 換行符號：CRLF（儲存後生效）
status-needs-lf = 換行符號：LF（儲存後生效）
status-read-only-window = 唯讀檢視：只保留已載入的視窗
status-config = 設定：{ $name }
page-archive = 壓縮檔
page-binary = 二進位
page-text = 純文字
empty-title = 開啟檔案或資料夾
empty-subtitle = 純文字工作區 · 轉譯或編輯，隨時切換
empty-open-file = 開啟檔案…
empty-open-folder = 開啟資料夾…
empty-pick-left = 從左側選擇檔案

# 字型浮窗與字型選擇。
font-sheet-title = 字型
font-none = （未選）
font-choose = 選擇字型…
font-sheet-count = 選擇字型 · { $count } 種
font-search = 搜尋字型名稱
font-none-available = 沒有可用的字型
font-not-installed = 本機沒有安裝「{ $name }」
font-picked-none = 未選擇
font-sample = Aa 0123 中文範例

# 跳行卡片與磁碟衝突列。
goto-title = 跳至行
goto-line = 行號
goto-go = 跳至
goto-bad = 請輸入一個大於 0 的整數行號
goto-jumped = 跳至第 { $line } 行
goto-jumped-renderer = 跳至第 { $line } 行（由轉譯設定處理）
goto-jumped-unsupported = 第 { $line } 行：目前轉譯設定不支援按行定位
conflict-title = { $name } 在磁碟上被修改了，本機有未儲存的變更
conflict-keep = 保留我的
conflict-reload = 重新載入
conflict-reloaded = 已重新載入磁碟上的版本

# 尋找列。
find-browser = 瀏覽器尋找
find-count = { $at }/{ $total } · { $percent }%
find-collapse = 收合取代
find-expand = 展開取代
find-what = 尋找內容
find-with = 取代為
find-replace = 取代
find-replace-all = 全部取代
find-previous = 上一個
find-next = 下一個
find-close = 關閉
find-regex = 正規表示式
find-regex-hint = 把尋找內容當作 .* 表示式
find-whole-word = 只符合整字
find-case = 區分大小寫

# 快速鍵表。表裡存的是目錄鍵名，所以這張表不會和程式漂開。
shortcut-sec-file = 檔案
shortcut-sec-edit = 編輯
shortcut-sec-view = 檢視
shortcut-sec-helix = 模式鍵（鍵位 = Helix）
shortcut-open-file = 開啟檔案
shortcut-open-by-name = 按名稱開啟
shortcut-new-untitled = 新增未命名
shortcut-save = 儲存
shortcut-close-tab = 關閉分頁
shortcut-next-tab = 下一個分頁
shortcut-rename-tab = 重新命名目前分頁
shortcut-undo = 復原
shortcut-redo = 重做
shortcut-select-all = 全選
shortcut-select-all-keys = 全選
shortcut-indent = 縮排 / 取消縮排
shortcut-find = 尋找
shortcut-find-replace = 尋找並取代
shortcut-goto = 跳至行
shortcut-toggle-mode = 轉譯 / 編輯
shortcut-sidebar = 側邊欄
shortcut-zoom = 放大 / 縮小
shortcut-zoom-reset = 恢復原始大小
shortcut-this-sheet = 本視窗
# 與英文表同鍵：`shortcut-escape`、`shortcut-counts` 也在下面
shortcut-hjkl = 左 下 上 右（每次擴一格選取範圍）
shortcut-word-motion = 選到下一個字首 / 上一個字首 / 字尾
shortcut-line-ends = 行首 / 行尾 / 第一個非空白字元
shortcut-file-ends = 檔案首 / 檔案尾 / 第 12 行
shortcut-find-char = 行內找字元；重複 / 反向重複
shortcut-select-line = 選取整行（再按 d 刪行）
shortcut-delete-yank = 刪除 / 修改 / 複製目前選取範圍
shortcut-visual-mode = 選擇模式：動作只擴充不重開
shortcut-paste = 貼到選取範圍後 / 前
shortcut-insert = 在選取範圍前 / 後 / 行首 / 行尾插入
shortcut-open-line = 在下方 / 上方開新行插入
shortcut-undo-redo = 復原 / 重做
shortcut-escape = 回到一般模式（一個字元的選取範圍）
shortcut-counts = 數字是次數或行號

# 檢視浮窗。
view-font = 字型
view-size = 字級
view-brightness = 頁面亮度
view-outline = 符號大綱
view-settings-outline = 設定頁大綱
view-history = 訊息歷程
view-wrap = 自動換行
view-fold = 摺疊/展開目前區塊
view-unfold-all = 展開全部
view-large-file = 大檔案自動整份載入
view-theme = 佈景主題
view-theme-system = 跟隨系統
view-keymode = 鍵位
view-keymode-normal = 一般
view-keymode-helix-hint = 鍵位：Helix（i 插入，Esc 回一般）
view-keymode-normal-hint = 鍵位：一般
view-on-top = 總在最前

# 訊息歷程。
notice-clear = 清空
notice-empty = 還沒有訊息
notice-copied = 已複製這一則訊息
notice-copied-path = 已複製檔案位址
notice-copy-one = 複製這一則
notice-level-error = 錯誤
notice-level-info = 提示
notice-ago-now = 剛剛
notice-ago-seconds = { $count } 秒前
notice-ago-minutes = { $count } 分鐘前
notice-ago-hours = { $count } 小時前
status-read-only-size = { $readonly } · { $large }（{ $mb } MB）

# 整個目錄取代。
replace-with = 取代為
replace-all = 全部取代
replace-all-hint = 把搜尋到的每一處都改成上面這段文字，一處都不猜
replace-bad-query = 搜尋式有誤：{ $error }
replace-nothing = 沒有可取代的地方
replace-nothing-skipped = { $files } 個檔案被略過，沒有可取代的地方
replace-skipped-file = { $name }（{ $reason }）
replace-dialog-title = 全部取代
replace-summary = 把 { $files } 個檔案裡的 { $places } 處「{ $query }」換成「{ $with }」
replace-per-file = · { $name }：{ $count } 處
replace-more-files = ……還有 { $files } 個檔案
replace-over-limit = 搜尋到的檔案超過 200 個，這次只改前 200 個
replace-skipped-line = 略過 { $line }
replace-irreversible = 寫入後不能整體復原；開著且有未儲存變更的檔案已略過
replace-go = 取代
replace-cancel = 取消
replace-done = 取代了 { $files } 個檔案
replace-failed = { $files } 個檔案寫不進去，第一個是 { $name }：{ $reason }

# 佈景主題與語法包。
pack-bad-json = 不是合法的 JSON：{ $error }
pack-not-object = 包的最外層應該是一個物件
pack-needs-name = 包需要一個 name
pack-field-object = { $field } 應該是一個物件
pack-field-text = { $field }.{ $file } 應該是一段文字
pack-unreadable = 讀不出這個包：{ $error }
pack-no-root = 找不到設定檔所在的位置
pack-shipped = { $file } 是隨程式提供的，包不能覆寫它
pack-cannot-create = 建不了 { $folder }：{ $error }
pack-cannot-write = 寫不進 { $file }：{ $error }
pack-cannot-record = 記不下這個包：{ $error }
pack-imported = 已匯入 { $name }：{ $presets } 個預設集，{ $syntaxes } 個語法
pack-missing = 沒有這個包：{ $name }
pack-cannot-write-to = 寫不進 { $path }：{ $error }
pack-cannot-delete = 刪不掉這個包：{ $error }

# Markdown 編輯工具列。
md-link = 連結
md-link-hint = 把選取範圍變成連結（Ctrl+K）
md-body = 內文
md-heading = 標題 { $level }
md-bullets = 項目符號清單
md-numbered = 編號清單
md-task-toggle = 切換待辦勾選
md-link-menu = 連結…
md-table = 表格
md-insert-table = 插入 { $rows } 列 × { $cols } 欄
md-table-size = { $rows } 列 × { $cols } 欄
md-row-below = 在下方加一列
md-row-remove = 刪掉這一列
md-col-left = 在左側加一欄
md-col-remove = 刪掉這一欄
md-align-left = 靠左對齊
md-align-center = 置中
md-align-right = 靠右對齊
md-reflow = 按目前的檔案重新排版頁面

# 文字上的右鍵選單。
menu-undo = 復原
menu-redo = 重做
menu-copy = 複製
menu-cut = 剪下
menu-paste = 貼上
menu-select-all = 全選
menu-fold-block = 摺疊目前區塊
menu-unfold-all = 展開全部
menu-save = 儲存
menu-close-tab = 關閉分頁

# Helix 鍵位提示。
hx-file = 開啟檔案…
hx-buffers = 切換分頁…
hx-yank = 複製到剪貼簿
hx-paste = 從剪貼簿貼上
hx-close-list = 關閉這份清單
hx-goto-start = 跳到檔案開頭
hx-goto-end = 跳到檔案結尾
hx-line-start = 跳到行首
hx-line-end = 跳到行尾
hx-first-nonspace = 跳到第一個非空白字元
hx-match = 跳到成對的括號
hx-surround-add = 給選取範圍加一層包圍
hx-surround-remove = 刪掉包圍
hx-surround-replace = 換掉包圍
hx-select-inside = 選取括號裡面
hx-select-around = 連括號一起選取

# 儲存。
save-not-text = 這個檔案不是文字，沒有可儲存的內容
save-not-loaded = 這個檔案還沒讀進來，等它載入後再儲存
save-archive-member = 這是壓縮檔裡的成員，不能單獨儲存
save-changed-on-disk = 檔案在磁碟上被修改過；再按一次儲存將覆寫外部變更
save-done = 已儲存 { $path }
save-settings-reloaded = 設定已重新載入
save-failed = 儲存失敗：{ $error }
save-untitled = 未命名
save-as-failed = 另存失敗：{ $error }

# 未儲存的變更與唯讀檢視。
unsaved-title = 有未儲存的變更
unsaved-in-archive = 壓縮檔內
unsaved-cost-window = 關閉視窗會丟掉這 { $count } 個檔案的變更。
unsaved-cost-tab = 關閉這個分頁會丟掉它的變更。
unsaved-save-all = 全部儲存 (S)
unsaved-save = 儲存 (S)
unsaved-dont-save = 不儲存 (D)
unsaved-cancel = 取消 (Esc)
readonly-refused = { $reason }：要編輯請用左邊的設定換成可編輯的
readonly-big = 大檔案以唯讀方式開啟
readonly-view = 這個檢視是唯讀的
readonly-big-chip = 大檔案（{ $megabytes } MB）以唯讀方式開啟 · 需要編輯請點右側設定

# 視窗按鈕與分頁選單。
win-close-app = 關閉程式（所有分頁都會關閉）
win-maximize = 最大化 / 還原
win-minimize = 最小化
tab-rename = 重新命名
tab-copy-path = 複製檔案位址
tab-path-hint = 按右鍵複製
tab-close = 關閉

# JSON、圖片、模式列、連結與縮放。
json-bad-at = 第 { $line } 行第 { $column } 欄：{ $reason }
json-more-hidden = … 其餘 { $hidden } 項未展開
json-copy-path = 複製路徑
json-copy-value = 複製值
pic-image = 圖片
pic-caption = 說明
pic-caption-hint = 圖片的說明文字
pic-url = 位址
pic-url-hint = 圖片檔案的路徑或網址
dialog-replace = 取代
dialog-insert = 插入
dialog-cancel = 取消
strip-mode-normal = 一般
strip-mode-extend = 擴充
strip-mode-insert = 插入
strip-mode-hint = 鍵位：Helix，{ $name }模式。i 插入，Esc 回一般；見 說明 → 快速鍵
strip-crlf-hint = 點擊切換換行符號
strip-config-hint = 點擊選擇設定
side-link = 連結
side-text = 顯示文字
side-url = 位址
side-url-hint = 連結到現有網頁
zoom-hint = 目前的縮放比例：100% 是一個影像像素對一個點
zoom-out = 縮小，每次四分之一，最小 10%
zoom-in = 放大，每次四分之一，最大 400%
zoom-fit = 原始大小
zoom-fit-hint = 回到 100%：一個影像像素對一個點

# 檔案、備份與工作階段的提示。
notice-link-missing = 連結指向的檔案不存在：{ $path }
notice-shortcut-missing = 捷徑指向的位置不存在：{ $path }
notice-shortcut-unreadable = 讀不出這個捷徑指向哪裡：{ $path }
notice-folder-opened = 已開啟資料夾
notice-renamed = 已重新命名為 { $name }
notice-rename-failed = 重新命名失敗：{ $error }
notice-rename-exists = 目標檔案已存在，未覆寫。
notice-restored-backup = 已從當機備份還原 { $path }
notice-restored-buffers = 已還原 { $count } 個未儲存的緩衝區
tab-untitled = 未命名
tab-restored-buffer = 還原的緩衝區
tab-restored-origin = 還原：{ $origin }
skip-dirty = 有未儲存的變更
skip-unreadable = 讀不出來
skip-not-text = 不是文字
session-over-limit = { $over } 個分頁超出 { $max } 的上限
session-missing-files = { $missing } 個分頁的檔案已經不在了
session-some-lost = 上次的工作階段少了 { $count } 個分頁：{ $list }
list-sep = { "、" }

# 面板、尋找列、二進位頁與軟體轉譯提示。
outline-close = 關閉
outline-contents = 目錄
outline-title = 符號大綱 · { $count } 項
outline-empty = 這個檔案裡沒有可列出的宣告
outline-line = { $line } 行
find-hint = 在資料夾中搜尋
find-scanning = { $count } 處符合 · 搜尋中…
find-none = 內容和檔案名稱裡都沒有「{ $query }」
find-done = { $count } 處符合 · { $files } 個檔案
binary-title = 這個檔案看起來是二進位檔
binary-not-text = 它的位元組不是文字，所以這裡沒有可以編輯的內容。
binary-hint = 可以按十六進位檢視它的位元組，或者換個能轉譯它的設定。
binary-hex = 十六進位檢視
binary-pick = 選擇設定…
notice-no-settings-file = 這台機器上沒有設定檔可開
notice-software-render = 顯示卡驅動程式不可用，正在用 WARP 軟體轉譯（很慢）；可改用 --software 或 renderer = software

# 工具列標籤、快速開啟、拖入、取代與表格形狀列。
family-mono = 等寬
family-serif = 襯線
family-sans = 無襯線
family-custom = 系統字型
tool-goto = 跳至行
tool-find = 尋找
tool-wrap = 自動折行
quick-title = 快速開啟
quick-hint = 輸入檔案名稱…
quick-none = 沒有符合的檔案　·　Esc 關閉
quick-keys = ↑↓ 選擇　·　Enter 開啟　·　Esc 關閉
drop-one = 放開即可開啟這個檔案
drop-many = 放開即可開啟這 { $count } 個檔案
drop-opened-one = 已開啟拖入的檔案
drop-opened-many = 已開啟拖入的 { $count } 個檔案
rename-hint = 輸入新檔案名稱，Enter 確認（Esc 取消）
notice-read-only-view = 唯讀檢視：先切到可編輯的設定
notice-no-zoom = 目前設定沒有可調的縮放
replace-one-left = 已取代 1 處 · 剩餘 { $left }
replace-count = 已取代 { $count } 處
replace-all-done = 已全部取代 { $count } 處
find-file-lines = 檔案只有 { $lines } 行
csv-shape = { $rows } 列 × { $columns } 欄
csv-shape-truncated = { $rows } 列 × { $columns } 欄（只顯示前 { $max } 列）
csv-editing-cell = 　·　正在改這一格，Enter 確認，Esc 取消
csv-cell-at = 　·　第 { $row } 列第 { $column } 欄，Ctrl+C 複製
tool-tip = { $name }（{ $keys }）
notice-external-changed = { $count } 個分頁在磁碟上被修改；儲存會覆寫外部變更
notice-reloaded-external = 已重新載入 { $count } 個被外部修改的檔案
find-regex-partial = 正規表示式：已搜尋前 { $mb } MB，Enter 搜尋全文
notice-bad-regex = 正規表示式無效：{ $error }
enc-binary = 二進位
enc-lossy = UTF-8 有損
page-zoom = 縮放 %
svg-in-archive = 封存內的 SVG 暫不支援轉譯
svg-failed = SVG 轉譯失敗：{ $error }
image-in-archive = 封存內的圖片暫不支援顯示
hex-empty = 這個檔案是空的
hex-unreadable = 讀不出這些位元組：{ $error }
md-link-text = 連結文字
md-column-header = 欄{ $n }
open-missing = { $path } 打不開：檔案不存在
shell-no-window = 打不開視窗：{ $error }
shell-no-surface = 這個視窗不能用軟體繪製：{ $error }
save-failed-unsaved = { $name } 沒有儲存成功；視窗沒有關閉
save-failed-reason = { $name } 沒有儲存：{ $reason }；視窗沒有關閉
editable-now = 已可編輯：全篇載入 { $mb } MB（約 { $ms } ms，約佔用 { $mem } MB 記憶體）
fold-marker = ⋯ { $hidden } 行
member-unreadable = 讀不出這個成員：{ $error }
busy-reflow = 重新排版 { $done } / { $rows } 行
busy-layout = 正在調整版面…
busy-loading = 載入全篇 { $mb } MB · { $pct }%
complete-symbol = 符號
complete-word = 詞
complete-keyword = 關鍵字
recent-empty = （還沒有開啟過檔案）
shortcuts = 快速鍵
probe-compile = 查詢無法編譯：{ $error }
rename = 重新命名
rename-enter = 重新命名 (Enter)
cancel-esc = 取消 (Esc)
window-moved = 視窗移至 { $byte } 位元組附近（大檔案按視窗編輯，跳行/尋找會自動移動視窗）
frame-skipped = 內部錯誤：這一格畫面被跳過（詳情見 %TEMP%\silens-panic.log）

config-default = 預設
config-readonly = 唯讀
config-table = 表格
config-hex = 十六進位
config-image = 圖片
aspect-render = 唯讀
aspect-edit = 編輯
json-parse-failed = JSON 解析失敗：{ $error }
outline-untitled = 無標題
md-code-language = 語言

# The line-ending and character-count parts of the status strip.
strip-eol-hint = 點擊選擇換行符
strip-eol-crlf = Windows（CRLF）
strip-eol-lf = Unix（LF）
status-chars = { $count } 字
strip-encoding-hint = 點擊選擇編碼
status-encoding-read = 已按 { $name } 重新讀取
status-encoding-save-as = 有未儲存的修改，儲存時使用 { $name }

# Settings page
settings-title = 設定
settings-switch-on = 開
settings-switch-off = 關
settings-group-appearance = 外觀
settings-group-editor = 編輯
settings-group-window = 視窗
settings-group-keys = 鍵盤
settings-group-session = 工作階段
settings-group-configuration = 組態
settings-search = 搜尋設定
settings-reload = 重新載入設定
settings-restore = 還原預設設定
settings-reset-one = 還原預設
settings-restore-confirm = 要將所有設定還原為目前介面語言的預設值嗎？目前的 settings.conf 會備份為 settings.conf.bak。未儲存的文件不受影響。
settings-restore-yes = 還原預設值
settings-reloaded = 已重新載入設定
settings-reload-failed = 重新載入設定失敗，仍在使用先前的設定
settings-save-invalid = 設定尚未儲存：請先修正下列問題
settings-file-changed = 磁碟上的設定檔已更新。點擊「重新載入設定」即可套用。
settings-restored = 已還原預設設定
settings-indentation = 縮排
settings-tab-width = Tab 寬度
settings-indent-tabs = 插入定位字元而非空格
settings-renderer = 渲染器
settings-restart-note = 渲染器會在下次啟動時生效。
view-theme-light = 淺色
view-theme-dark = 深色
config-outline = 大綱

menu-file-reload_settings = 重新載入設定
menu-file-restore_defaults = 還原預設設定
view-mica = 雲母背景
view-theme-name = 主題套件
view-font-file = 字型檔案
view-sidebar-open = 顯示側邊欄
view-sidebar-width = 側邊欄寬度
view-tools = 工具列按鈕

settings-font-file-hint = 字型檔案（.ttf / .otf）
settings-number-range = 請輸入 { $min } 到 { $max } 之間的數字。
settings-number-whole = 請輸入 { $min } 到 { $max } 之間的整數。
settings-pick-file = 選擇檔案…
settings-pick-folder = 選擇資料夾…
settings-font-file-filter = 字型（*.ttf;*.otf）
settings-note-appearance = 這裡的修改會在儲存後生效。主題在選擇淺色或深色之前跟隨系統。
settings-note-editor = 這些選項決定文件的顯示與編輯方式，包括折行、縮排與大型檔案。
settings-note-window = 介面語言、側邊欄與視窗外觀會保留到下次啟動。
settings-note-keys = 快捷鍵在文件取得焦點時生效。修改後請**儲存**；多個組合鍵之間以逗號分隔。
settings-guide = 需要更多協助？請看 [快速上手](https://github.com/5-6-1/silens/blob/main/README.zh-CN.md)、[完整文件](https://github.com/5-6-1/silens/blob/main/docs/README.md)；遇到問題可以[回報意見](https://github.com/5-6-1/silens/issues)。
settings-line-error = 第 { $line } 行：{ $message }
settings-required-missing = 缺少必填設定：{ $name }

# Shortcut recorder
settings-shortcut-record = 錄製
settings-shortcut-clear = 清除
settings-shortcut-listening = 請按下組合鍵… Esc 取消
settings-shortcut-conflict = 也與 { $name } 衝突。
settings-shortcut-replace = 取代
settings-shortcut-cancel = 取消
