# メニューバー。キー名は `領域.もの`。`_hint` が付くのはホバー説明で、ラベルではない。

menu-outline = アウトライン
menu-sidebar_hint = サイドバー（{ $shortcut }）
menu-file = ファイル
menu-file-new = 新規作成
menu-file-rename = 現在のタブの名前を変更…
menu-file-open = ファイルを開く…
menu-file-open_folder = フォルダーを開く…
menu-file-open_settings = 設定ファイルを開く…
menu-file-recent = 最近開いたもの
menu-file-save = 保存
menu-file-save_as = 名前を付けて保存…
menu-file-close_tab = タブを閉じる
menu-file-quit = 終了
menu-edit = 編集
menu-edit-undo = 元に戻す
menu-edit-redo = やり直し
menu-edit-select_all = すべて選択
menu-edit-find = 検索 / 置換
menu-edit-goto = 行へ移動
menu-view = 表示
menu-help_hint = ショートカット（F1）

view-language = 表示言語
view-language-auto = システムに合わせる

notices-title = メッセージ履歴 · { $count } 件

status-ready = 準備完了
status-rows = { $total } 行
status-items = { $count } 項目
status-wrap-index = 折り返し索引 { $percent }%
status-search = 検索 { $percent }%
status-index = 索引 { $percent }%
status-unsaved = 未保存
status-read-only = 読み取り専用
status-large-file = 大きなファイル
status-tabs = タブ { $count }
status-rtl = RTL
status-disk = ディスク { $disk } B
status-load = 全体を読み込み { $mb } MB · { $pct }%
status-needs-crlf = 改行コード：CRLF（保存後に反映）
status-needs-lf = 改行コード：LF（保存後に反映）
status-read-only-window = 読み取り専用表示：読み込んだ範囲だけを保持
status-config = 設定：{ $name }
page-archive = 圧縮ファイル
page-binary = バイナリ
page-text = テキスト
empty-title = ファイルまたはフォルダーを開く
empty-subtitle = プレーンテキストの作業場所 · 表示と編集をいつでも切り替え
empty-open-file = ファイルを開く…
empty-open-folder = フォルダーを開く…
empty-pick-left = 左側からファイルを選択

# フォントの小窓と選択。
font-sheet-title = フォント
font-none = （未選択）
font-choose = フォントを選択…
font-sheet-count = フォントを選択 · { $count } 種類
font-search = フォント名を検索
font-none-available = 使えるフォントがありません
font-not-installed = この PC には「{ $name }」が入っていません
font-picked-none = 未選択
font-sample = Aa 0123 日本語の見本

# 行へ移動のカードとディスク競合の行。
goto-title = 行へ移動
goto-line = 行番号
goto-go = 移動
goto-bad = 0 より大きい整数の行番号を入力してください
goto-jumped = { $line } 行目へ移動しました
goto-jumped-renderer = { $line } 行目へ移動しました（表示設定が処理）
goto-jumped-unsupported = { $line } 行目：現在の表示設定は行指定の移動に対応していません
conflict-title = { $name } はディスク上で変更されました。こちらに未保存の変更があります
conflict-keep = 自分の変更を残す
conflict-reload = 再読み込み
conflict-reloaded = ディスク上の版を読み込み直しました

# 検索バー。
find-browser = ブラウザーで検索
find-count = { $at }/{ $total } · { $percent }%
find-collapse = 置換をたたむ
find-expand = 置換を開く
find-what = 検索する文字列
find-with = 置換後の文字列
find-replace = 置換
find-replace-all = すべて置換
find-previous = 前へ
find-next = 次へ
find-close = 閉じる
find-regex = 正規表現
find-regex-hint = 検索する文字列を .* の式として扱う
find-whole-word = 単語単位で一致
find-case = 大文字と小文字を区別

# ショートカット一覧。表が持つのはカタログのキー名なので、コードと食い違わない。
shortcut-sec-file = ファイル
shortcut-sec-edit = 編集
shortcut-sec-view = 表示
shortcut-sec-helix = モードキー（キーバインド = Helix）
shortcut-open-file = ファイルを開く
shortcut-open-by-name = 名前で開く
shortcut-new-untitled = 無題を新規作成
shortcut-save = 保存
shortcut-close-tab = タブを閉じる
shortcut-next-tab = 次のタブ
shortcut-rename-tab = 現在のタブの名前を変更
shortcut-undo = 元に戻す
shortcut-redo = やり直し
shortcut-select-all = すべて選択
shortcut-select-all-keys = すべて選択
shortcut-indent = インデント / 解除
shortcut-find = 検索
shortcut-find-replace = 検索して置換
shortcut-goto = 行へ移動
shortcut-toggle-mode = 表示 / 編集
shortcut-sidebar = サイドバー
shortcut-zoom = 拡大 / 縮小
shortcut-zoom-reset = 元の大きさに戻す
shortcut-this-sheet = このウィンドウ
# 英語表と同じキー：`shortcut-escape`、`shortcut-counts` も下にある
shortcut-hjkl = 左 下 上 右（1 マスずつ選択を広げる）
shortcut-word-motion = 次の単語の先頭 / 前の単語の先頭 / 単語の末尾まで選択
shortcut-line-ends = 行頭 / 行末 / 最初の空白以外の文字
shortcut-file-ends = ファイル先頭 / ファイル末尾 / 12 行目
shortcut-find-char = 行内の文字を探す；繰り返し / 逆向きに繰り返し
shortcut-select-line = 行全体を選択（続けて d で行を削除）
shortcut-delete-yank = 選択範囲を削除 / 変更 / コピー
shortcut-visual-mode = 選択モード：操作は広げるだけで選び直さない
shortcut-paste = 選択範囲の後ろ / 前に貼り付け
shortcut-insert = 選択範囲の前 / 後ろ / 行頭 / 行末に挿入
shortcut-open-line = 下 / 上に新しい行を開いて挿入
shortcut-undo-redo = 元に戻す / やり直し
shortcut-escape = 通常モードに戻る（1 文字の選択）
shortcut-counts = 数字は回数または行番号

# 表示の小窓。
view-font = フォント
view-size = 文字サイズ
view-brightness = ページの明るさ
view-outline = シンボルのアウトライン
view-settings-outline = 設定ページのアウトライン
view-history = メッセージ履歴
view-wrap = 折り返し
view-fold = 現在のブロックを折りたたむ / 開く
view-unfold-all = すべて開く
view-large-file = 大きなファイルを自動で読み込む
view-theme = テーマ
view-theme-system = システムに合わせる
view-keymode = キーバインド
view-keymode-normal = 標準
view-keymode-helix-hint = キーバインド：Helix（i で挿入、Esc で通常）
view-keymode-normal-hint = キーバインド：標準
view-on-top = 常に最前面

# メッセージ履歴。
notice-clear = 消去
notice-empty = まだメッセージはありません
notice-copied = このメッセージをコピーしました
notice-copied-path = ファイルのアドレスをコピーしました
notice-copy-one = このメッセージをコピー
notice-level-error = エラー
notice-level-info = 情報
notice-ago-now = たった今
notice-ago-seconds = { $count } 秒前
notice-ago-minutes = { $count } 分前
notice-ago-hours = { $count } 時間前
status-read-only-size = { $readonly } · { $large }（{ $mb } MB）

# フォルダー全体の置換。
replace-with = 置換後の文字列
replace-all = すべて置換
replace-all-hint = 見つかったすべてを上の文字列に置き換えます。推測はしません
replace-bad-query = 検索式に誤りがあります：{ $error }
replace-nothing = 置換する箇所がありません
replace-nothing-skipped = { $files } 個のファイルを飛ばしました。置換する箇所がありません
replace-skipped-file = { $name }（{ $reason }）
replace-dialog-title = すべて置換
replace-summary = { $files } 個のファイルの { $places } 箇所を「{ $query }」から「{ $with }」に置き換えます
replace-per-file = · { $name }：{ $count } 箇所
replace-more-files = ……ほかに { $files } 個のファイル
replace-over-limit = 見つかったファイルが 200 個を超えました。今回は先頭 200 個だけを変更します
replace-skipped-line = { $line } を飛ばしました
replace-irreversible = 書き込み後にまとめて元へ戻すことはできません。開いていて未保存の変更があるファイルは飛ばしました
replace-go = 置換
replace-cancel = キャンセル
replace-done = { $files } 個のファイルを置換しました
replace-failed = { $files } 個のファイルを書き込めませんでした。最初は { $name }：{ $reason }

# テーマと構文パック。
pack-bad-json = 正しい JSON ではありません：{ $error }
pack-not-object = パックの最上位はオブジェクトである必要があります
pack-needs-name = パックには name が必要です
pack-field-object = { $field } はオブジェクトである必要があります
pack-field-text = { $field }.{ $file } はテキストである必要があります
pack-unreadable = このパックを読めません：{ $error }
pack-no-root = 設定ファイルの置き場所が見つかりません
pack-shipped = { $file } はプログラムに同梱されているため、パックでは上書きできません
pack-cannot-create = { $folder } を作成できません：{ $error }
pack-cannot-write = { $file } に書き込めません：{ $error }
pack-cannot-record = このパックを記録できません：{ $error }
pack-imported = { $name } を読み込みました：プリセット { $presets } 個、構文 { $syntaxes } 個
pack-missing = そのパックはありません：{ $name }
pack-cannot-write-to = { $path } に書き込めません：{ $error }
pack-cannot-delete = このパックを削除できません：{ $error }

# Markdown 編集ツールバー。
md-link = リンク
md-link-hint = 選択範囲をリンクにする（Ctrl+K）
md-body = 本文
md-heading = 見出し { $level }
md-bullets = 箇条書き
md-numbered = 番号付きリスト
md-task-toggle = チェックの切り替え
md-link-menu = リンク…
md-table = 表
md-insert-table = { $rows } 行 × { $cols } 列の表を挿入
md-table-size = { $rows } 行 × { $cols } 列
md-row-below = 下に行を追加
md-row-remove = この行を削除
md-col-left = 左に列を追加
md-col-remove = この列を削除
md-align-left = 左揃え
md-align-center = 中央揃え
md-align-right = 右揃え
md-reflow = 現在のファイルでページを組み直す

# テキスト上の右クリックメニュー。
menu-undo = 元に戻す
menu-redo = やり直し
menu-copy = コピー
menu-cut = 切り取り
menu-paste = 貼り付け
menu-select-all = すべて選択
menu-fold-block = 現在のブロックを折りたたむ
menu-unfold-all = すべて開く
menu-save = 保存
menu-close-tab = タブを閉じる

# Helix キーバインドの説明。
hx-file = ファイルを開く…
hx-buffers = タブを切り替え…
hx-yank = クリップボードへコピー
hx-paste = クリップボードから貼り付け
hx-close-list = この一覧を閉じる
hx-goto-start = ファイルの先頭へ
hx-goto-end = ファイルの末尾へ
hx-line-start = 行頭へ
hx-line-end = 行末へ
hx-first-nonspace = 最初の空白以外の文字へ
hx-match = 対応する括弧へ
hx-surround-add = 選択範囲を囲む
hx-surround-remove = 囲みを削除
hx-surround-replace = 囲みを置き換え
hx-select-inside = 括弧の内側を選択
hx-select-around = 括弧ごと選択

# 保存。
save-not-text = このファイルはテキストではないため、保存する内容がありません
save-not-loaded = このファイルはまだ読み込まれていません。読み込んでから保存してください
save-archive-member = 圧縮ファイルの中の項目なので、単独では保存できません
save-changed-on-disk = ファイルはディスク上で変更されています。もう一度保存すると外部の変更を上書きします
save-done = { $path } を保存しました
save-settings-reloaded = 設定を読み込み直しました
save-failed = 保存できませんでした：{ $error }
save-untitled = 無題
save-as-failed = 名前を付けて保存できませんでした：{ $error }

# 未保存の変更と読み取り専用表示。
unsaved-title = 未保存の変更があります
unsaved-in-archive = 圧縮ファイル内
unsaved-cost-window = ウィンドウを閉じると、この { $count } 個のファイルの変更が失われます。
unsaved-cost-tab = このタブを閉じると変更が失われます。
unsaved-save-all = すべて保存 (S)
unsaved-save = 保存 (S)
unsaved-dont-save = 保存しない (D)
unsaved-cancel = キャンセル (Esc)
readonly-refused = { $reason }：編集するには左側の設定を編集できるものに切り替えてください
readonly-big = 大きなファイルのため読み取り専用で開きました
readonly-view = この表示は読み取り専用です
readonly-big-chip = 大きなファイル（{ $megabytes } MB）を読み取り専用で開いています · 編集するには右側の設定をクリック

# ウィンドウのボタンとタブのメニュー。
win-close-app = プログラムを閉じる（すべてのタブが閉じます）
win-maximize = 最大化 / 元に戻す
win-minimize = 最小化
tab-rename = 名前を変更
tab-copy-path = ファイルのアドレスをコピー
tab-path-hint = 右クリックでコピー
tab-close = 閉じる

# JSON、画像、モードの行、リンク、拡大縮小。
json-bad-at = { $line } 行 { $column } 列：{ $reason }
json-more-hidden = … 残り { $hidden } 項目は未展開
json-copy-path = パスをコピー
json-copy-value = 値をコピー
pic-image = 画像
pic-caption = 説明
pic-caption-hint = 画像の説明文
pic-url = 場所
pic-url-hint = 画像ファイルのパスまたは URL
dialog-replace = 置換
dialog-insert = 挿入
dialog-cancel = キャンセル
strip-mode-normal = 通常
strip-mode-extend = 拡張
strip-mode-insert = 挿入
strip-mode-hint = キーバインド：Helix、{ $name }モード。i で挿入、Esc で通常。ヘルプ → ショートカットを参照
strip-crlf-hint = クリックで改行コードを切り替え
strip-config-hint = クリックして設定を選ぶ
side-link = リンク
side-text = 表示する文字
side-url = 場所
side-url-hint = 既存のウェブページへのリンク
zoom-hint = 現在の拡大率：100% は画像の 1 ピクセルが 1 ポイント
zoom-out = 縮小。1 回で 4 分の 1、最小 10%
zoom-in = 拡大。1 回で 4 分の 1、最大 400%
zoom-fit = 元の大きさ
zoom-fit-hint = 100% に戻す：画像の 1 ピクセルが 1 ポイント

# ファイル、バックアップ、セッションの通知。
notice-link-missing = リンク先のファイルがありません：{ $path }
notice-shortcut-missing = ショートカット先がありません：{ $path }
notice-shortcut-unreadable = このショートカットのリンク先を読めません：{ $path }
notice-folder-opened = フォルダーを開きました
notice-renamed = { $name } に名前を変更しました
notice-rename-failed = 名前を変更できませんでした：{ $error }
notice-rename-exists = 移動先のファイルが既に存在するため、上書きしませんでした。
notice-restored-backup = クラッシュ時のバックアップから { $path } を復元しました
notice-restored-buffers = 未保存のバッファーを { $count } 個復元しました
tab-untitled = 無題
tab-restored-buffer = 復元したバッファー
tab-restored-origin = 復元：{ $origin }
skip-dirty = 未保存の変更あり
skip-unreadable = 読み取れません
skip-not-text = テキストではありません
session-over-limit = { $max } 個の上限を { $over } 個超えています
session-missing-files = { $missing } 個のタブのファイルがもうありません
session-some-lost = 前回のセッションから { $count } 個のタブが失われました：{ $list }
list-sep = { "、" }

# パネル、検索バー、バイナリのページ、ソフトウェア描画の通知。
outline-close = 閉じる
outline-contents = 目次
outline-title = シンボルのアウトライン · { $count } 項目
outline-empty = このファイルには一覧できる宣言がありません
outline-line = { $line } 行
find-hint = フォルダー内を検索
find-scanning = { $count } 箇所一致 · 検索中…
find-none = 内容にもファイル名にも「{ $query }」はありません
find-done = { $count } 箇所一致 · { $files } 個のファイル
binary-title = このファイルはバイナリのようです
binary-not-text = 中身のバイトが文字ではないため、ここに編集できるものはありません。
binary-hint = 16 進でバイトを見るか、表示できる設定に切り替えてください。
binary-hex = 16 進で見る
binary-pick = 設定を選択…
notice-no-settings-file = この PC には開ける設定ファイルがありません
notice-software-render = グラフィックドライバーが使えないため、WARP によるソフトウェア描画で動いています（低速）。--software または renderer = software に変更できます

# ツールのラベル、クイックオープン、ドロップ、置換、表の形の行。
family-mono = 等幅
family-serif = セリフ
family-sans = サンセリフ
family-custom = システムフォント
tool-goto = 行へ移動
tool-find = 検索
tool-wrap = 折り返し
quick-title = クイックオープン
quick-hint = ファイル名を入力…
quick-none = 一致するファイルはありません　·　Esc で閉じる
quick-keys = ↑↓ 選択　·　Enter で開く　·　Esc で閉じる
drop-one = 離すとこのファイルを開きます
drop-many = 離すとこの { $count } 個のファイルを開きます
drop-opened-one = ドロップされたファイルを開きました
drop-opened-many = ドロップされた { $count } 個のファイルを開きました
rename-hint = 新しいファイル名を入力して Enter（Esc でキャンセル）
notice-read-only-view = 読み取り専用表示：編集できる設定に切り替えてください
notice-no-zoom = 現在の設定には調整できる拡大率がありません
replace-one-left = 1 箇所を置換しました · 残り { $left }
replace-count = { $count } 箇所を置換しました
replace-all-done = { $count } 箇所をすべて置換しました
find-file-lines = ファイルは { $lines } 行しかありません
csv-shape = { $rows } 行 × { $columns } 列
csv-shape-truncated = { $rows } 行 × { $columns } 列（先頭 { $max } 行のみ表示）
csv-editing-cell = 　·　このセルを編集中。Enter で確定、Esc でキャンセル
csv-cell-at = 　·　{ $row } 行 { $column } 列、Ctrl+C でコピー
tool-tip = { $name }（{ $keys }）
notice-external-changed = { $count } 個のタブがディスク上で変更されました。保存すると外部の変更を上書きします
notice-reloaded-external = 外部で変更された { $count } 個のファイルを読み込み直しました
find-regex-partial = 正規表現：先頭 { $mb } MB を検索しました。Enter で全体を検索
notice-bad-regex = 正規表現が正しくありません：{ $error }
enc-binary = バイナリ
enc-lossy = UTF-8（損失あり）
page-zoom = 拡大 %
svg-in-archive = アーカイブ内の SVG はまだ表示できません
svg-failed = SVG を表示できませんでした：{ $error }
image-in-archive = アーカイブ内の画像はまだ表示できません
hex-empty = このファイルは空です
hex-unreadable = このバイト列を読めません：{ $error }
md-link-text = リンクの文字
md-column-header = 列{ $n }
open-missing = { $path } を開けません：ファイルがありません
shell-no-window = ウィンドウを開けません：{ $error }
shell-no-surface = このウィンドウはソフトウェア描画では使えません：{ $error }
save-failed-unsaved = { $name } を保存できませんでした。ウィンドウは閉じていません
save-failed-reason = { $name } を保存できません：{ $reason }。ウィンドウは閉じていません
editable-now = 編集できるようになりました：全体を読み込み { $mb } MB（約 { $ms } ms、約 { $mem } MB のメモリ）
fold-marker = ⋯ { $hidden } 行
member-unreadable = この項目を読めません：{ $error }
busy-reflow = 組み直し中 { $done } / { $rows } 行
busy-layout = レイアウトを調整しています…
busy-loading = 全体を読み込み { $mb } MB · { $pct }%
complete-symbol = シンボル
complete-word = 単語
complete-keyword = キーワード
recent-empty = （まだファイルを開いていません）
shortcuts = ショートカット
probe-compile = 問い合わせをコンパイルできません：{ $error }
rename = 名前を変更
rename-enter = 名前を変更 (Enter)
cancel-esc = キャンセル (Esc)
window-moved = { $byte } バイト付近へウィンドウを移動しました（大きなファイルはウィンドウ単位で編集し、行移動や検索で自動的に動きます）
frame-skipped = 内部エラー：このフレームを飛ばしました（詳細は %TEMP%\silens-panic.log）

config-default = 既定
config-readonly = 読み取り専用
config-table = 表
config-hex = 16 進
config-image = 画像
aspect-render = 読み取り専用
aspect-edit = 編集
json-parse-failed = JSON を解析できません：{ $error }
outline-untitled = 無題
md-code-language = 言語

# The line-ending and character-count parts of the status strip.
strip-eol-hint = クリックして改行コードを選ぶ
strip-eol-crlf = Windows（CRLF）
strip-eol-lf = Unix（LF）
status-chars = { $count } 文字
strip-encoding-hint = クリックして文字コードを選ぶ
status-encoding-read = { $name } として読み直しました
status-encoding-save-as = 編集中のため、保存時に { $name } を使います

# Settings page
settings-title = 設定
settings-switch-on = オン
settings-switch-off = オフ
settings-group-appearance = 外観
settings-group-editor = エディター
settings-group-window = ウィンドウ
settings-group-keys = キーボード
settings-group-session = セッション
settings-group-configuration = 設定
settings-search = 設定を検索
settings-reload = 設定を再読み込み
settings-restore = 既定の設定に戻す
settings-reset-one = 既定値に戻す
settings-restore-confirm = すべての設定を現在の表示言語の既定値に戻しますか？現在の settings.conf は settings.conf.bak として一度だけ保存されます。未保存のドキュメントは変更されません。
settings-restore-yes = 既定値に戻す
settings-reloaded = 設定を再読み込みしました
settings-reload-failed = 設定を再読み込みできません。以前の設定のままです
settings-save-invalid = 設定は保存されていません。下のエラーを修正してください
settings-file-changed = 設定ファイルがディスク上で変更されました。「設定を再読み込み」をクリックすると適用されます。
settings-restored = 設定を既定値に戻しました
settings-indentation = インデント
settings-tab-width = タブ幅
settings-indent-tabs = スペースの代わりにタブを挿入
settings-renderer = レンダラー
settings-restart-note = レンダラーは次回起動時に反映されます。
view-theme-light = ライト
view-theme-dark = ダーク
config-outline = アウトライン
menu-file-reload_settings = 設定を再読み込み
menu-file-restore_defaults = 既定の設定に戻す
view-mica = Mica の背景
view-theme-name = テーマパック
view-font-file = 書体ファイル
view-sidebar-open = サイドバーを表示
view-sidebar-width = サイドバーの幅
view-tools = ツールバーのボタン

settings-font-file-hint = フォントファイル（.ttf / .otf）
settings-number-range = { $min } から { $max } の間の数値を入力してください。
settings-number-whole = { $min } から { $max } の間の整数を入力してください。
settings-pick-file = ファイルを選択…
settings-pick-folder = フォルダーを選択…
settings-font-file-filter = フォント（*.ttf;*.otf）
settings-note-appearance = 変更は保存すると反映されます。テーマは、ライトまたはダークを選ぶまでシステムに従います。
settings-note-editor = ここでは、折り返し・インデント・大きなファイルなど、文書の表示と編集の方法を設定します。
settings-note-window = 言語、サイドバー、ウィンドウの外観は、次回起動時のために記憶されます。
settings-note-keys = ショートカットは文書にフォーカスがあるときに有効です。変更後は**保存**してください。複数の組み合わせはカンマで区切ります。
settings-guide = 詳しくは[はじめに](https://github.com/5-6-1/silens/blob/main/README.md)、[ドキュメント](https://github.com/5-6-1/silens/blob/main/docs/README.md)をご覧いただくか、[問題を報告](https://github.com/5-6-1/silens/issues)してください。
settings-line-error = { $line } 行目: { $message }
settings-required-missing = 必須設定がありません：{ $name }

# Shortcut recorder
settings-shortcut-record = 記録
settings-shortcut-clear = クリア
settings-shortcut-listening = キーの組み合わせを押してください… Esc でキャンセル
settings-shortcut-conflict = { $name } にも割り当てられています。
settings-shortcut-replace = 置き換える
settings-shortcut-cancel = キャンセル
