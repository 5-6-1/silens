# La barra de menús. Las claves son `zona-cosa`; un `_hint` al final es una ayuda emergente, no una etiqueta.

menu-outline = Esquema
menu-sidebar_hint = Panel lateral ({ $shortcut })
menu-file = Archivo
menu-file-new = Nuevo
menu-file-rename = Cambiar el nombre de esta pestaña…
menu-file-open = Abrir archivo…
menu-file-open_folder = Abrir carpeta…
menu-file-open_settings = Abrir el archivo de ajustes…
menu-file-recent = Recientes
menu-file-save = Guardar
menu-file-save_as = Guardar como…
menu-file-close_tab = Cerrar pestaña
menu-file-quit = Salir
menu-edit = Edición
menu-edit-undo = Deshacer
menu-edit-redo = Rehacer
menu-edit-select_all = Seleccionar todo
menu-edit-find = Buscar / Reemplazar
menu-edit-goto = Ir a la línea
menu-view = Ver
menu-help_hint = Atajos (F1)

view-language = Idioma de la interfaz
view-language-auto = Seguir al sistema

notices-title = { $count ->
    [one] Registro de mensajes · { $count } mensaje
   *[other] Registro de mensajes · { $count } mensajes
}

status-ready = Listo
status-rows =
    { $total ->
        [one] { $total } línea
       *[other] { $total } líneas
    }
status-items =
    { $count ->
        [one] { $count } elemento
       *[other] { $count } elementos
    }
status-wrap-index = Índice de ajuste { $percent } %
status-search = Búsqueda { $percent } %
status-index = Indexación { $percent } %
status-unsaved = Sin guardar
status-read-only = Solo lectura
status-large-file = Archivo grande
status-tabs =
    { $count ->
        [one] { $count } pestaña
       *[other] { $count } pestañas
    }
status-rtl = RTL
status-disk = En el disco { $disk } B
status-load = Carga completa { $mb } MB · { $pct } %
status-needs-crlf = Fin de línea: CRLF (se aplica al guardar)
status-needs-lf = Fin de línea: LF (se aplica al guardar)
status-read-only-window = Solo lectura: solo se conserva la parte cargada
status-config = Ajuste: { $name }
page-archive = Comprimido
page-binary = Binario
page-text = Texto
empty-title = Abrir un archivo o una carpeta
empty-subtitle = Espacio de trabajo de texto sin formato · ver o editar, cuando quieras
empty-open-file = Abrir archivo…
empty-open-folder = Abrir carpeta…
empty-pick-left = Elige un archivo a la izquierda

# La hoja de fuentes y el selector de fuente.
font-sheet-title = Fuente
font-none = (ninguna elegida)
font-choose = Elegir una fuente…
font-sheet-count = Elegir una fuente · { $count } disponibles
font-search = Buscar un nombre de fuente
font-none-available = No hay fuentes disponibles
font-not-installed = { $name } no está instalada aquí
font-picked-none = ninguna elegida
font-sample = Aa 0123 muestra

# La hoja «Ir a la línea» y la barra de conflicto con el disco.
goto-title = Ir a la línea
goto-line = Línea
goto-go = Ir
goto-bad = Escribe un número de línea mayor que 0
goto-jumped = Saltó a la línea { $line }
goto-jumped-renderer = Saltó a la línea { $line } (controlado por el renderizador)
goto-jumped-unsupported = Línea { $line }: este renderizador no sabe encontrar líneas
conflict-title = { $name } cambió en el disco; esta pestaña tiene cambios sin guardar
conflict-keep = Conservar mi versión
conflict-reload = Recargar del disco
conflict-reloaded = Versión del disco recargada

# La barra de búsqueda.
find-browser = Buscar en el navegador
find-count = { $at }/{ $total } · { $percent } %
find-collapse = Ocultar el reemplazo
find-expand = Mostrar el reemplazo
find-what = Buscar
find-with = Reemplazar con
find-replace = Reemplazar
find-replace-all = Reemplazar todo
find-previous = Anterior
find-next = Siguiente
find-close = Cerrar
find-regex = Expresión regular
find-regex-hint = Leer la entrada como un patrón .*
find-whole-word = Solo palabra completa
find-case = Distinguir mayúsculas

# La lista de atajos. Sus claves salen del catálogo: no puede desajustarse del código.
shortcut-sec-file = Archivo
shortcut-sec-edit = Edición
shortcut-sec-view = Ver
shortcut-sec-helix = Teclas (disposición Helix)
shortcut-open-file = Abrir un archivo
shortcut-open-by-name = Abrir por nombre
shortcut-new-untitled = Pestaña nueva sin título
shortcut-save = Guardar
shortcut-close-tab = Cerrar la pestaña
shortcut-next-tab = Pestaña siguiente
shortcut-rename-tab = Renombrar esta pestaña
shortcut-undo = Deshacer
shortcut-redo = Rehacer
shortcut-select-all = Seleccionar todo
shortcut-indent = Sangrar / desangrar
shortcut-find = Buscar
shortcut-find-replace = Buscar y reemplazar
shortcut-goto = Ir a la línea
shortcut-toggle-mode = Ver / editar
shortcut-sidebar = Panel lateral
shortcut-zoom = Acercar / alejar
shortcut-zoom-reset = Tamaño real
shortcut-this-sheet = Esta hoja
shortcut-hjkl = izquierda abajo arriba derecha (cada paso amplía la selección)
shortcut-word-motion = al principio de la palabra siguiente / anterior, o al final de la palabra
shortcut-line-ends = principio de línea / final de línea / primer carácter no blanco
shortcut-file-ends = principio del archivo / final del archivo / línea 12
shortcut-find-char = buscar un carácter en la línea; repetir / hacia atrás
shortcut-select-line = seleccionar la línea entera (luego d la borra)
shortcut-delete-yank = borrar / cambiar / copiar la selección
shortcut-visual-mode = modo selección: los movimientos solo amplían
shortcut-paste = pegar después / antes de la selección
shortcut-insert = insertar antes / después, al principio / al final de la línea
shortcut-open-line = insertar una línea nueva debajo / encima
shortcut-undo-redo = deshacer / rehacer
shortcut-select-all-keys = seleccionar todo
shortcut-escape = volver al modo normal (selección de un carácter)
shortcut-counts = un número es una repetición o un número de línea

# La hoja Ver.
view-font = Fuente
view-size = Tamaño
view-brightness = Brillo de la página
view-outline = Esquema
view-settings-outline = Índice de ajustes
view-history = Registro de mensajes
view-language-services = Servicios de lenguaje
view-wrap = Ajuste de línea
view-fold = Plegar / desplegar este bloque
view-unfold-all = Desplegar todo
view-large-file = Leer los archivos grandes enteros
view-theme = Tema
view-theme-system = Seguir al sistema
view-keymode = Teclas
view-keymode-normal = Normal
view-keymode-helix-hint = Teclas: Helix (i inserta, Esc vuelve)
view-keymode-normal-hint = Teclas: normal
view-on-top = Siempre visible

# El registro de mensajes.
notice-clear = Borrar
notice-empty = Aún no hay mensajes
notice-copied = Mensaje copiado
notice-copied-path = Dirección del archivo copiada
notice-copy-one = Copiar este mensaje
notice-level-error = Error
notice-level-info = Información
notice-ago-now = ahora mismo
notice-ago-seconds = { $count ->
    [one] hace { $count } segundo
   *[other] hace { $count } segundos
}
notice-ago-minutes = { $count ->
    [one] hace { $count } minuto
   *[other] hace { $count } minutos
}
notice-ago-hours = { $count ->
    [one] hace { $count } hora
   *[other] hace { $count } horas
}
status-read-only-size =
    { $readonly } · { $large } ({ $mb } MB)

# Reemplazar en toda la carpeta.
replace-with = Reemplazar con
replace-all = Reemplazar todo
replace-all-hint = Reemplazar cada aparición con el texto de arriba; no se adivina nada
replace-bad-query = Patrón de búsqueda incorrecto: { $error }
replace-nothing = Nada que reemplazar
replace-nothing-skipped = { $files ->
    [one] Se omitió un archivo; ya no queda nada que reemplazar
   *[other] Se omitieron { $files } archivos; ya no queda nada que reemplazar
}
replace-skipped-file = { $name } ({ $reason })
replace-dialog-title = Reemplazar todo
replace-summary = { $files ->
    [one] { $places } aparición de «{ $query }» en un archivo pasa a «{ $with }»
   *[other] { $places } apariciones de «{ $query }» en { $files } archivos pasan a «{ $with }»
}
replace-per-file = · { $name }: { $count ->
    [one] { $count } aparición
   *[other] { $count } apariciones
}
replace-more-files = { $files ->
    [one] …y un archivo más
   *[other] …y { $files } archivos más
}
replace-over-limit = Más de 200 archivos coinciden; solo cambian los primeros 200
replace-skipped-line = { $line } omitida
replace-irreversible = No se puede deshacer de una vez; se omitieron los archivos abiertos con cambios sin guardar
replace-go = Reemplazar
replace-cancel = Cancelar
replace-done = { $files ->
    [one] Un archivo reemplazado
   *[other] { $files } archivos reemplazados
}
replace-failed = { $files ->
    [one] No se pudo escribir un archivo: { $name }: { $reason }
   *[other] No se pudieron escribir { $files } archivos; el primero es { $name }: { $reason }
}

# Temas y paquetes de sintaxis.
pack-bad-json = JSON no válido: { $error }
pack-not-object = El nivel superior del paquete debe ser un objeto
pack-needs-name = El paquete necesita un nombre
pack-field-object = «{ $field }» debe ser un objeto
pack-field-text = «{ $field }.{ $file }» debe ser texto
pack-unreadable = No se pudo leer el paquete: { $error }
pack-no-root = No se encuentra dónde viven los ajustes
pack-shipped = «{ $file }» forma parte del programa; un paquete no puede sobrescribirlo
pack-cannot-create = No se pudo crear «{ $folder }»: { $error }
pack-cannot-write = No se pudo escribir «{ $file }»: { $error }
pack-cannot-record = No se pudo registrar el paquete: { $error }
pack-imported = { $name } importado: { $presets ->
    [one] { $presets } ajuste predefinido
   *[other] { $presets } ajustes predefinidos
}, { $syntaxes ->
    [one] { $syntaxes } sintaxis
   *[other] { $syntaxes } sintaxis
}
pack-missing = No hay ningún paquete llamado { $name }
pack-cannot-write-to = No se pudo escribir en «{ $path }»: { $error }
pack-cannot-delete = No se pudo eliminar el paquete: { $error }

# La barra de herramientas de Markdown.
md-link = Enlace
md-link-hint = Convertir la selección en un enlace (Ctrl+K)
md-body = Texto del cuerpo
md-heading = Encabezado { $level }
md-bullets = Lista con viñetas
md-numbered = Lista numerada
md-task-toggle = Alternar la tarea
md-link-menu = Enlace…
md-table = Tabla
md-insert-table = Insertar una tabla { $rows } × { $cols }
md-table-size = Tabla { $rows } × { $cols }
md-row-below = Añadir una fila debajo
md-row-remove = Eliminar esta fila
md-col-left = Añadir una columna a la izquierda
md-col-remove = Eliminar esta columna
md-align-left = Alinear a la izquierda
md-align-center = Centrar
md-align-right = Alinear a la derecha
md-reflow = Reajustar la página según lo que dice el archivo

# El menú contextual del texto.
menu-undo = Deshacer
menu-redo = Rehacer
menu-copy = Copiar
menu-cut = Cortar
menu-paste = Pegar
menu-select-all = Seleccionar todo
menu-fold-block = Plegar este bloque
menu-unfold-all = Desplegar todo
menu-save = Guardar
menu-close-tab = Cerrar pestaña

# Las ayudas de las teclas Helix.
hx-file = Abrir un archivo…
hx-buffers = Cambiar de búfer…
hx-yank = Copiar al portapapeles
hx-paste = Pegar desde el portapapeles
hx-close-list = Cerrar esta lista
hx-goto-start = Ir al principio del archivo
hx-goto-end = Ir al final del archivo
hx-line-start = Ir al principio de la línea
hx-line-end = Ir al final de la línea
hx-first-nonspace = Ir al primer carácter no blanco
hx-match = Saltar al paréntesis correspondiente
hx-surround-add = Rodear la selección
hx-surround-remove = Quitar el rodeo
hx-surround-replace = Sustituir el rodeo
hx-select-inside = Seleccionar el interior de los paréntesis
hx-select-around = Seleccionar también los paréntesis

# Guardar.
save-not-text = Este archivo no es texto; no hay nada que guardar
save-not-loaded = Este archivo aún no está cargado; guárdalo en cuanto llegue
save-archive-member = Es un miembro de un comprimido y no se puede guardar solo
save-changed-on-disk = El archivo cambió en el disco; volver a guardar sobrescribirá ese cambio
save-done = { $path } guardado
save-settings-reloaded = Ajustes recargados
save-failed = No se pudo guardar: { $error }
save-untitled = Sin título
save-as-failed = No se pudo guardar como: { $error }

# Cambios sin guardar y vistas de solo lectura.
unsaved-title = Cambios sin guardar
unsaved-in-archive = dentro de un comprimido
unsaved-cost-window = { $count ->
    [one] Cerrar la ventana pierde el cambio de un archivo.
   *[other] Cerrar la ventana pierde los cambios de { $count } archivos.
}
unsaved-cost-tab = Cerrar esta pestaña pierde sus cambios.
unsaved-save-all = Guardar todo (S)
unsaved-save = Guardar (S)
unsaved-dont-save = No guardar (D)
unsaved-cancel = Cancelar (Esc)
readonly-refused = { $reason }: para editar, elige a la izquierda un ajuste que se pueda modificar
readonly-big = Abierto en solo lectura porque el archivo es grande
readonly-forced = Archivo grande en solo lectura forzada
readonly-view = Esta vista es de solo lectura
readonly-big-chip = Archivo grande ({ $megabytes } MB) abierto en solo lectura · haz clic en el ajuste de la derecha para editarlo

# Botones de la ventana y menú de pestañas.
win-close-app = Cerrar el programa (se cierran todas las pestañas)
win-maximize = Maximizar / restaurar
win-minimize = Minimizar
tab-rename = Renombrar
tab-copy-path = Copiar dirección del archivo
tab-path-hint = Clic derecho para copiar
tab-close = Cerrar

# JSON, imágenes, la franja de modo, los enlaces y el zoom.
json-bad-at = Línea { $line }, columna { $column }: { $reason }
json-more-hidden = …y { $hidden ->
    [one] un elemento más
   *[other] { $hidden } elementos más
} sin desplegar
json-copy-path = Copiar la ruta
json-copy-value = Copiar el valor
pic-image = Imagen
pic-caption = Pie de foto
pic-caption-hint = Lo que muestra la imagen
pic-url = Dirección
pic-url-hint = Ruta o dirección web de la imagen
dialog-replace = Reemplazar
dialog-insert = Insertar
dialog-cancel = Cancelar
strip-mode-normal = Normal
strip-mode-extend = Ampliar
strip-mode-insert = Insertar
strip-mode-hint = Teclas: Helix, modo { $name }. i inserta, Esc vuelve; consulta Ayuda → Atajos
strip-crlf-hint = Haz clic para cambiar el fin de línea
strip-config-hint = Haz clic para elegir el ajuste
side-link = Enlace
side-text = Texto
side-url = Dirección
side-url-hint = Enlace a una página web existente
zoom-hint = El zoom actual: el 100 % equivale a un píxel de imagen por punto
zoom-out = Reducir una cuarta parte, hasta el 10 %
zoom-in = Aumentar una cuarta parte, hasta el 400 %
zoom-fit = Tamaño real
zoom-fit-hint = Volver al 100 %: un píxel de imagen por punto

# Mensajes sobre archivos, copias de seguridad y sesiones.
notice-link-missing = Este enlace apunta a un archivo que no existe: { $path }
notice-shortcut-missing = El acceso directo apunta a un lugar que no existe: { $path }
notice-shortcut-unreadable = No se pudo leer el lugar de este acceso directo: { $path }
notice-folder-opened = Carpeta abierta
notice-renamed = Renombrado a { $name }
notice-rename-failed = No se pudo renombrar: { $error }
notice-rename-exists = El archivo de destino ya existe; no se sobrescribió.
notice-restored-backup = { $path } restaurado desde la copia de seguridad posterior al fallo
notice-restored-buffers = { $count ->
    [one] Se restauró un búfer sin guardar
   *[other] Se restauraron { $count } búferes sin guardar
}
tab-untitled = Sin título
tab-restored-buffer = Búfer restaurado
tab-restored-origin = Restaurado: { $origin }
skip-dirty = cambios sin guardar
skip-unreadable = no se puede leer
skip-not-text = no es texto
session-over-limit = { $over ->
    [one] una pestaña por encima del límite de { $max }
   *[other] { $over } pestañas por encima del límite de { $max }
}
session-missing-files = { $missing ->
    [one] ha desaparecido el archivo de una pestaña
   *[other] han desaparecido los archivos de { $missing } pestañas
}
session-some-lost = La última sesión perdió { $count ->
    [one] una pestaña
   *[other] { $count } pestañas
}: { $list }
list-sep = { ", " }

# Paneles, la barra de búsqueda, la página binaria y el aviso de dibujo por software.
outline-close = Cerrar
outline-contents = Contenido
outline-title = Esquema · { $count ->
    [one] una entrada
   *[other] { $count } entradas
}
outline-empty = Este archivo no tiene declaraciones que listar
outline-line = línea { $line }
find-hint = Buscar en la carpeta
find-scanning = { $count ->
    [one] una aparición
   *[other] { $count } apariciones
} · buscando…
find-none = Ni el texto ni los nombres contienen «{ $query }»
find-done = { $count ->
    [one] una aparición
   *[other] { $count } apariciones
} · { $files ->
    [one] un archivo
   *[other] { $files } archivos
}
binary-title = Esto parece un archivo binario
binary-not-text = Sus bytes no son texto; aquí no hay nada que editar.
binary-hint = Puedes ver los bytes en hexadecimal, o elegir un ajuste que lo represente.
binary-hex = Vista hexadecimal
binary-pick = Elegir un ajuste…
notice-no-settings-file = Esta máquina no tiene un archivo de ajustes que abrir
notice-software-render = No hay un controlador gráfico utilizable; dibujo por software con WARP (lento). Usa --software o renderer = software

# Nombres de familia, apertura rápida, arrastrar y soltar, reemplazos y la forma de la tabla.
family-mono = Monoespaciada
family-serif = Serif
family-sans = Sans serif
family-custom = Fuente del sistema
tool-goto = Ir a la línea
tool-find = Buscar
tool-wrap = Ajuste
quick-title = Apertura rápida
quick-hint = Escribe un nombre de archivo…
quick-none = Ningún archivo coincide · Esc cierra
quick-keys = ↑↓ elegir · Enter abre · Esc cierra
drop-one = Suelta para abrir este archivo
drop-many = Suelta para abrir estos { $count } archivos
drop-opened-one = Archivo soltado abierto
drop-opened-many = { $count } archivos soltados abiertos
rename-hint = Escribe un nombre nuevo y pulsa Enter (Esc cancela)
notice-read-only-view = Solo lectura: pasa a un ajuste que pueda modificar
notice-no-zoom = Este ajuste no tiene zoom que ajustar
replace-one-left = Uno reemplazado · quedan { $left }
replace-count = { $count ->
    [one] uno reemplazado
   *[other] { $count } reemplazados
}
replace-all-done = Los { $count ->
    [one] uno
   *[other] { $count }
} reemplazados
find-file-lines = El archivo solo tiene { $lines ->
    [one] una línea
   *[other] { $lines } líneas
}
csv-shape = { $rows } filas × { $columns } columnas
csv-shape-truncated = { $rows } filas × { $columns } columnas (solo se muestran las primeras { $max } filas)
csv-editing-cell =   ·  Celda en edición: Enter confirma, Esc cancela
csv-cell-at =   ·  fila { $row }, columna { $column } · Ctrl+C copia
tool-tip = { $name } ({ $keys })
notice-external-changed = { $count ->
    [one] Una pestaña cambió en el disco; guardar sobrescribiría el cambio externo
   *[other] { $count } pestañas cambiaron en el disco; guardar sobrescribiría los cambios externos
}
notice-reloaded-external = { $count ->
    [one] Se recargó un archivo modificado por fuera
   *[other] Se recargaron { $count } archivos modificados por fuera
}
find-regex-partial = Regex: se recorrieron los primeros { $mb } MB; Enter recorre el archivo entero
notice-bad-regex = Expresión regular no válida: { $error }
enc-binary = Binario
enc-lossy = UTF-8 (con pérdidas)
page-zoom = Zoom %
svg-in-archive = Un SVG dentro de un comprimido todavía no se puede mostrar
svg-failed = No se pudo dibujar el SVG: { $error }
image-in-archive = Una imagen dentro de un comprimido todavía no se puede mostrar
hex-empty = Este archivo está vacío
hex-unreadable = No se pudieron leer estos bytes: { $error }
md-link-text = texto del enlace
md-column-header = Columna { $n }
open-missing = No se pudo abrir { $path }: el archivo no existe
shell-no-window = No se pudo abrir una ventana: { $error }
shell-no-surface = Esta ventana no se puede dibujar por software: { $error }
save-failed-unsaved = No se guardó { $name }; la ventana sigue abierta
save-failed-reason = No se guardó { $name }: { $reason }; la ventana sigue abierta
editable-now = Editable ahora: todo el archivo está cargado ({ $mb } MB, unos { $ms } ms, unos { $mem } MB de memoria)
fold-marker = ⋯ { $hidden } líneas
member-unreadable = No se pudo leer este miembro: { $error }
busy-reflow = Recomponer { $done } de { $rows } líneas
busy-layout = Ajustando el diseño…
busy-loading = Cargando { $mb } MB · { $pct } %
complete-symbol = Símbolo
complete-word = Palabra
complete-keyword = Palabra clave
complete-builtin-title = Autocompletado de palabras
complete-manual = Manual
complete-auto = Automático
recent-empty = (aún no hay archivos abiertos)
shortcuts = Atajos
probe-compile = No se pudo compilar la consulta: { $error }
rename = Renombrar
rename-enter = Renombrar (Enter)
cancel-esc = Cancelar (Esc)
window-moved = Ventana movida al byte { $byte } aproximadamente (un archivo grande se edita por ventanas; ir a la línea y buscar la mueven)
frame-skipped = Error interno: este fotograma se saltó (detalles en %TEMP%\\silens-panic.log)

config-default = Predeterminado
config-readonly = Solo lectura
config-table = Tabla
config-hex = Hex
config-image = Imagen
aspect-render = solo lectura
aspect-edit = editar
json-parse-failed = No se pudo analizar el JSON: { $error }
outline-untitled = Sin título
md-code-language = Idioma

# The line-ending and character-count parts of the status strip.
strip-eol-hint = Haz clic para elegir el fin de línea
strip-eol-crlf = Windows (CRLF)
strip-eol-lf = Unix (LF)
status-chars = { $count } caracteres
strip-encoding-hint = Haz clic para elegir la codificación
status-encoding-read = Archivo releído como { $name }
status-encoding-save-as = Editado, así que { $name } se aplicará al guardar

# Settings page
settings-title = Configuración
settings-switch-on = Activado
settings-switch-off = Desactivado
settings-group-appearance = Apariencia
settings-group-editor = Editor
settings-group-window = Ventana
settings-group-keys = Teclado
settings-group-session = Sesión
settings-group-configuration = Configuración
settings-search = Buscar ajustes
settings-reload = Recargar ajustes
settings-restore = Restaurar valores predeterminados
settings-reset-one = Restaurar valor predeterminado
settings-restore-confirm = ¿Restaurar todos los ajustes a los valores predeterminados de este idioma de la interfaz? El settings.conf actual se guardará como settings.conf.bak. Los documentos sin guardar no se tocan.
settings-restore-yes = Restaurar predeterminados
settings-reloaded = Ajustes recargados
settings-reload-failed = No se pudo recargar la configuración; se siguen usando los ajustes anteriores
settings-save-invalid = No se guardaron los ajustes: corrige primero los problemas indicados
settings-file-changed = El archivo de ajustes cambió en el disco. Haz clic en Recargar ajustes para aplicarlo.
settings-restored = Ajustes restaurados a los valores predeterminados
settings-repaired = Archivo de ajustes reparado y recargado
settings-repaired-draft = Documento de ajustes reparado; guarda para aplicar
settings-repair-clean = El archivo de ajustes ya está completo
settings-repair-missing = No hay archivo de ajustes que reparar
settings-repair-failed = No se pudo reparar el archivo de ajustes
settings-indentation = Sangría
settings-tab-width = Ancho de tabulación
settings-indent-tabs = Insertar tabulaciones en lugar de espacios
settings-renderer = Renderizador
settings-restart-note = El renderizador se aplica tras reiniciar.
view-theme-light = Claro
view-theme-dark = Oscuro
config-outline = Esquema
menu-file-reload_settings = Recargar ajustes
menu-file-repair_settings = Reparar ajustes
menu-file-restore_defaults = Restaurar ajustes predeterminados
view-mica = Fondo Mica
view-theme-name = Paquete de tema
view-theme-pack = Activar paquete de tema
view-font-file = Archivo de tipografía
view-sidebar-open = Mostrar barra lateral
view-sidebar-width = Ancho de la barra lateral
view-tools = Botones de la barra de herramientas

settings-font-file-hint = Archivo de fuente (.ttf / .otf)
settings-number-range = Introduce un número entre { $min } y { $max }.
settings-number-whole = Introduce un número entero entre { $min } y { $max }.
settings-pick-file = Elegir archivo…
settings-pick-folder = Elegir carpeta…
settings-font-file-filter = Fuentes (*.ttf;*.otf)
settings-note-appearance = Los cambios se aplican al guardar. El tema sigue al sistema hasta que elijas claro u oscuro.
settings-note-editor = Estas opciones afectan a cómo se muestran y editan los documentos: ajuste de línea, sangría y archivos grandes.
settings-note-window = El idioma, la barra lateral y el aspecto de la ventana se recuerdan para el próximo inicio.
settings-note-keys = Los atajos se aplican cuando un documento tiene el foco. **Guarda** tras cambiarlos; separa varias combinaciones con comas.
settings-guide = ¿Necesitas más ayuda? Consulta [Primeros pasos](https://github.com/5-6-1/silens/blob/main/README.md), la [documentación](https://github.com/5-6-1/silens/blob/main/docs/README.md) o [informa de un problema](https://github.com/5-6-1/silens/issues).
settings-line-error = Línea { $line }: { $message }
settings-required-missing = Falta un ajuste obligatorio: { $name }

settings-hint-key_mode = Modo de teclado: normal usa los atajos predeterminados, helix añade selección estilo Helix.
settings-hint-lsp-enabled = Interruptor general de servicios de lenguaje; cada proyecto se aprueba aparte.
settings-hint-lsp-inlay_hints = Muestra los tipos y nombres de parámetros inferidos por el servidor de lenguaje.
settings-hint-lsp-on_type_formatting = Pedir al servidor de lenguaje que formatee el documento mientras se escribe.
settings-hint-lsp-semantic_colors = Colorea los tokens con la información semántica del servidor de lenguaje.
settings-hint-font_size = Tamaño de fuente en píxeles (6–96); se aplica al momento.
settings-hint-font = Índice de la fuente predefinida (0–3); se aplica al momento.
settings-hint-wrap = Ajusta las líneas largas en lugar de desplazarse en horizontal; inmediato.
settings-hint-auto_load_large = Carga los archivos grandes enteros automáticamente; si se desactiva, se abren en solo lectura hasta confirmar.
settings-hint-mica = Usa el fondo translúcido Mica de Windows (al guardar).
settings-hint-tab_width = Ancho de una tabulación en espacios (1–16).
settings-hint-indent_tabs = Inserta tabulaciones en lugar de espacios al pulsar Tab.
settings-hint-theme = Sigue el tema del sistema o fuerza claro/oscuro; inmediato.
settings-hint-lang = Idioma de la interfaz; auto sigue al sistema y los cambios son inmediatos.
settings-hint-theme_name = Nombre del paquete de tema; se usa cuando «Activar paquete de tema» está activado.
settings-hint-theme_pack = Aplica este paquete de tema sobre la paleta clara/oscura cuando está activado.
settings-hint-brightness = Desplazamiento de brillo (-20 a 20); 0 lo deja igual.
settings-hint-renderer = Motor de render, efectivo en el próximo inicio: auto, glow, wgpu o software.
settings-hint-font_file = Ruta de una fuente personalizada (.ttf/.otf); vacío usa las fuentes integradas.
settings-hint-sidebar_open = Muestra la barra lateral al abrir la ventana.
settings-hint-sidebar_width = Ancho de la barra lateral en píxeles (140–480).
settings-hint-tools = Nombres de botones de la barra de herramientas separados por comas; vacío usa los predeterminados.

# Shortcut recorder
settings-shortcut-record = Grabar
settings-shortcut-clear = Borrar
settings-shortcut-listening = Pulsa una combinación… Esc cancela
settings-shortcut-conflict = También asignado a { $name }.
settings-shortcut-replace = Reemplazar
settings-shortcut-cancel = Cancelar

# Language services
lsp-status-on = activado
lsp-status-could-not-start = no se pudo iniciar
lsp-status-stopped = detenido
lsp-status-starting = iniciando
lsp-status-needs-approval = requiere autorización
lsp-status-indexing = creando índice
lsp-status-ready = listo
lsp-status-failed = error
lsp-failure-unexpected = El servidor de lenguaje se cerró de forma inesperada.
lsp-failure-timeout = El servidor de lenguaje no respondió a tiempo.
lsp-status-counts = Errores: { $errors } · Advertencias: { $warnings }
lsp-panel-intro = Los servidores de lenguaje externos son opcionales y están desactivados de forma predeterminada.
lsp-panel-trust = Los servidores pueden ejecutar código del proyecto. Actívalos solo en proyectos de confianza.
lsp-panel-enable = Activar servicios de lenguaje
lsp-panel-open-editable = Abre un archivo fuente editable en un lenguaje compatible.
lsp-panel-target = Lenguaje: { $language } · Proyecto: { $project }
lsp-panel-command = Comando: { $command }
lsp-panel-approve = Activar para este proyecto
lsp-panel-retry = Reintentar servidor
lsp-panel-stop = Detener servidor
lsp-panel-start = Iniciar servidor
lsp-panel-start-failed = No se pudo iniciar: { $message }
lsp-panel-status = Estado: { $status }
lsp-panel-status-message = Estado: { $status } — { $message }
lsp-panel-log = Registro del servidor
lsp-panel-diagnostics = Diagnósticos: { $count }
lsp-panel-shortcuts-1 = F12 definición · Ctrl+K información · Ctrl+Space autocompletado · Shift+F12 referencias
lsp-panel-shortcuts-2 = Ctrl+Shift+I formatear · F2 renombrar · Ctrl+. acciones de código
lsp-popup-hover = Información al pasar el cursor
lsp-popup-completion = Autocompletado
lsp-popup-locations = Ubicaciones
lsp-popup-references = Referencias
lsp-popup-implementations = Implementaciones
lsp-popup-actions = Acciones de código
lsp-popup-close = Esc cierra
lsp-popup-hint = ↑/↓ elegir · Enter aplicar · Esc cerrar
lsp-rename-title = Renombrar símbolo
lsp-rename-hint = Nuevo nombre
lsp-rename-confirm = Renombrar
lsp-rename-live-hint = Escribe un nombre nuevo · Intro confirma · Esc cancela
lsp-severity-error = error
lsp-severity-warning = advertencia
lsp-severity-info = información
lsp-severity-hint = sugerencia
lsp-notice-no-server = No hay ningún servidor de lenguaje en ejecución para este archivo
lsp-notice-applied = Aplicado
lsp-notice-request-failed = La solicitud falló
lsp-notice-no-hover = No hay información al pasar el cursor aquí
lsp-notice-no-definition = No se encontró ninguna definición
lsp-notice-no-references = No se encontraron referencias
lsp-notice-already-formatted = Ya está formateado
lsp-notice-tab-closed = La pestaña que se iba a formatear se cerró
lsp-notice-formatted = Formateado
lsp-notice-renamed = Renombrado
lsp-notice-nothing-to-rename = No hay nada que renombrar
lsp-notice-no-completions = No hay sugerencias de finalización
lsp-notice-no-actions = No hay acciones de código aplicables
lsp-notice-no-changes = Sin cambios
lsp-notice-action-made-no-edit = Esta acción no modificó nada
lsp-notice-command-no-name = Este comando no tiene nombre
lsp-notice-new-name-first = Escribe primero un nombre nuevo
lsp-notice-timeout = { $name } no respondió a { $method }
lsp-notice-stopped = { $name } se detuvo: { $reason }
lsp-notice-exit-code = (código de salida { $code })
lsp-panel-inlay-hints = Indicaciones de tipo
lsp-panel-inlay-hints-hint = Mostrar los tipos inferidos y los nombres de parámetros junto al código.
lsp-panel-semantic-colors = Colores semánticos
lsp-panel-semantic-colors-hint = Distinguir parámetros, campos, métodos y tipos con los tokens de Rust.
lsp-panel-on-type-formatting = Formatear al escribir
lsp-panel-on-type-formatting-hint = Pedir al servidor de lenguaje que formatee en los caracteres activadores admitidos.
lsp-panel-quick-fix = Corrección rápida
lsp-popup-signature = Ayuda de firma
lsp-signature-hint = Parámetro actual resaltado · Esc cierra
lsp-rename-preview-title = Vista previa del cambio de nombre
lsp-codeaction-preview-title = Vista previa de la acción de código
lsp-notice-stale = El archivo cambió después de preparar estos cambios. No se aplicó nada.
lsp-notice-no-implementations = No se encontraron implementaciones
lsp-notice-no-type-definition = No se encontró la definición del tipo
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
