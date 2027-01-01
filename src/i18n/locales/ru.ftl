# Строки меню. Ключи вида `область-что`; суффикс `_hint` — подсказка, а не название.

menu-outline = Структура
menu-sidebar_hint = Боковая панель ({ $shortcut })
menu-file = Файл
menu-file-new = Создать
menu-file-rename = Переименовать вкладку…
menu-file-open = Открыть файл…
menu-file-open_folder = Открыть папку…
menu-file-open_settings = Открыть файл настроек…
menu-file-recent = Недавние
menu-file-save = Сохранить
menu-file-save_as = Сохранить как…
menu-file-close_tab = Закрыть вкладку
menu-file-quit = Выход
menu-edit = Правка
menu-edit-undo = Отменить
menu-edit-redo = Повторить
menu-edit-select_all = Выделить все
menu-edit-find = Найти / Заменить
menu-edit-goto = Перейти к строке
menu-view = Вид
menu-help_hint = Сочетания клавиш (F1)

view-language = Язык интерфейса
view-language-auto = Как в системе

# Русский требует четырёх форм: 1 сообщение, 2 сообщения, 5 сообщений, а 0 идут как «много».
notices-title = { $count ->
    [one] Журнал сообщений · { $count } сообщение
    [few] Журнал сообщений · { $count } сообщения
    [many] Журнал сообщений · { $count } сообщений
   *[other] Журнал сообщений · { $count } сообщения
}

status-ready = Готово
status-rows =
    { $total ->
        [one] { $total } строка
        [few] { $total } строки
        [many] { $total } строк
       *[other] { $total } строки
    }
status-items =
    { $count ->
        [one] { $count } элемент
        [few] { $count } элемента
        [many] { $count } элементов
       *[other] { $count } элемента
    }
status-wrap-index = Перенос: индекс { $percent } %
status-search = Поиск { $percent } %
status-index = Индексация { $percent } %
status-unsaved = Не сохранено
status-read-only = Только чтение
status-large-file = Большой файл
status-tabs =
    { $count ->
        [one] { $count } вкладка
        [few] { $count } вкладки
        [many] { $count } вкладок
       *[other] { $count } вкладки
    }
status-rtl = RTL
status-disk = На диске { $disk } Б
status-load = Загружается целиком { $mb } МБ · { $pct } %
status-needs-crlf = Переводы строк: CRLF (применятся при сохранении)
status-needs-lf = Переводы строк: LF (применятся при сохранении)
status-read-only-window = Только чтение: хранится лишь загруженная часть
status-config = Конфигурация: { $name }
page-archive = Архив
page-binary = Двоичный
page-text = Текст
empty-title = Откройте файл или папку
empty-subtitle = Пространство для простого текста · просмотр и правка в любой момент
empty-open-file = Открыть файл…
empty-open-folder = Открыть папку…
empty-pick-left = Выберите файл слева

# Окно шрифтов и выбор шрифта.
font-sheet-title = Шрифт
font-none = (не выбран)
font-choose = Выбрать шрифт…
font-sheet-count = Выбор шрифта · доступно { $count }
font-search = Поиск по названию шрифта
font-none-available = Нет доступных шрифтов
font-not-installed = { $name } здесь не установлен
font-picked-none = не выбран
font-sample = Аа 0123 образец

# Окно «Перейти к строке» и полоса конфликта с диском.
goto-title = Перейти к строке
goto-line = Строка
goto-go = Перейти
goto-bad = Введите номер строки больше 0
goto-jumped = Переход к строке { $line }
goto-jumped-renderer = Переход к строке { $line } (делает отрисовка)
goto-jumped-unsupported = Строка { $line }: этот режим не умеет находить строки
conflict-title = { $name } изменился на диске, а во вкладке есть несохранённые правки
conflict-keep = Оставить мою версию
conflict-reload = Загрузить с диска
conflict-reloaded = Версия с диска загружена

# Панель поиска.
find-browser = Искать в браузере
find-count = { $at }/{ $total } · { $percent } %
find-collapse = Скрыть замену
find-expand = Показать замену
find-what = Найти
find-with = Заменить на
find-replace = Заменить
find-replace-all = Заменить все
find-previous = Предыдущее
find-next = Следующее
find-close = Закрыть
find-regex = Регулярное выражение
find-regex-hint = Читать ввод как шаблон .*
find-whole-word = Только слово целиком
find-case = Учитывать регистр

# Список сочетаний клавиш. Его ключи — ключи каталога, чтобы список не разошёлся с кодом.
shortcut-sec-file = Файл
shortcut-sec-edit = Правка
shortcut-sec-view = Вид
shortcut-sec-helix = Клавиши (раскладка Helix)
shortcut-open-file = Открыть файл
shortcut-open-by-name = Открыть по имени
shortcut-new-untitled = Новая вкладка без имени
shortcut-save = Сохранить
shortcut-close-tab = Закрыть вкладку
shortcut-next-tab = Следующая вкладка
shortcut-rename-tab = Переименовать вкладку
shortcut-undo = Отменить
shortcut-redo = Повторить
shortcut-select-all = Выделить все
shortcut-indent = Сдвинуть вправо / влево
shortcut-find = Найти
shortcut-find-replace = Найти и заменить
shortcut-goto = Перейти к строке
shortcut-toggle-mode = Просмотр / правка
shortcut-sidebar = Боковая панель
shortcut-zoom = Увеличить / уменьшить
shortcut-zoom-reset = Исходный масштаб
shortcut-this-sheet = Это окно
shortcut-hjkl = влево вниз вверх вправо (каждый шаг выделяет шире)
shortcut-word-motion = к началу следующего / предыдущего слова или к его концу
shortcut-line-ends = начало строки / конец строки / первый непробельный символ
shortcut-file-ends = начало файла / конец файла / строка 12
shortcut-find-char = найти символ в строке; повторить / назад
shortcut-select-line = выделить строку целиком (затем d её удалит)
shortcut-delete-yank = удалить / изменить / скопировать выделенное
shortcut-visual-mode = режим выделения: перемещения только расширяют
shortcut-paste = вставить после / до выделения
shortcut-insert = вставить до / после, в начало / конец строки
shortcut-open-line = вставить новую строку ниже / выше
shortcut-undo-redo = отменить / повторить
shortcut-select-all-keys = выделить всё
shortcut-escape = вернуться в обычный режим (выделен один символ)
shortcut-counts = число — это повтор или номер строки

# Окно «Вид».
view-font = Шрифт
view-size = Размер
view-brightness = Яркость страницы
view-outline = Структура
view-settings-outline = Структура настроек
view-history = Журнал сообщений
view-language-services = Языковые службы
view-wrap = Перенос по словам
view-fold = Свернуть / развернуть блок
view-unfold-all = Развернуть всё
view-large-file = Читать большие файлы целиком
view-theme = Тема
view-theme-system = Как в системе
view-keymode = Клавиши
view-keymode-normal = Обычные
view-keymode-helix-hint = Клавиши: Helix (i — вставка, Esc — назад)
view-keymode-normal-hint = Клавиши: обычные
view-on-top = Поверх всех окон

# Журнал сообщений.
notice-clear = Очистить
notice-empty = Сообщений пока нет
notice-copied = Сообщение скопировано
notice-copied-path = Адрес файла скопирован
notice-copy-one = Скопировать это сообщение
notice-level-error = Ошибка
notice-level-info = Сообщение
notice-ago-now = только что
notice-ago-seconds = { $count ->
    [one] { $count } секунду назад
    [few] { $count } секунды назад
    [many] { $count } секунд назад
   *[other] { $count } секунды назад
}
notice-ago-minutes = { $count ->
    [one] { $count } минуту назад
    [few] { $count } минуты назад
    [many] { $count } минут назад
   *[other] { $count } минуты назад
}
notice-ago-hours = { $count ->
    [one] { $count } час назад
    [few] { $count } часа назад
    [many] { $count } часов назад
   *[other] { $count } часа назад
}
status-read-only-size =
    { $readonly } · { $large } ({ $mb } МБ)

# Замена по всей папке.
replace-with = Заменить на
replace-all = Заменить все
replace-all-hint = Заменить каждое вхождение текстом выше; ничего не угадывается
replace-bad-query = Ошибка в шаблоне поиска: { $error }
replace-nothing = Нечего заменять
replace-nothing-skipped = { $files ->
    [one] Один файл пропущен; заменять больше нечего
    [few] { $files } файла пропущены; заменять больше нечего
    [many] { $files } файлов пропущено; заменять больше нечего
   *[other] { $files } файла пропущены; заменять больше нечего
}
replace-skipped-file = { $name } ({ $reason })
replace-dialog-title = Заменить все
replace-summary = { $files ->
    [one] { $places } вхождение «{ $query }» в одном файле станет «{ $with }»
   *[other] { $places } вхождений «{ $query }» в { $files } файлах станут «{ $with }»
}
replace-per-file = · { $name }: { $count ->
    [one] { $count } вхождение
    [few] { $count } вхождения
    [many] { $count } вхождений
   *[other] { $count } вхождения
}
replace-more-files = { $files ->
    [one] …и ещё один файл
    [few] …и ещё { $files } файла
    [many] …и ещё { $files } файлов
   *[other] …и ещё { $files } файла
}
replace-over-limit = Под шаблон подходит больше 200 файлов; изменятся только первые 200
replace-skipped-line = { $line } пропущена
replace-irreversible = Отменить всё разом нельзя; файлы с несохранёнными правками пропущены
replace-go = Заменить
replace-cancel = Отмена
replace-done = { $files ->
    [one] Заменён один файл
    [few] Заменено { $files } файла
    [many] Заменено { $files } файлов
   *[other] Заменено { $files } файла
}
replace-failed = { $files ->
    [one] Не удалось записать файл: { $name }: { $reason }
    [few] Не удалось записать { $files } файла; первый — { $name }: { $reason }
    [many] Не удалось записать { $files } файлов; первый — { $name }: { $reason }
   *[other] Не удалось записать { $files } файла; первый — { $name }: { $reason }
}

# Темы и пакеты грамматик.
pack-bad-json = Неверный JSON: { $error }
pack-not-object = Верхний уровень пакета должен быть объектом
pack-needs-name = У пакета должно быть имя
pack-field-object = «{ $field }» должен быть объектом
pack-field-text = «{ $field }.{ $file }» должен быть текстом
pack-unreadable = Не удалось прочитать пакет: { $error }
pack-no-root = Не удалось найти, где живут настройки
pack-shipped = «{ $file }» входит в программу; пакет не может его перезаписать
pack-cannot-create = Не удалось создать «{ $folder }»: { $error }
pack-cannot-write = Не удалось записать «{ $file }»: { $error }
pack-cannot-record = Не удалось записать пакет: { $error }
pack-imported = { $name } импортирован: { $presets ->
    [one] { $presets } набор
    [few] { $presets } набора
    [many] { $presets } наборов
   *[other] { $presets } набора
}, { $syntaxes ->
    [one] { $syntaxes } синтаксис
    [few] { $syntaxes } синтаксиса
    [many] { $syntaxes } синтаксисов
   *[other] { $syntaxes } синтаксиса
}
pack-missing = Нет пакета с именем { $name }
pack-cannot-write-to = Не удалось записать «{ $path }»: { $error }
pack-cannot-delete = Не удалось удалить пакет: { $error }

# Панель правки Markdown.
md-link = Ссылка
md-link-hint = Превратить выделенное в ссылку (Ctrl+K)
md-body = Обычный текст
md-heading = Заголовок { $level }
md-bullets = Маркированный список
md-numbered = Нумерованный список
md-task-toggle = Переключить задачу
md-link-menu = Ссылка…
md-table = Таблица
md-insert-table = Вставить таблицу { $rows } × { $cols }
md-table-size = Таблица { $rows } × { $cols }
md-row-below = Добавить строку ниже
md-row-remove = Удалить эту строку
md-col-left = Добавить столбец слева
md-col-remove = Удалить этот столбец
md-align-left = По левому краю
md-align-center = По центру
md-align-right = По правому краю
md-reflow = Переверстать страницу по тому, что записано в файле

# Контекстное меню текста.
menu-undo = Отменить
menu-redo = Повторить
menu-copy = Копировать
menu-cut = Вырезать
menu-paste = Вставить
menu-select-all = Выделить все
menu-fold-block = Свернуть этот блок
menu-unfold-all = Развернуть всё
menu-save = Сохранить
menu-close-tab = Закрыть вкладку

# Подсказки клавиш Helix.
hx-file = Открыть файл…
hx-buffers = Переключить буфер…
hx-yank = Скопировать в буфер обмена
hx-paste = Вставить из буфера обмена
hx-close-list = Закрыть этот список
hx-goto-start = В начало файла
hx-goto-end = В конец файла
hx-line-start = В начало строки
hx-line-end = В конец строки
hx-first-nonspace = К первому непробельному символу
hx-match = Перейти к парной скобке
hx-surround-add = Окружить выделенное
hx-surround-remove = Убрать окружение
hx-surround-replace = Заменить окружение
hx-select-inside = Выделить внутри скобок
hx-select-around = Выделить вместе со скобками

# Сохранение.
save-not-text = Это не текст; сохранять нечего
save-not-loaded = Файл ещё не загружен; сохраните, когда он появится
save-archive-member = Это элемент архива, по отдельности его не сохранить
save-changed-on-disk = Файл изменился на диске; сохранение затрёт это изменение
save-done = { $path } сохранён
save-settings-reloaded = Настройки перечитаны
save-failed = Не удалось сохранить: { $error }
save-untitled = Без имени
save-as-failed = Не удалось сохранить как: { $error }

# Несохранённые правки и виды только для чтения.
unsaved-title = Несохранённые правки
unsaved-in-archive = в архиве
unsaved-cost-window = { $count ->
    [one] Закрытие окна потеряет правку одного файла.
    [few] Закрытие окна потеряет правки { $count } файлов.
    [many] Закрытие окна потеряет правки { $count } файлов.
   *[other] Закрытие окна потеряет правки { $count } файлов.
}
unsaved-cost-tab = Закрытие этой вкладки потеряет её правки.
unsaved-save-all = Сохранить все (S)
unsaved-save = Сохранить (S)
unsaved-dont-save = Не сохранять (D)
unsaved-cancel = Отмена (Esc)
readonly-refused = { $reason }: чтобы править, выберите слева конфигурацию с правкой
readonly-big = Открыто только для чтения, потому что файл большой
readonly-forced = Большой файл принудительно только для чтения
readonly-view = Этот вид только для чтения
readonly-big-chip = Большой файл ({ $megabytes } МБ) открыт только для чтения · нажмите конфигурацию справа, чтобы править

# Кнопки окна и меню вкладок.
win-close-app = Закрыть программу (закроются все вкладки)
win-maximize = Развернуть / восстановить
win-minimize = Свернуть
tab-rename = Переименовать
tab-copy-path = Копировать адрес файла
tab-path-hint = Щёлкните правой кнопкой, чтобы скопировать
tab-close = Закрыть

# JSON, изображения, строка режима, ссылки и масштаб.
json-bad-at = Строка { $line }, столбец { $column }: { $reason }
json-more-hidden = …и ещё { $hidden ->
    [one] один элемент не развёрнут
    [few] { $hidden } элемента не развёрнуты
    [many] { $hidden } элементов не развёрнуто
   *[other] { $hidden } элемента не развёрнуты
}
json-copy-path = Копировать путь
json-copy-value = Копировать значение
pic-image = Изображение
pic-caption = Подпись
pic-caption-hint = Что видно на изображении
pic-url = Адрес
pic-url-hint = Путь или веб-адрес изображения
dialog-replace = Заменить
dialog-insert = Вставить
dialog-cancel = Отмена
strip-mode-normal = Обычный
strip-mode-extend = Расширить
strip-mode-insert = Вставка
strip-mode-hint = Клавиши: Helix, режим { $name }. i — вставка, Esc — назад; см. Справка → Сочетания клавиш
strip-crlf-hint = Нажмите, чтобы сменить переводы строк
strip-config-hint = Нажмите, чтобы выбрать конфигурацию
side-link = Ссылка
side-text = Текст
side-url = Адрес
side-url-hint = Ссылка на существующую веб-страницу
zoom-hint = Текущий масштаб: 100 % — один пиксель изображения на пункт
zoom-out = Уменьшить на четверть, не ниже 10 %
zoom-in = Увеличить на четверть, не выше 400 %
zoom-fit = Исходный масштаб
zoom-fit-hint = Вернуться к 100 %: один пиксель изображения на пункт

# Сообщения о файлах, копиях и сессиях.
notice-link-missing = Ссылка ведёт на отсутствующий файл: { $path }
notice-shortcut-missing = Ярлык ведёт в отсутствующее место: { $path }
notice-shortcut-unreadable = Не удалось прочитать место ярлыка: { $path }
notice-folder-opened = Папка открыта
notice-renamed = Переименовано в { $name }
notice-rename-failed = Не удалось переименовать: { $error }
notice-rename-exists = Целевой файл уже существует; он не был перезаписан.
notice-restored-backup = { $path } восстановлен из копии после сбоя
notice-restored-buffers = { $count ->
    [one] Восстановлен один несохранённый буфер
    [few] Восстановлено { $count } несохранённых буфера
    [many] Восстановлено { $count } несохранённых буферов
   *[other] Восстановлено { $count } несохранённых буфера
}
tab-untitled = Без имени
tab-restored-buffer = Восстановленный буфер
tab-restored-origin = Восстановлено: { $origin }
skip-dirty = несохранённые правки
skip-unreadable = нельзя прочитать
skip-not-text = не текст
session-over-limit = { $over ->
    [one] одна вкладка сверх лимита { $max }
    [few] { $over } вкладки сверх лимита { $max }
    [many] { $over } вкладок сверх лимита { $max }
   *[other] { $over } вкладки сверх лимита { $max }
}
session-missing-files = { $missing ->
    [one] файл одной вкладки исчез
    [few] файлы { $missing } вкладок исчезли
    [many] файлы { $missing } вкладок исчезли
   *[other] файлы { $missing } вкладок исчезли
}
session-some-lost = Прошлая сессия потеряла { $count ->
    [one] одну вкладку
    [few] { $count } вкладки
    [many] { $count } вкладок
   *[other] { $count } вкладки
}: { $list }
list-sep = { ", " }

# Панели, поиск, двоичная страница и предупреждение о программной отрисовке.
outline-close = Закрыть
outline-contents = Содержание
outline-title = Структура · { $count ->
    [one] одна запись
    [few] { $count } записи
    [many] { $count } записей
   *[other] { $count } записи
}
outline-empty = В этом файле нет объявлений для списка
outline-line = строка { $line }
find-hint = Искать в папке
find-scanning = { $count ->
    [one] 1 совпадение
    [few] { $count } совпадения
    [many] { $count } совпадений
   *[other] { $count } совпадения
} · поиск…
find-none = Ни текст, ни имена не содержат «{ $query }»
find-done = { $count ->
    [one] 1 совпадение · один файл
   *[other] { $count } совпадений · файлов: { $files }
}
binary-title = Похоже, это двоичный файл
binary-not-text = Его байты — не текст; править здесь нечего.
binary-hint = Можно посмотреть байты в hex или выбрать конфигурацию, которая его отрисует.
binary-hex = Hex-просмотр
binary-pick = Выбрать конфигурацию…
notice-no-settings-file = На этой машине нет файла настроек, который можно открыть
notice-software-render = Нет рабочего графического драйвера; рисуем программно через WARP (медленно). Используйте --software или renderer = software

# Названия инструментов, быстрое открытие, перетаскивание, замены и форма таблицы.
family-mono = Моноширинный
family-serif = С засечками
family-sans = Без засечек
family-custom = Системный шрифт
tool-goto = Перейти к строке
tool-find = Найти
tool-wrap = Перенос
quick-title = Быстрое открытие
quick-hint = Введите имя файла…
quick-none = Нет подходящих файлов · Esc закрывает
quick-keys = ↑↓ выбрать · Enter открыть · Esc закрыть
drop-one = Отпустите, чтобы открыть этот файл
drop-many = Отпустите, чтобы открыть файлов: { $count }
drop-opened-one = Открыт перетащенный файл
drop-opened-many = Открыто перетащенных файлов: { $count }
rename-hint = Введите новое имя и нажмите Enter (Esc отменяет)
notice-read-only-view = Только чтение: перейдите к конфигурации, которая умеет править
notice-no-zoom = У этой конфигурации нет масштаба
replace-one-left = Заменено одно · осталось { $left }
replace-count = { $count ->
    [one] Заменено одно
    [few] Заменено { $count }
   *[other] Заменено { $count }
}
replace-all-done = Заменено всё ({ $count })
find-file-lines = В файле всего { $lines ->
    [one] одна строка
    [few] { $lines } строки
    [many] { $lines } строк
   *[other] { $lines } строки
}
csv-shape = { $rows } строк × { $columns } столбцов
csv-shape-truncated = { $rows } строк × { $columns } столбцов (показаны только первые { $max } строк)
csv-editing-cell =   ·  Правка ячейки: Enter принимает, Esc отменяет
csv-cell-at =   ·  строка { $row }, столбец { $column } · Ctrl+C копирует
tool-tip = { $name } ({ $keys })
notice-external-changed = { $count ->
    [one] Одна вкладка изменилась на диске; сохранение затрёт правку, пришедшую снаружи
    [few] { $count } вкладки изменились на диске; сохранение затрёт правки, пришедшие снаружи
    [many] { $count } вкладок изменились на диске; сохранение затрёт правки, пришедшие снаружи
   *[other] { $count } вкладки изменились на диске; сохранение затрёт правки, пришедшие снаружи
}
notice-reloaded-external = { $count ->
    [one] Один изменённый снаружи файл перечитан заново
    [few] { $count } изменённых снаружи файла перечитаны заново
    [many] { $count } изменённых снаружи файлов перечитаны заново
   *[other] { $count } изменённых снаружи файла перечитаны заново
}
find-regex-partial = Regex: прочитаны первые { $mb } МБ; Enter прочитает весь файл
notice-bad-regex = Неверное регулярное выражение: { $error }
enc-binary = Двоичный
enc-lossy = UTF-8 (с потерями)
page-zoom = Масштаб, %
svg-in-archive = SVG из архива пока нельзя показать
svg-failed = Не удалось отрисовать SVG: { $error }
image-in-archive = Изображение из архива пока нельзя показать
hex-empty = Файл пуст
hex-unreadable = Не удалось прочитать эти байты: { $error }
md-link-text = текст ссылки
md-column-header = Столбец { $n }
open-missing = Не удалось открыть { $path }: файла нет
shell-no-window = Не удалось открыть окно: { $error }
shell-no-surface = Это окно нельзя нарисовать программно: { $error }
save-failed-unsaved = { $name } не сохранён; окно остаётся открытым
save-failed-reason = { $name } не сохранён: { $reason }; окно остаётся открытым
editable-now = Теперь можно править: файл загружен целиком ({ $mb } МБ, около { $ms } мс, около { $mem } МБ памяти)
fold-marker = ⋯ { $hidden } строк
member-unreadable = Не удалось прочитать этот элемент: { $error }
busy-reflow = Перевёрстка: { $done } из { $rows } строк
busy-layout = Подгонка раскладки…
busy-loading = Загрузка { $mb } МБ · { $pct } %
complete-symbol = Символ
complete-word = Слово
complete-keyword = Ключевое слово
complete-builtin-title = Дополнение слов
complete-manual = Вручную
complete-auto = Автоматически
recent-empty = (файлов пока нет)
shortcuts = Сочетания клавиш
probe-compile = Не удалось скомпилировать запрос: { $error }
rename = Переименовать
rename-enter = Переименовать (Enter)
cancel-esc = Отмена (Esc)
window-moved = Окно сдвинуто примерно к байту { $byte } (большой файл правится окнами; перейти к строке и поиск его двигают)
frame-skipped = Внутренняя ошибка: этот кадр пропущен (подробности в %TEMP%\silens-panic.log)

config-default = По умолчанию
config-readonly = Только чтение
config-table = Таблица
config-hex = Hex
config-image = Изображение
aspect-render = только чтение
aspect-edit = правка
json-parse-failed = Не удалось разобрать JSON: { $error }
outline-untitled = Без имени
md-code-language = Язык

# The line-ending and character-count parts of the status strip.
strip-eol-hint = Нажмите, чтобы выбрать перевод строки
strip-eol-crlf = Windows (CRLF)
strip-eol-lf = Unix (LF)
status-chars = { $count } символов
strip-encoding-hint = Нажмите, чтобы выбрать кодировку
status-encoding-read = Файл перечитан как { $name }
status-encoding-save-as = Есть правки: { $name } применится при сохранении

# Settings page
settings-title = Настройки
settings-switch-on = Вкл.
settings-switch-off = Выкл.
settings-group-appearance = Внешний вид
settings-group-editor = Редактор
settings-group-window = Окно
settings-group-keys = Клавиатура
settings-group-session = Сеанс
settings-group-configuration = Конфигурация
settings-search = Поиск настроек
settings-reload = Перезагрузить настройки
settings-restore = Восстановить настройки по умолчанию
settings-reset-one = Восстановить значение по умолчанию
settings-restore-confirm = Восстановить все настройки по умолчанию для текущего языка интерфейса? Текущий settings.conf будет сохранён как settings.conf.bak. Несохранённые документы не изменятся.
settings-restore-yes = Восстановить умолчания
settings-reloaded = Настройки перезагружены
settings-reload-failed = Не удалось перезагрузить настройки; по-прежнему действуют предыдущие настройки
settings-save-invalid = Настройки не сохранены: сначала исправьте ошибки ниже
settings-file-changed = Файл настроек изменён на диске. Нажмите «Перезагрузить настройки», чтобы применить его.
settings-restored = Настройки восстановлены по умолчанию
settings-repaired = Файл настроек восстановлен и перечитан
settings-repaired-draft = Документ настроек восстановлен; сохраните, чтобы применить
settings-repair-clean = Файл настроек уже полный, восстановление не требуется
settings-repair-missing = Нет файла настроек для восстановления
settings-repair-failed = Не удалось восстановить файл настроек
settings-indentation = Отступы
settings-tab-width = Ширина табуляции
settings-indent-tabs = Вставлять табуляции вместо пробелов
settings-renderer = Рендерер
settings-restart-note = Рендерер применится после перезапуска.
view-theme-light = Светлая
view-theme-dark = Тёмная
config-outline = Структура
menu-file-reload_settings = Перезагрузить настройки
menu-file-repair_settings = Восстановить настройки
menu-file-restore_defaults = Восстановить настройки по умолчанию
view-mica = Фон Mica
view-theme-name = Пакет темы
view-theme-pack = Включить пакет темы
view-font-file = Файл шрифта
view-sidebar-open = Показать боковую панель
view-sidebar-width = Ширина боковой панели
view-tools = Кнопки панели инструментов

settings-font-file-hint = Файл шрифта (.ttf / .otf)
settings-number-range = Введите число от { $min } до { $max }.
settings-number-whole = Введите целое число от { $min } до { $max }.
settings-pick-file = Выбрать файл…
settings-pick-folder = Выбрать папку…
settings-font-file-filter = Шрифты (*.ttf;*.otf)
settings-note-appearance = Изменения применяются после сохранения. Тема следует системной, пока вы не выберете светлую или тёмную.
settings-note-editor = Эти параметры определяют отображение и правку документов: перенос строк, отступы и большие файлы.
settings-note-window = Язык, боковая панель и оформление окна сохраняются для следующего запуска.
settings-note-keys = Сочетания клавиш действуют, когда фокус в документе. После изменения **сохраните** файл; несколько сочетаний разделяйте запятыми.
settings-guide = Нужна помощь? Смотрите [Начало работы](https://github.com/5-6-1/silens/blob/main/README.md), [документацию](https://github.com/5-6-1/silens/blob/main/docs/README.md) или [сообщите о проблеме](https://github.com/5-6-1/silens/issues).
settings-line-error = Строка { $line }: { $message }
settings-required-missing = Отсутствует обязательный параметр: { $name }

settings-hint-key_mode = Режим клавиш: normal — обычные привязки, helix добавляет выделение в стиле Helix.
settings-hint-lsp-enabled = Общий переключатель языковых серверов; каждый проект подтверждается отдельно.
settings-hint-lsp-inlay_hints = Показывать выведенные языковым сервером типы и имена параметров.
settings-hint-lsp-on_type_formatting = Просить языковой сервер форматировать документ во время ввода.
settings-hint-lsp-semantic_colors = Раскрашивать токены по семантическим данным языкового сервера.
settings-hint-font_size = Размер шрифта в пикселях (6–96); применяется сразу.
settings-hint-font = Номер набора шрифта (0–3); применяется сразу.
settings-hint-wrap = Переносить длинные строки вместо горизонтальной прокрутки; сразу.
settings-hint-auto_load_large = Автоматически загружать большие файлы целиком; иначе они открываются только для чтения до подтверждения.
settings-hint-mica = Использовать полупрозрачный фон Windows Mica (после сохранения).
settings-hint-tab_width = Ширина одной табуляции в пробелах (1–16).
settings-hint-indent_tabs = Вставлять табуляции вместо пробелов по Tab.
settings-hint-theme = Следовать теме системы или зафиксировать светлую/тёмную; сразу.
settings-hint-lang = Язык интерфейса; auto следует системе, изменения применяются сразу.
settings-hint-theme_name = Имя пакета темы; используется, когда включён «Включить пакет темы».
settings-hint-theme_pack = Накладывает этот пакет темы на светлую/тёмную палитру, когда включён.
settings-hint-brightness = Смещение яркости страницы (-20…20); 0 — без изменений.
settings-hint-renderer = Сервер отрисовки, действует при следующем запуске: auto, glow, wgpu или software.
settings-hint-font_file = Путь к пользовательскому шрифту (.ttf/.otf); пусто — встроенные шрифты.
settings-hint-sidebar_open = Показывать боковую панель при открытии окна.
settings-hint-sidebar_width = Ширина боковой панели в пикселях (140–480).
settings-hint-tools = Названия кнопок панели инструментов через запятую; пусто — кнопки по умолчанию.

# Shortcut recorder
settings-shortcut-record = Записать
settings-shortcut-clear = Очистить
settings-shortcut-listening = Нажмите сочетание… Esc отменяет
settings-shortcut-conflict = Также назначено { $name }.
settings-shortcut-replace = Заменить
settings-shortcut-cancel = Отмена

# Language services
lsp-status-on = включены
lsp-status-could-not-start = не удалось запустить
lsp-status-stopped = остановлен
lsp-status-starting = запуск
lsp-status-needs-approval = ожидает разрешения
lsp-status-indexing = индексация
lsp-status-ready = готов
lsp-status-failed = ошибка
lsp-failure-unexpected = Сервер языка неожиданно завершил работу.
lsp-failure-timeout = Сервер языка не ответил вовремя.
lsp-status-counts = Ошибки: { $errors } · Предупреждения: { $warnings }
lsp-panel-intro = Внешние языковые серверы необязательны и по умолчанию отключены.
lsp-panel-trust = Серверы могут выполнять код проекта. Включайте их только для доверенных проектов.
lsp-panel-enable = Включить языковые службы
lsp-panel-open-editable = Откройте редактируемый исходный файл поддерживаемого языка.
lsp-panel-target = Язык: { $language } · Проект: { $project }
lsp-panel-command = Команда: { $command }
lsp-panel-approve = Включить для этого проекта
lsp-panel-retry = Повторить запуск сервера
lsp-panel-stop = Остановить сервер
lsp-panel-start = Запустить сервер
lsp-panel-start-failed = Не удалось запустить: { $message }
lsp-panel-status = Состояние: { $status }
lsp-panel-status-message = Состояние: { $status } — { $message }
lsp-panel-log = Журнал сервера
lsp-panel-diagnostics = Диагностика: { $count }
lsp-panel-shortcuts-1 = F12 определение · Ctrl+K подсказка · Ctrl+Space дополнение · Shift+F12 ссылки
lsp-panel-shortcuts-2 = Ctrl+Shift+I форматирование · F2 переименовать · Ctrl+. действия с кодом
lsp-popup-hover = Подсказка при наведении
lsp-popup-completion = Дополнение
lsp-popup-locations = Расположения
lsp-popup-references = Ссылки
lsp-popup-implementations = Реализации
lsp-popup-actions = Действия с кодом
lsp-popup-close = Esc закрывает
lsp-popup-hint = ↑/↓ выбрать · Enter применить · Esc закрыть
lsp-rename-title = Переименовать символ
lsp-rename-hint = Новое имя
lsp-rename-confirm = Переименовать
lsp-rename-live-hint = Введите новое имя · Enter подтвердить · Esc отменить
lsp-severity-error = ошибка
lsp-severity-warning = предупреждение
lsp-severity-info = сведения
lsp-severity-hint = подсказка
lsp-notice-no-server = Для этого файла не запущен языковой сервер
lsp-notice-applied = Применено
lsp-notice-request-failed = Запрос не выполнен
lsp-notice-no-hover = Здесь нет подсказки при наведении
lsp-notice-no-definition = Определение не найдено
lsp-notice-no-references = Ссылки не найдены
lsp-notice-already-formatted = Уже отформатировано
lsp-notice-tab-closed = Вкладка, которую нужно было отформатировать, закрыта
lsp-notice-formatted = Отформатировано
lsp-notice-renamed = Переименовано
lsp-notice-nothing-to-rename = Нечего переименовывать
lsp-notice-no-completions = Нет предложений дополнения
lsp-notice-no-actions = Нет применимых действий с кодом
lsp-notice-no-changes = Без изменений
lsp-notice-action-made-no-edit = Это действие не внесло изменений
lsp-notice-command-no-name = У этой команды нет имени
lsp-notice-new-name-first = Сначала введите новое имя
lsp-notice-timeout = { $name } не ответил на { $method }
lsp-notice-stopped = { $name } остановлен: { $reason }
lsp-notice-exit-code = (код выхода { $code })
lsp-panel-inlay-hints = Встроенные подсказки
lsp-panel-inlay-hints-hint = Показывать выведенные типы и имена параметров рядом с кодом.
lsp-panel-semantic-colors = Семантические цвета
lsp-panel-semantic-colors-hint = Выделять параметры, поля, методы и типы с помощью семантических токенов Rust.
lsp-panel-on-type-formatting = Форматировать при вводе
lsp-panel-on-type-formatting-hint = Просить языковой сервер форматировать при поддерживаемых символах-триггерах.
lsp-panel-quick-fix = Быстрое исправление
lsp-popup-signature = Подсказка сигнатуры
lsp-signature-hint = Текущий параметр выделен · Esc закрывает
lsp-rename-preview-title = Предпросмотр переименования
lsp-codeaction-preview-title = Предпросмотр действия кода
lsp-notice-stale = Файл изменился после подготовки этих правок. Ничего не применено.
lsp-notice-no-implementations = Реализации не найдены
lsp-notice-no-type-definition = Определение типа не найдено
menu-lsp-definition = Go to Definition
menu-lsp-declaration = Go to Declaration
menu-lsp-type-definition = Go to Type Definition
menu-lsp-implementation = Go to Implementations
menu-lsp-references = Find References
menu-lsp-rename = Rename Symbol
menu-lsp-code-actions = Code Actions…
menu-lsp-format-selection = Format Selection
menu-lsp-format-document = Format Document
lsp-config-source = LSP source
lsp-config-option-auto = Auto-detect
lsp-config-option-custom = Custom command
lsp-config-command = Command
lsp-config-apply = Apply
lsp-config-running = Started
lsp-config-stopped = Not started
config-instance-fallback = The “{ $name }” configuration failed to start; using the default configuration instead.
