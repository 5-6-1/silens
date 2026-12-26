# 菜单栏。键名用 `区域.事物`；带 `_hint` 后缀的是悬停提示，不是标签。

menu-outline = 目录
menu-sidebar_hint = 侧边栏（{ $shortcut }）
menu-file = 文件
menu-file-new = 新建
menu-file-rename = 重命名标签…
menu-file-open = 打开文件…
menu-file-open_folder = 打开文件夹…
menu-file-open_settings = 打开设置文件…
menu-file-recent = 最近打开
menu-file-save = 保存
menu-file-save_as = 另存为…
menu-file-close_tab = 关闭标签
menu-file-quit = 退出
menu-edit = 编辑
menu-edit-undo = 撤销
menu-edit-redo = 重做
menu-edit-select_all = 全选
menu-edit-find = 查找
menu-edit-goto = 跳行
menu-view = 视图
menu-help_hint = 快捷键（F1）

view-language = 界面语言
view-language-auto = 跟随系统

notices-title = 消息历史 · { $count } 条

status-ready = 就绪
status-rows = { $total } 行
status-items = { $count } 项
status-wrap-index = 折行索引 { $percent }%
status-search = 搜索 { $percent }%
status-index = 索引 { $percent }%
status-unsaved = 未保存
status-read-only = 只读
status-large-file = 大文件
status-tabs = 标签 { $count }
status-rtl = RTL
status-disk = 磁盘 { $disk } B
status-load = 载入整篇 { $mb } MB · { $pct }%
status-needs-crlf = 换行符：CRLF（保存后生效）
status-needs-lf = 换行符：LF（保存后生效）
status-read-only-window = 只读视图：只保留已载入的窗口
status-config = 配置：{ $name }
page-archive = 压缩包
page-binary = 二进制
page-text = 文本
empty-title = 打开一个文件或文件夹
empty-subtitle = 纯文本工作区 · 渲染或编辑，随时切换
empty-open-file = 打开文件…
empty-open-folder = 打开文件夹…
empty-pick-left = 从左侧选择文件

# 字体浮窗与字体选择。
font-sheet-title = 字体
font-none = （未选）
font-choose = 选择字体…
font-sheet-count = 选择字体 · { $count } 种
font-search = 搜索字体名
font-none-available = 没有可用的字体
font-not-installed = 本机没有安装「{ $name }」
font-picked-none = 未选择
font-sample = Aa 0123 中文示例

# 跳行卡片与磁盘冲突条。
goto-title = 跳行
goto-line = 行号
goto-go = 跳转
goto-bad = 请输入一个大于 0 的整数行号
goto-jumped = 跳到第 { $line } 行
goto-jumped-renderer = 跳到第 { $line } 行（由渲染配置处理）
goto-jumped-unsupported = 第 { $line } 行：当前渲染配置不支持按行定位
conflict-title = { $name } 在磁盘上被修改了，本地有未保存的改动
conflict-keep = 保留我的
conflict-reload = 重新载入
conflict-reloaded = 已重新载入磁盘上的版本

# 查找条。
find-browser = 浏览器查找
find-count = { $at }/{ $total } · { $percent }%
find-collapse = 收起替换
find-expand = 展开替换
find-what = 查找内容
find-with = 替换为
find-replace = 替换
find-replace-all = 全部替换
find-previous = 上一个
find-next = 下一个
find-close = 关闭
find-regex = 正则表达式
find-regex-hint = 把查找内容当作 .* 表达式
find-whole-word = 只匹配整词
find-case = 区分大小写

# 快捷键表。表里存的是目录键名，所以这张表不会和代码漂开。
shortcut-sec-file = 文件
shortcut-sec-edit = 编辑
shortcut-sec-view = 视图
shortcut-sec-helix = 模式键（键位 = Helix）
shortcut-open-file = 打开文件
shortcut-open-by-name = 按名字打开
shortcut-new-untitled = 新建未命名
shortcut-save = 保存
shortcut-close-tab = 关闭标签
shortcut-next-tab = 下一个标签
shortcut-rename-tab = 重命名当前标签
shortcut-undo = 撤销
shortcut-redo = 重做
shortcut-select-all = 全选
shortcut-select-all-keys = 全选
shortcut-indent = 缩进 / 反缩进
shortcut-find = 查找
shortcut-find-replace = 查找并替换
shortcut-goto = 跳到行
shortcut-toggle-mode = 渲染 / 编辑
shortcut-sidebar = 侧边栏
shortcut-zoom = 放大 / 缩小
shortcut-zoom-reset = 恢复原大
shortcut-this-sheet = 本窗口
# 与英文表同键：`shortcut-escape`、`shortcut-counts` 也在下面
shortcut-hjkl = 左 下 上 右（每次扩一格选区）
shortcut-word-motion = 选到下一个词首 / 上一个词首 / 词尾
shortcut-line-ends = 行首 / 行尾 / 第一个非空白字符
shortcut-file-ends = 文件首 / 文件尾 / 第 12 行
shortcut-find-char = 行内找字符；重复 / 反向重复
shortcut-select-line = 选中整行（再按 d 删行）
shortcut-delete-yank = 删除 / 修改 / 复制当前选区
shortcut-visual-mode = 选择模式：动作只扩展不重开
shortcut-paste = 粘贴到选区后 / 前
shortcut-insert = 在选区前 / 后 / 行首 / 行尾插入
shortcut-open-line = 在下方 / 上方开新行插入
shortcut-undo-redo = 撤销 / 重做
shortcut-escape = 回到普通模式（一个字符的选区）
shortcut-counts = 数字是次数或行号

# 视图浮窗。
view-font = 字体
view-size = 字号
view-brightness = 页面亮度
view-outline = 符号大纲
view-settings-outline = 设置页大纲
view-history = 消息历史
view-wrap = 自动换行
view-fold = 折叠/展开当前块
view-unfold-all = 展开全部
view-large-file = 大文件自动整份载入
view-theme = 主题
view-theme-system = 跟随系统
view-keymode = 键位
view-keymode-normal = 常规
view-keymode-helix-hint = 键位：Helix（i 插入，Esc 回普通）
view-keymode-normal-hint = 键位：常规
view-on-top = 总在最前

# 消息历史。
notice-clear = 清空
notice-empty = 还没有消息
notice-copied = 已复制这一条消息
notice-copied-path = 已复制文件地址
notice-copy-one = 复制这一条
notice-level-error = 错误
notice-level-info = 提示
notice-ago-now = 刚刚
notice-ago-seconds = { $count } 秒前
notice-ago-minutes = { $count } 分钟前
notice-ago-hours = { $count } 小时前
status-read-only-size = { $readonly } · { $large }（{ $mb } MB）

# 整目录替换。
replace-with = 替换为
replace-all = 全部替换
replace-all-hint = 把搜索到的每一处都改成上面这段文字，一处都不猜
replace-bad-query = 搜索式有误：{ $error }
replace-nothing = 没有可替换的地方
replace-nothing-skipped = { $files } 个文件被跳过，没有可替换的地方
replace-skipped-file = { $name }（{ $reason }）
replace-dialog-title = 替换全部
replace-summary = 把 { $files } 个文件里的 { $places } 处「{ $query }」换成「{ $with }」
replace-per-file = · { $name }：{ $count } 处
replace-more-files = ……还有 { $files } 个文件
replace-over-limit = 搜索到的文件超过 200 个，这次只改前 200 个
replace-skipped-line = 跳过 { $line }
replace-irreversible = 写入后不能整体撤销；打开着且有未保存改动的文件已跳过
replace-go = 替换
replace-cancel = 取消
replace-done = 替换了 { $files } 个文件
replace-failed = { $files } 个文件写不进去，第一个是 { $name }：{ $reason }

# 主题与语法包。
pack-bad-json = 不是合法的 JSON：{ $error }
pack-not-object = 包的最外层应该是一个对象
pack-needs-name = 包需要一个 name
pack-field-object = { $field } 应该是一个对象
pack-field-text = { $field }.{ $file } 应该是一段文本
pack-unreadable = 读不出这个包：{ $error }
pack-no-root = 找不到设置文件所在的位置
pack-shipped = { $file } 是随程序提供的，包不能覆盖它
pack-cannot-create = 建不了 { $folder }：{ $error }
pack-cannot-write = 写不进 { $file }：{ $error }
pack-cannot-record = 记不下这个包：{ $error }
pack-imported = 已导入 { $name }：{ $presets } 个预设，{ $syntaxes } 个语法
pack-missing = 没有这个包：{ $name }
pack-cannot-write-to = 写不进 { $path }：{ $error }
pack-cannot-delete = 删不掉这个包：{ $error }

# Markdown 编辑工具栏。
md-link = 链接
md-link-hint = 把选区变成链接（Ctrl+K）
md-body = 正文
md-heading = 标题 { $level }
md-bullets = 项目符号列表
md-numbered = 编号列表
md-task-toggle = 切换待办勾选
md-link-menu = 链接…
md-table = 表格
md-insert-table = 插入 { $rows } 行 × { $cols } 列
md-table-size = { $rows } 行 × { $cols } 列
md-row-below = 在下方加一行
md-row-remove = 删掉这一行
md-col-left = 在左侧加一列
md-col-remove = 删掉这一列
md-align-left = 左对齐
md-align-center = 居中
md-align-right = 右对齐
md-reflow = 按现在的文件重新排版页面

# 文本上的右键菜单。
menu-undo = 撤销
menu-redo = 重做
menu-copy = 复制
menu-cut = 剪切
menu-paste = 粘贴
menu-select-all = 全选
menu-fold-block = 折叠当前块
menu-unfold-all = 展开全部
menu-save = 保存
menu-close-tab = 关闭标签

# Helix 键位提示。
hx-file = 打开文件…
hx-buffers = 切换标签页…
hx-yank = 复制到剪贴板
hx-paste = 从剪贴板粘贴
hx-close-list = 关闭这份列表
hx-goto-start = 跳到文件开头
hx-goto-end = 跳到文件结尾
hx-line-start = 跳到行首
hx-line-end = 跳到行尾
hx-first-nonspace = 跳到第一个非空白字符
hx-match = 跳到配对的括号
hx-surround-add = 给选区加一层包围
hx-surround-remove = 删掉包围
hx-surround-replace = 换掉包围
hx-select-inside = 选中括号里面
hx-select-around = 连括号一起选中

# 保存。
save-not-text = 这个文件不是文本，没有可保存的内容
save-not-loaded = 这个文件还没读进来，等它载入后再保存
save-archive-member = 这是压缩包里的成员，不能单独保存
save-changed-on-disk = 文件在磁盘上被修改过；再按一次保存将覆盖外部改动
save-done = 已保存 { $path }
save-settings-reloaded = 设置已重新载入
save-failed = 保存失败：{ $error }
save-untitled = 未命名
save-as-failed = 另存失败：{ $error }

# 未保存的修改与只读视图。
unsaved-title = 有未保存的修改
unsaved-in-archive = 压缩包内
unsaved-cost-window = 关闭窗口会丢掉这 { $count } 个文件的修改。
unsaved-cost-tab = 关闭这个标签会丢掉它的修改。
unsaved-save-all = 全部保存 (S)
unsaved-save = 保存 (S)
unsaved-dont-save = 不保存 (D)
unsaved-cancel = 取消 (Esc)
readonly-refused = { $reason }：要编辑请用左边的配置换成可编辑的
readonly-big = 大文件以只读方式打开
readonly-view = 这个视图是只读的
readonly-big-chip = 大文件（{ $megabytes } MB）以只读方式打开 · 需要编辑请点右侧配置

# 窗口按钮与标签菜单。
win-close-app = 关闭程序（所有标签都会关闭）
win-maximize = 最大化 / 还原
win-minimize = 最小化
tab-rename = 重命名
tab-copy-path = 复制文件地址
tab-path-hint = 右键可复制
tab-close = 关闭

# JSON、图片、模式条、链接与缩放。
json-bad-at = 第 { $line } 行第 { $column } 列：{ $reason }
json-more-hidden = … 其余 { $hidden } 项未展开
json-copy-path = 复制路径
json-copy-value = 复制值
pic-image = 图片
pic-caption = 说明
pic-caption-hint = 图片的说明文字
pic-url = 地址
pic-url-hint = 图片文件的路径或网址
dialog-replace = 替换
dialog-insert = 插入
dialog-cancel = 取消
strip-mode-normal = 普通
strip-mode-extend = 扩展
strip-mode-insert = 插入
strip-mode-hint = 键位：Helix，{ $name }模式。i 插入，Esc 回普通；见 帮助 → 快捷键
strip-crlf-hint = 点击切换换行符
strip-config-hint = 点击选择配置
side-link = 链接
side-text = 显示文本
side-url = 地址
side-url-hint = 链接到现有网页
zoom-hint = 现在的缩放比例：100% 是一个图像像素对一个点
zoom-out = 缩小，每次四分之一，最小 10%
zoom-in = 放大，每次四分之一，最大 400%
zoom-fit = 原始大小
zoom-fit-hint = 回到 100%：一个图像像素对一个点

# 文件、备份与会话的提示。
notice-link-missing = 链接指向的文件不存在：{ $path }
notice-shortcut-missing = 快捷方式指向的位置不存在：{ $path }
notice-shortcut-unreadable = 读不出这个快捷方式指向哪里：{ $path }
notice-folder-opened = 已打开文件夹
notice-renamed = 已重命名为 { $name }
notice-rename-failed = 重命名失败：{ $error }
notice-rename-exists = 目标文件已存在，未覆盖。
notice-restored-backup = 已从崩溃备份恢复 { $path }
notice-restored-buffers = 已恢复 { $count } 个未保存的缓冲区
tab-untitled = 未命名
tab-restored-buffer = 恢复的缓冲区
tab-restored-origin = 恢复：{ $origin }
skip-dirty = 有未保存的改动
skip-unreadable = 读不出来
skip-not-text = 不是文本
session-over-limit = { $over } 个标签超出 { $max } 的上限
session-missing-files = { $missing } 个标签的文件已经不在了
session-some-lost = 上次的会话少了 { $count } 个标签：{ $list }
list-sep = { "，" }

# 面板、查找条、二进制页与软件渲染提示。
outline-close = 关闭
outline-contents = 目录
outline-title = 符号大纲 · { $count } 项
outline-empty = 这个文件里没有可列出的声明
outline-line = { $line } 行
find-hint = 在文件夹中搜索
find-scanning = { $count } 处匹配 · 搜索中…
find-none = 内容和文件名里都没有「{ $query }」
find-done = { $count } 处匹配 · { $files } 个文件
binary-title = 这个文件看起来是二进制文件
binary-not-text = 它的字节不是文字，所以这里没有可以编辑的内容。
binary-hint = 可以按十六进制看它的字节，或者换个能渲染它的配置。
binary-hex = 十六进制查看
binary-pick = 选择配置…
notice-no-settings-file = 这台机器上没有设置文件可开
notice-software-render = 显卡驱动不可用，正在用 WARP 软件渲染（很慢）；可改用 --software 或 renderer = software

# 工具标签、快速打开、拖入、替换与表格形状行。
family-mono = 等宽
family-serif = 衬线
family-sans = 无衬线
family-custom = 系统字体
tool-goto = 跳行
tool-find = 查找
tool-wrap = 自动折行
quick-title = 快速打开
quick-hint = 输入文件名…
quick-none = 没有匹配的文件　·　Esc 关闭
quick-keys = ↑↓ 选择　·　Enter 打开　·　Esc 关闭
drop-one = 松开即可打开这个文件
drop-many = 松开即可打开这 { $count } 个文件
drop-opened-one = 已打开拖入的文件
drop-opened-many = 已打开拖入的 { $count } 个文件
rename-hint = 输入新文件名，回车确认（Esc 取消）
notice-read-only-view = 只读视图：先切到可编辑的配置
notice-no-zoom = 当前配置没有可调的缩放
replace-one-left = 已替换 1 处 · 剩余 { $left }
replace-count = 已替换 { $count } 处
replace-all-done = 已全部替换 { $count } 处
find-file-lines = 文件只有 { $lines } 行
csv-shape = { $rows } 行 × { $columns } 列
csv-shape-truncated = { $rows } 行 × { $columns } 列（只显示前 { $max } 行）
csv-editing-cell = 　·　正在改这一格，Enter 确认，Esc 取消
csv-cell-at = 　·　第 { $row } 行第 { $column } 列，Ctrl+C 复制
tool-tip = { $name }（{ $keys }）
notice-external-changed = { $count } 个标签在磁盘上被修改；保存会覆盖外部改动
notice-reloaded-external = 已重新载入 { $count } 个被外部修改的文件
find-regex-partial = 正则：已搜索前 { $mb } MB，回车搜索全文
notice-bad-regex = 正则无效：{ $error }
enc-binary = 二进制
enc-lossy = UTF-8 有损
page-zoom = 缩放 %
svg-in-archive = 归档内的 SVG 暂不支持渲染
svg-failed = SVG 渲染失败：{ $error }
image-in-archive = 归档内的图片暂不支持显示
hex-empty = 这个文件是空的
hex-unreadable = 读不出这些字节：{ $error }
md-link-text = 链接文本
md-column-header = 列{ $n }
open-missing = { $path } 打不开：文件不存在
shell-no-window = 打不开窗口：{ $error }
shell-no-surface = 这个窗口不能用软件绘制：{ $error }
save-failed-unsaved = { $name } 没有保存成功；窗口没有关闭
save-failed-reason = { $name } 没有保存：{ $reason }；窗口没有关闭
editable-now = 已可编辑：整篇载入 { $mb } MB（约 { $ms } ms，约占用 { $mem } MB 内存）
fold-marker = ⋯ { $hidden } 行
member-unreadable = 读不出这个成员：{ $error }
busy-reflow = 重新排版 { $done } / { $rows } 行
busy-layout = 正在调整版面…
busy-loading = 载入整篇 { $mb } MB · { $pct }%
complete-symbol = 符号
complete-word = 词
complete-keyword = 关键字
recent-empty = （还没有打开过文件）
shortcuts = 快捷键
probe-compile = 查询无法编译：{ $error }
rename = 重命名
rename-enter = 重命名 (Enter)
cancel-esc = 取消 (Esc)
window-moved = 窗口移至 { $byte } 字节附近（大文件按窗口编辑，跳行/查找会自动移动窗口）
frame-skipped = 内部错误：这一帧被跳过（详情见 %TEMP%\silens-panic.log）

config-default = 默认
config-readonly = 只读
config-table = 表格
config-hex = 十六进制
config-image = 图片
aspect-render = 只读
aspect-edit = 编辑
json-parse-failed = JSON 解析失败：{ $error }
outline-untitled = 无标题
md-code-language = 语言

# The line-ending and character-count parts of the status strip.
strip-eol-hint = 点击选择换行符
strip-eol-crlf = Windows（CRLF）
strip-eol-lf = Unix（LF）
status-chars = { $count } 字
strip-encoding-hint = 点击选择编码
status-encoding-read = 已按 { $name } 重新读取
status-encoding-save-as = 有未保存的修改，保存时使用 { $name }


# Settings page
settings-title = 设置
settings-switch-on = 开
settings-switch-off = 关
settings-group-appearance = 外观
settings-group-editor = 编辑
settings-group-window = 窗口
settings-group-keys = 键盘
settings-group-session = 会话
settings-group-configuration = 配置
settings-search = 搜索设置
settings-reload = 重新加载设置
settings-restore = 恢复默认设置
settings-reset-one = 恢复默认
settings-restore-confirm = 把设置恢复为当前界面语言的默认值？原 settings.conf 会备份为 settings.conf.bak。未保存的文档不受影响。
settings-restore-yes = 恢复默认
settings-reloaded = 已重新加载设置
settings-reload-failed = 重新载入设置失败，仍在使用之前的设置
settings-save-invalid = 设置尚未保存：请先修正下列问题
settings-file-changed = 磁盘上的设置文件已更新。点击“重新加载设置”即可应用。
settings-restored = 已恢复默认设置
settings-indentation = 缩进
settings-tab-width = Tab 宽度
settings-indent-tabs = 插入制表符而不是空格
settings-renderer = 渲染器
settings-restart-note = 渲染器在下次启动时生效
view-mica = 云母背景
view-theme-name = 主题包
view-font-file = 字体文件
view-sidebar-open = 显示侧栏
view-sidebar-width = 侧栏宽度
view-tools = 工具栏按钮
view-theme-light = 浅色
view-theme-dark = 深色
config-outline = 大纲

menu-file-reload_settings = 重新加载设置
menu-file-restore_defaults = 恢复默认设置

settings-font-file-hint = 字体文件（.ttf / .otf）
settings-number-range = 请输入 { $min } 到 { $max } 之间的数字。
settings-number-whole = 请输入 { $min } 到 { $max } 之间的整数。
settings-pick-file = 选择文件…
settings-pick-folder = 选择文件夹…
settings-font-file-filter = 字体（*.ttf;*.otf）
settings-note-appearance = **修改在保存后生效。** 主题在选择 `浅色` 或 `深色` 之前跟随系统。
settings-note-editor = **这些选项决定文档的显示与编辑方式**，包括 `缩进`、工具栏按钮和大文件。
settings-note-window = **侧边栏和窗口外观**会为下次启动保留。
settings-note-keys = 快捷键在文档获得焦点时生效。修改后请**保存**；多个组合键之间用逗号分隔。
settings-guide = 需要更多帮助？查看 [快速上手](https://github.com/5-6-1/silens/blob/main/README.zh-CN.md)、[完整文档](https://github.com/5-6-1/silens/blob/main/docs/README.md)；遇到问题可以[提交反馈](https://github.com/5-6-1/silens/issues)。
settings-line-error = 第 { $line } 行：{ $message }
settings-required-missing = 缺少必填设置：{ $name }

# Shortcut recorder
settings-shortcut-record = 录制
settings-shortcut-clear = 清除
settings-shortcut-listening = 请按下组合键… Esc 取消
settings-shortcut-conflict = 也与 { $name } 冲突。
settings-shortcut-replace = 替换
settings-shortcut-cancel = 取消
