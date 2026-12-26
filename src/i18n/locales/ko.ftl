# 메뉴 모음. 키 이름은 `영역-것`, 끝에 붙은 `_hint` 는 마우스를 올렸을 때의 설명이지 이름표가 아니다.

menu-outline = 개요
menu-sidebar_hint = 사이드바({ $shortcut })
menu-file = 파일
menu-file-new = 새로 만들기
menu-file-rename = 이 탭 이름 바꾸기…
menu-file-open = 파일 열기…
menu-file-open_folder = 폴더 열기…
menu-file-open_settings = 설정 파일 열기…
menu-file-recent = 최근 항목
menu-file-save = 저장
menu-file-save_as = 다른 이름으로 저장…
menu-file-close_tab = 탭 닫기
menu-file-quit = 끝내기
menu-edit = 편집
menu-edit-undo = 실행 취소
menu-edit-redo = 다시 실행
menu-edit-select_all = 모두 선택
menu-edit-find = 찾기 / 바꾸기
menu-edit-goto = 줄로 이동
menu-view = 보기
menu-help_hint = 바로 가기 키(F1)

view-language = 표시 언어
view-language-auto = 시스템 설정 따르기

notices-title = 메시지 기록 · { $count }개

status-ready = 준비됨
status-rows = { $total }줄
status-items = { $count }개 항목
status-wrap-index = 줄 바꿈 색인 { $percent }%
status-search = 찾는 중 { $percent }%
status-index = 색인 만드는 중 { $percent }%
status-unsaved = 저장 안 됨
status-read-only = 읽기 전용
status-large-file = 큰 파일
status-tabs = 탭 { $count }개
status-rtl = RTL
status-disk = 디스크 { $disk } B
status-load = 전체 읽는 중 { $mb } MB · { $pct }%
status-needs-crlf = 줄 끝: CRLF(저장하면 반영)
status-needs-lf = 줄 끝: LF(저장하면 반영)
status-read-only-window = 읽기 전용 보기: 읽어 들인 부분만 남깁니다
status-config = 설정: { $name }
page-archive = 압축 파일
page-binary = 이진 파일
page-text = 텍스트
empty-title = 파일이나 폴더 열기
empty-subtitle = 일반 텍스트 작업 공간 · 보기와 편집을 언제든 전환
empty-open-file = 파일 열기…
empty-open-folder = 폴더 열기…
empty-pick-left = 왼쪽에서 파일을 고르세요

# 글꼴 창과 글꼴 고르기.
font-sheet-title = 글꼴
font-none = (고르지 않음)
font-choose = 글꼴 고르기…
font-sheet-count = 글꼴 고르기 · { $count }개 사용 가능
font-search = 글꼴 이름 찾기
font-none-available = 쓸 수 있는 글꼴이 없습니다
font-not-installed = 이 PC 에 { $name } 글꼴이 없습니다
font-picked-none = 고르지 않음
font-sample = Aa 0123 한글 견본

# 줄로 이동 카드와 디스크 충돌 줄.
goto-title = 줄로 이동
goto-line = 줄 번호
goto-go = 이동
goto-bad = 0 보다 큰 줄 번호를 입력하세요
goto-jumped = { $line } 줄로 이동했습니다
goto-jumped-renderer = { $line } 줄로 이동했습니다(표시 설정이 처리)
goto-jumped-unsupported = { $line } 줄: 지금 표시 설정은 줄로 이동할 수 없습니다
conflict-title = { $name } 파일이 디스크에서 바뀌었습니다. 이 탭에는 저장하지 않은 변경이 있습니다
conflict-keep = 내 것 유지
conflict-reload = 디스크에서 다시 읽기
conflict-reloaded = 디스크에 있는 판을 다시 읽었습니다

# 찾기 막대.
find-browser = 브라우저에서 찾기
find-count = { $at }/{ $total } · { $percent }%
find-collapse = 바꾸기 접기
find-expand = 바꾸기 펴기
find-what = 찾을 내용
find-with = 바꿀 내용
find-replace = 바꾸기
find-replace-all = 모두 바꾸기
find-previous = 이전
find-next = 다음
find-close = 닫기
find-regex = 정규식
find-regex-hint = 입력한 내용을 .* 식으로 해석합니다
find-whole-word = 단어 단위로 찾기
find-case = 대/소문자 구분

# 바로 가기 키 목록. 표에 있는 것은 카탈로그 키 이름이라 코드와 어긋나지 않습니다.
shortcut-sec-file = 파일
shortcut-sec-edit = 편집
shortcut-sec-view = 보기
shortcut-sec-helix = 모드 키(키 바인딩: Helix)
shortcut-open-file = 파일 열기
shortcut-open-by-name = 이름으로 열기
shortcut-new-untitled = 제목 없는 새 탭
shortcut-save = 저장
shortcut-close-tab = 탭 닫기
shortcut-next-tab = 다음 탭
shortcut-rename-tab = 이 탭 이름 바꾸기
shortcut-undo = 실행 취소
shortcut-redo = 다시 실행
shortcut-select-all = 모두 선택
shortcut-select-all-keys = 모두 선택
shortcut-indent = 들여쓰기 / 내어쓰기
shortcut-find = 찾기
shortcut-find-replace = 찾아서 바꾸기
shortcut-goto = 줄로 이동
shortcut-toggle-mode = 보기 / 편집
shortcut-sidebar = 사이드바
shortcut-zoom = 확대 / 축소
shortcut-zoom-reset = 원래 크기
shortcut-this-sheet = 이 창
# 영어 표와 같은 키: `shortcut-escape`, `shortcut-counts` 도 아래에 있다
shortcut-hjkl = 왼쪽 아래 위 오른쪽(한 칸씩 선택을 넓힘)
shortcut-word-motion = 다음 단어 첫 자 / 이전 단어 첫 자 / 단어 끝까지 선택
shortcut-line-ends = 줄 처음 / 줄 끝 / 첫 공백 아닌 글자
shortcut-file-ends = 파일 처음 / 파일 끝 / 12 줄
shortcut-find-char = 줄 안에서 글자 찾기；반복 / 거꾸로 반복
shortcut-select-line = 줄 전체 선택(이어서 d 를 누르면 줄이 지워짐)
shortcut-delete-yank = 선택 범위 지우기 / 바꾸기 / 복사
shortcut-visual-mode = 선택 모드: 움직임은 넓히기만 합니다
shortcut-paste = 선택 범위 뒤 / 앞에 붙여넣기
shortcut-insert = 선택 범위 앞 / 뒤 / 줄 처음 / 줄 끝에 넣기
shortcut-open-line = 아래 / 위에 새 줄을 열어 넣기
shortcut-undo-redo = 실행 취소 / 다시 실행
shortcut-escape = 일반 모드로 돌아가기(한 글자 선택)
shortcut-counts = 숫자는 반복 횟수나 줄 번호

# 보기 창.
view-font = 글꼴
view-size = 글자 크기
view-brightness = 페이지 밝기
view-outline = 기호 개요
view-settings-outline = 설정 페이지 개요
view-history = 메시지 기록
view-wrap = 줄 바꿈
view-fold = 이 블록 접기 / 펴기
view-unfold-all = 모두 펴기
view-large-file = 큰 파일도 통째로 읽기
view-theme = 테마
view-theme-system = 시스템 설정 따르기
view-keymode = 키 바인딩
view-keymode-normal = 일반
view-keymode-helix-hint = 키 바인딩: Helix(i 로 넣기, Esc 로 일반)
view-keymode-normal-hint = 키 바인딩: 일반
view-on-top = 항상 위에

# 메시지 기록.
notice-clear = 지우기
notice-empty = 아직 메시지가 없습니다
notice-copied = 이 메시지를 복사했습니다
notice-copied-path = 파일 주소를 복사했습니다
notice-copy-one = 이 메시지 복사
notice-level-error = 오류
notice-level-info = 알림
notice-ago-now = 방금
notice-ago-seconds = { $count }초 전
notice-ago-minutes = { $count }분 전
notice-ago-hours = { $count }시간 전
status-read-only-size = { $readonly } · { $large }({ $mb } MB)

# 폴더 전체에서 바꾸기.
replace-with = 바꿀 내용
replace-all = 모두 바꾸기
replace-all-hint = 찾은 것을 모두 위 글자로 바꿉니다. 짐작하지 않습니다
replace-bad-query = 찾기 식에 오류가 있습니다: { $error }
replace-nothing = 바꿀 곳이 없습니다
replace-nothing-skipped = 파일 { $files }개를 건너뛰었습니다. 바꿀 곳이 없습니다
replace-skipped-file = { $name }({ $reason })
replace-dialog-title = 모두 바꾸기
replace-summary = 파일 { $files }개에서 { $places }곳의 “{ $query }” 를 “{ $with }” 로 바꿉니다
replace-per-file = · { $name }: { $count }곳
replace-more-files = ……그 밖에 파일 { $files }개
replace-over-limit = 찾은 파일이 200개를 넘었습니다. 이번에는 앞 200개만 바꿉니다
replace-skipped-line = { $line } 을(를) 건너뛰었습니다
replace-irreversible = 쓴 뒤에 한꺼번에 되돌릴 수 없습니다. 열려 있고 저장하지 않은 변경이 있는 파일은 건너뛰었습니다
replace-go = 바꾸기
replace-cancel = 취소
replace-done = 파일 { $files }개를 바꿨습니다
replace-failed = 파일 { $files }개를 쓰지 못했습니다. 처음은 { $name }: { $reason }

# 테마와 구문 팩.
pack-bad-json = 올바른 JSON 이 아닙니다: { $error }
pack-not-object = 팩의 맨 위는 객체여야 합니다
pack-needs-name = 팩에 name 이 필요합니다
pack-field-object = { $field } 는 객체여야 합니다
pack-field-text = { $field }.{ $file } 는 텍스트여야 합니다
pack-unreadable = 이 팩을 읽을 수 없습니다: { $error }
pack-no-root = 설정 파일이 있는 곳을 찾을 수 없습니다
pack-shipped = { $file } 은(는) 프로그램에 들어 있으므로 팩으로 덮어쓸 수 없습니다
pack-cannot-create = { $folder } 을(를) 만들 수 없습니다: { $error }
pack-cannot-write = { $file } 에 쓸 수 없습니다: { $error }
pack-cannot-record = 이 팩을 기록할 수 없습니다: { $error }
pack-imported = { $name } 을(를) 읽었습니다: 프리셋 { $presets }개, 구문 { $syntaxes }개
pack-missing = 그런 팩이 없습니다: { $name }
pack-cannot-write-to = { $path } 에 쓸 수 없습니다: { $error }
pack-cannot-delete = 이 팩을 지울 수 없습니다: { $error }

# Markdown 편집 도구 모음.
md-link = 링크
md-link-hint = 선택 범위를 링크로 만듭니다(Ctrl+K)
md-body = 본문
md-heading = 제목 { $level }
md-bullets = 글머리표 목록
md-numbered = 번호 목록
md-task-toggle = 할 일 표시 바꾸기
md-link-menu = 링크…
md-table = 표
md-insert-table = { $rows } 행 × { $cols } 열 표 넣기
md-table-size = { $rows } 행 × { $cols } 열
md-row-below = 아래에 행 추가
md-row-remove = 이 행 지우기
md-col-left = 왼쪽에 열 추가
md-col-remove = 이 열 지우기
md-align-left = 왼쪽 맞춤
md-align-center = 가운데 맞춤
md-align-right = 오른쪽 맞춤
md-reflow = 지금 파일 내용으로 페이지를 다시 짭니다

# 본문 오른쪽 클릭 메뉴.
menu-undo = 실행 취소
menu-redo = 다시 실행
menu-copy = 복사
menu-cut = 잘라내기
menu-paste = 붙여넣기
menu-select-all = 모두 선택
menu-fold-block = 이 블록 접기
menu-unfold-all = 모두 펴기
menu-save = 저장
menu-close-tab = 탭 닫기

# Helix 키 설명.
hx-file = 파일 열기…
hx-buffers = 탭 전환…
hx-yank = 클립보드로 복사
hx-paste = 클립보드에서 붙여넣기
hx-close-list = 이 목록 닫기
hx-goto-start = 파일 처음으로
hx-goto-end = 파일 끝으로
hx-line-start = 줄 처음으로
hx-line-end = 줄 끝으로
hx-first-nonspace = 첫 공백 아닌 글자로
hx-match = 짝이 맞는 괄호로
hx-surround-add = 선택 범위를 감싸기
hx-surround-remove = 감싼 것을 지우기
hx-surround-replace = 감싼 것을 바꾸기
hx-select-inside = 괄호 안쪽 선택
hx-select-around = 괄호까지 선택

# 저장.
save-not-text = 이 파일은 텍스트가 아니라서 저장할 내용이 없습니다
save-not-loaded = 이 파일은 아직 다 읽지 않았습니다. 다 읽은 뒤에 저장하세요
save-archive-member = 압축 파일 안의 항목이라 따로 저장할 수 없습니다
save-changed-on-disk = 파일이 디스크에서 바뀌었습니다. 다시 저장하면 그 바깥 변경을 덮어씁니다
save-done = { $path } 을(를) 저장했습니다
save-settings-reloaded = 설정을 다시 읽었습니다
save-failed = 저장하지 못했습니다: { $error }
save-untitled = 제목 없음
save-as-failed = 다른 이름으로 저장하지 못했습니다: { $error }

# 저장하지 않은 변경과 읽기 전용 보기.
unsaved-title = 저장하지 않은 변경이 있습니다
unsaved-in-archive = 압축 파일 안
unsaved-cost-window = 창을 닫으면 이 파일 { $count }개의 변경이 사라집니다.
unsaved-cost-tab = 이 탭을 닫으면 변경이 사라집니다.
unsaved-save-all = 모두 저장(S)
unsaved-save = 저장(S)
unsaved-dont-save = 저장 안 함(D)
unsaved-cancel = 취소(Esc)
readonly-refused = { $reason }: 편집하려면 왼쪽에서 편집할 수 있는 설정으로 바꾸세요
readonly-big = 파일이 커서 읽기 전용으로 열었습니다
readonly-view = 이 보기는 읽기 전용입니다
readonly-big-chip = 큰 파일({ $megabytes } MB)을 읽기 전용으로 열었습니다 · 편집하려면 오른쪽 설정을 클릭

# 창 단추와 탭 메뉴.
win-close-app = 프로그램 닫기(모든 탭이 닫힙니다)
win-maximize = 최대화 / 이전 크기로
win-minimize = 최소화
tab-rename = 이름 바꾸기
tab-copy-path = 파일 주소 복사
tab-path-hint = 마우스 오른쪽 버튼을 눌러 복사
tab-close = 닫기

# JSON, 그림, 모드 줄, 링크, 확대/축소.
json-bad-at = { $line } 줄 { $column } 칸: { $reason }
json-more-hidden = … 남은 { $hidden }개 항목은 펴지 않음
json-copy-path = 경로 복사
json-copy-value = 값 복사
pic-image = 그림
pic-caption = 설명
pic-caption-hint = 그림이 무엇을 보여 주는지
pic-url = 위치
pic-url-hint = 그림 파일의 경로나 인터넷 주소
dialog-replace = 바꾸기
dialog-insert = 넣기
dialog-cancel = 취소
strip-mode-normal = 일반
strip-mode-extend = 확장
strip-mode-insert = 넣기
strip-mode-hint = 키 바인딩: Helix, { $name } 모드. i 로 넣기, Esc 로 일반. 도움말 → 바로 가기 키 참고
strip-crlf-hint = 클릭하면 줄 끝 문자를 바꿉니다
strip-config-hint = 클릭하여 설정 선택
side-link = 링크
side-text = 보일 글자
side-url = 위치
side-url-hint = 이미 있는 웹 페이지로 가는 링크
zoom-hint = 지금 배율: 100% 는 그림 1 픽셀이 1 포인트
zoom-out = 축소. 한 번에 4분의 1, 최소 10%
zoom-in = 확대. 한 번에 4분의 1, 최대 400%
zoom-fit = 원래 크기
zoom-fit-hint = 100% 로 돌아가기: 그림 1 픽셀이 1 포인트

# 파일, 백업, 세션 알림.
notice-link-missing = 링크가 가리키는 파일이 없습니다: { $path }
notice-shortcut-missing = 바로 가기가 가리키는 곳이 없습니다: { $path }
notice-shortcut-unreadable = 이 바로 가기가 가리키는 곳을 읽을 수 없습니다: { $path }
notice-folder-opened = 폴더를 열었습니다
notice-renamed = { $name } (으)로 이름을 바꿨습니다
notice-rename-failed = 이름을 바꾸지 못했습니다: { $error }
notice-rename-exists = 대상 파일이 이미 있어 덮어쓰지 않았습니다.
notice-restored-backup = 비정상 종료 때의 백업에서 { $path } 을(를) 되살렸습니다
notice-restored-buffers = 저장하지 않은 버퍼 { $count }개를 되살렸습니다
tab-untitled = 제목 없음
tab-restored-buffer = 되살린 버퍼
tab-restored-origin = 되살림: { $origin }
skip-dirty = 저장하지 않은 변경 있음
skip-unreadable = 읽을 수 없음
skip-not-text = 텍스트 아님
session-over-limit = 한도 { $max }개를 { $over }개 넘었습니다
session-missing-files = 탭 { $missing }개의 파일이 더는 없습니다
session-some-lost = 지난 세션에서 탭 { $count }개가 사라졌습니다: { $list }
list-sep = { ", " }

# 패널, 찾기 막대, 이진 파일 페이지, 소프트웨어 그리기 알림.
outline-close = 닫기
outline-contents = 목차
outline-title = 기호 개요 · { $count }개 항목
outline-empty = 이 파일에는 나열할 선언이 없습니다
outline-line = { $line } 줄
find-hint = 폴더 안에서 찾기
find-scanning = { $count }곳 맞음 · 찾는 중…
find-none = 본문에도 파일 이름에도 “{ $query }” 가 없습니다
find-done = { $count }곳 맞음 · 파일 { $files }개
binary-title = 이 파일은 이진 파일인 것 같습니다
binary-not-text = 바이트가 글자가 아니라서 여기에서 편집할 것이 없습니다.
binary-hint = 16진수로 바이트를 보거나, 표시할 수 있는 설정으로 바꾸세요.
binary-hex = 16진수로 보기
binary-pick = 설정 고르기…
notice-no-settings-file = 이 PC 에는 열 설정 파일이 없습니다
notice-software-render = 쓸 수 있는 그래픽 드라이버가 없어 WARP 로 소프트웨어 그리기 중입니다(느림). --software 또는 renderer = software 로 바꿀 수 있습니다

# 도구 이름표, 빠른 열기, 끌어 놓기, 바꾸기, 표 모양 줄.
family-mono = 고정폭
family-serif = 세리프
family-sans = 산세리프
family-custom = 시스템 글꼴
tool-goto = 줄로 이동
tool-find = 찾기
tool-wrap = 줄 바꿈
quick-title = 빠른 열기
quick-hint = 파일 이름을 입력…
quick-none = 맞는 파일이 없습니다 · Esc 로 닫기
quick-keys = ↑↓ 고르기 · Enter 로 열기 · Esc 로 닫기
drop-one = 놓으면 이 파일을 엽니다
drop-many = 놓으면 파일 { $count }개를 엽니다
drop-opened-one = 끌어 놓은 파일을 열었습니다
drop-opened-many = 끌어 놓은 파일 { $count }개를 열었습니다
rename-hint = 새 파일 이름을 입력하고 Enter(Esc 로 취소)
notice-read-only-view = 읽기 전용 보기: 편집할 수 있는 설정으로 바꾸세요
notice-no-zoom = 지금 설정에는 조절할 배율이 없습니다
replace-one-left = 1곳을 바꿨습니다 · 남은 { $left }
replace-count = { $count }곳을 바꿨습니다
replace-all-done = { $count }곳을 모두 바꿨습니다
find-file-lines = 파일에는 { $lines }줄밖에 없습니다
csv-shape = { $rows } 행 × { $columns } 열
csv-shape-truncated = { $rows } 행 × { $columns } 열(앞 { $max } 행만 표시)
csv-editing-cell =   ·  이 칸을 고치는 중. Enter 로 확정, Esc 로 취소
csv-cell-at =   ·  { $row } 행 { $column } 열, Ctrl+C 로 복사
tool-tip = { $name }({ $keys })
notice-external-changed = 탭 { $count }개가 디스크에서 바뀌었습니다. 저장하면 바깥 변경을 덮어씁니다
notice-reloaded-external = 바깥에서 바뀐 파일 { $count }개를 다시 읽었습니다
find-regex-partial = 정규식: 앞 { $mb } MB 를 찾았습니다. Enter 로 파일 전체를 찾습니다
notice-bad-regex = 정규식이 올바르지 않습니다: { $error }
enc-binary = 이진
enc-lossy = UTF-8(손실 있음)
page-zoom = 배율 %
svg-in-archive = 압축 파일 안의 SVG 는 아직 보여 줄 수 없습니다
svg-failed = SVG 를 그리지 못했습니다: { $error }
image-in-archive = 압축 파일 안의 그림은 아직 보여 줄 수 없습니다
hex-empty = 이 파일은 비어 있습니다
hex-unreadable = 이 바이트를 읽을 수 없습니다: { $error }
md-link-text = 링크 글자
md-column-header = 열 { $n }
open-missing = { $path } 을(를) 열 수 없습니다: 파일이 없습니다
shell-no-window = 창을 열 수 없습니다: { $error }
shell-no-surface = 이 창은 소프트웨어 그리기로 쓸 수 없습니다: { $error }
save-failed-unsaved = { $name } 을(를) 저장하지 못했습니다. 창은 닫지 않습니다
save-failed-reason = { $name } 을(를) 저장하지 못했습니다: { $reason }. 창은 닫지 않습니다
editable-now = 이제 편집할 수 있습니다: 전체를 읽었습니다 { $mb } MB(약 { $ms } ms, 약 { $mem } MB 메모리)
fold-marker = ⋯ { $hidden }줄
member-unreadable = 이 항목을 읽을 수 없습니다: { $error }
busy-reflow = 다시 짜는 중 { $done } / { $rows } 행
busy-layout = 배치를 조정하는 중…
busy-loading = 전체 읽는 중 { $mb } MB · { $pct }%
complete-symbol = 기호
complete-word = 단어
complete-keyword = 키워드
recent-empty = (아직 연 파일이 없습니다)
shortcuts = 바로 가기 키
probe-compile = 질의를 컴파일할 수 없습니다: { $error }
rename = 이름 바꾸기
rename-enter = 이름 바꾸기(Enter)
cancel-esc = 취소(Esc)
window-moved = { $byte } 바이트 부근으로 창을 옮겼습니다(큰 파일은 창 단위로 편집하며, 줄 이동과 찾기가 알아서 옮깁니다)
frame-skipped = 내부 오류: 이 프레임을 건너뛰었습니다(자세한 내용은 %TEMP%\\silens-panic.log)

config-default = 기본
config-readonly = 읽기 전용
config-table = 표
config-hex = 16진수
config-image = 그림
aspect-render = 읽기 전용
aspect-edit = 편집
json-parse-failed = JSON 을 해석할 수 없습니다: { $error }
outline-untitled = 제목 없음
md-code-language = 언어

# The line-ending and character-count parts of the status strip.
strip-eol-hint = 클릭하여 줄바꿈 선택
strip-eol-crlf = Windows(CRLF)
strip-eol-lf = Unix(LF)
status-chars = { $count }자
strip-encoding-hint = 클릭하여 인코딩 선택
status-encoding-read = { $name }(으)로 다시 읽음
status-encoding-save-as = 편집 중이므로 저장할 때 { $name } 사용

# Settings page
settings-title = 설정
settings-switch-on = 켜기
settings-switch-off = 끄기
settings-group-appearance = 모양
settings-group-editor = 편집기
settings-group-window = 창
settings-group-keys = 키보드
settings-group-session = 세션
settings-group-configuration = 구성
settings-search = 설정 검색
settings-reload = 설정 다시 불러오기
settings-restore = 기본 설정으로 복원
settings-reset-one = 기본값으로 복원
settings-restore-confirm = 모든 설정을 현재 인터페이스 언어의 기본값으로 복원할까요? 현재 settings.conf는 settings.conf.bak으로 한 번 백업됩니다. 저장하지 않은 문서는 그대로 유지됩니다.
settings-restore-yes = 기본값 복원
settings-reloaded = 설정을 다시 불러왔습니다
settings-reload-failed = 설정을 다시 불러오지 못했습니다. 이전 설정을 계속 사용합니다
settings-save-invalid = 설정이 저장되지 않았습니다. 아래 오류를 먼저 수정하세요
settings-file-changed = 디스크의 설정 파일이 변경되었습니다. 설정을 다시 불러오기를 클릭하면 적용됩니다.
settings-restored = 기본 설정으로 복원했습니다
settings-indentation = 들여쓰기
settings-tab-width = 탭 너비
settings-indent-tabs = 공백 대신 탭 삽입
settings-renderer = 렌더러
settings-restart-note = 렌더러는 다시 시작한 후 적용됩니다.
view-theme-light = 밝게
view-theme-dark = 어둡게
config-outline = 개요
menu-file-reload_settings = 설정 다시 불러오기
menu-file-restore_defaults = 기본 설정으로 복원
view-mica = Mica 배경
view-theme-name = 테마 팩
view-font-file = 글꼴 파일
view-sidebar-open = 사이드바 표시
view-sidebar-width = 사이드바 너비
view-tools = 도구 모음 버튼

settings-font-file-hint = 글꼴 파일 (.ttf / .otf)
settings-number-range = { $min }에서 { $max } 사이의 숫자를 입력하세요.
settings-number-whole = { $min }에서 { $max } 사이의 정수를 입력하세요.
settings-pick-file = 파일 선택…
settings-pick-folder = 폴더 선택…
settings-font-file-filter = 글꼴 (*.ttf;*.otf)
settings-note-appearance = 변경 사항은 저장 후 적용됩니다. 테마는 밝게 또는 어둡게를 선택할 때까지 시스템을 따릅니다.
settings-note-editor = 문서의 표시와 편집 방식(줄 바꿈, 들여쓰기, 큰 파일 포함)을 정합니다.
settings-note-window = 언어, 사이드바, 창 모양은 다음 실행을 위해 기억됩니다.
settings-note-keys = 단축키는 문서에 포커스가 있을 때 적용됩니다. 변경한 뒤 **저장**하세요. 여러 조합은 쉼표로 구분합니다.
settings-guide = 도움이 더 필요하신가요? [시작하기](https://github.com/5-6-1/silens/blob/main/README.md), [문서](https://github.com/5-6-1/silens/blob/main/docs/README.md)를 읽거나 [문제를 알려 주세요](https://github.com/5-6-1/silens/issues).
settings-line-error = { $line }번째 줄: { $message }
settings-required-missing = 필수 설정이 없습니다: { $name }

# Shortcut recorder
settings-shortcut-record = 기록
settings-shortcut-clear = 지우기
settings-shortcut-listening = 키 조합을 누르세요… Esc 취소
settings-shortcut-conflict = { $name }에도 할당되어 있습니다.
settings-shortcut-replace = 교체
settings-shortcut-cancel = 취소
