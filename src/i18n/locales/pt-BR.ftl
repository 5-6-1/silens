# A barra de menus. As chaves são `zona-coisa`; um `_hint` no fim é uma dica, não um rótulo.

menu-outline = Estrutura de tópicos
menu-sidebar_hint = Painel lateral ({ $shortcut })
menu-file = Arquivo
menu-file-new = Novo
menu-file-rename = Renomear esta guia…
menu-file-open = Abrir arquivo…
menu-file-open_folder = Abrir pasta…
menu-file-open_settings = Abrir o arquivo de configurações…
menu-file-recent = Recentes
menu-file-save = Salvar
menu-file-save_as = Salvar como…
menu-file-close_tab = Fechar guia
menu-file-quit = Sair
menu-edit = Editar
menu-edit-undo = Desfazer
menu-edit-redo = Refazer
menu-edit-select_all = Selecionar tudo
menu-edit-find = Localizar / Substituir
menu-edit-goto = Ir para a linha
menu-view = Exibir
menu-help_hint = Atalhos (F1)

view-language = Idioma da interface
view-language-auto = Seguir o sistema

notices-title = { $count ->
    [one] Registro de mensagens · { $count } mensagem
   *[other] Registro de mensagens · { $count } mensagens
}

status-ready = Pronto
status-rows =
    { $total ->
        [one] { $total } linha
       *[other] { $total } linhas
    }
status-items =
    { $count ->
        [one] { $count } item
       *[other] { $count } itens
    }
status-wrap-index = Índice de quebra { $percent } %
status-search = Pesquisa { $percent } %
status-index = Indexação { $percent } %
status-unsaved = Não salvo
status-read-only = Somente leitura
status-large-file = Arquivo grande
status-tabs =
    { $count ->
        [one] { $count } guia
       *[other] { $count } guias
    }
status-rtl = RTL
status-disk = No disco { $disk } B
status-load = Carga completa { $mb } MB · { $pct } %
status-needs-crlf = Fim de linha: CRLF (aplicado ao salvar)
status-needs-lf = Fim de linha: LF (aplicado ao salvar)
status-read-only-window = Somente leitura: só a parte carregada é mantida
status-config = Configuração: { $name }
page-archive = Compactado
page-binary = Binário
page-text = Texto
empty-title = Abra um arquivo ou uma pasta
empty-subtitle = Área de trabalho de texto sem formatação · ver ou editar, quando quiser
empty-open-file = Abrir arquivo…
empty-open-folder = Abrir pasta…
empty-pick-left = Escolha um arquivo à esquerda

# A folha de fontes e o seletor de fonte.
font-sheet-title = Fonte
font-none = (nenhuma escolhida)
font-choose = Escolher uma fonte…
font-sheet-count = Escolher uma fonte · { $count } disponíveis
font-search = Procurar um nome de fonte
font-none-available = Nenhuma fonte disponível
font-not-installed = { $name } não está instalada aqui
font-picked-none = nenhuma escolhida
font-sample = Aa 0123 amostra

# A folha «Ir para a linha» e a barra de conflito com o disco.
goto-title = Ir para a linha
goto-line = Linha
goto-go = Ir
goto-bad = Digite um número de linha maior que 0
goto-jumped = Foi para a linha { $line }
goto-jumped-renderer = Foi para a linha { $line } (controlado pelo renderizador)
goto-jumped-unsupported = Linha { $line }: este renderizador não sabe localizar linhas
conflict-title = { $name } mudou no disco; esta guia tem alterações não salvas
conflict-keep = Manter minha versão
conflict-reload = Recarregar do disco
conflict-reloaded = Versão do disco recarregada

# A barra de localização.
find-browser = Localizar no navegador
find-count = { $at }/{ $total } · { $percent } %
find-collapse = Ocultar a substituição
find-expand = Mostrar a substituição
find-what = Localizar
find-with = Substituir por
find-replace = Substituir
find-replace-all = Substituir tudo
find-previous = Anterior
find-next = Próxima
find-close = Fechar
find-regex = Expressão regular
find-regex-hint = Ler a entrada como um padrão .*
find-whole-word = Somente palavra inteira
find-case = Diferenciar maiúsculas

# A lista de atalhos. As chaves vêm do catálogo, então não pode sair de sincronia com o código.
shortcut-sec-file = Arquivo
shortcut-sec-edit = Editar
shortcut-sec-view = Exibir
shortcut-sec-helix = Teclas (layout Helix)
shortcut-open-file = Abrir um arquivo
shortcut-open-by-name = Abrir pelo nome
shortcut-new-untitled = Nova guia sem título
shortcut-save = Salvar
shortcut-close-tab = Fechar a guia
shortcut-next-tab = Próxima guia
shortcut-rename-tab = Renomear esta guia
shortcut-undo = Desfazer
shortcut-redo = Refazer
shortcut-select-all = Selecionar tudo
shortcut-indent = Recuar / desfazer recuo
shortcut-find = Localizar
shortcut-find-replace = Localizar e substituir
shortcut-goto = Ir para a linha
shortcut-toggle-mode = Ver / editar
shortcut-sidebar = Painel lateral
shortcut-zoom = Aumentar / diminuir o zoom
shortcut-zoom-reset = Tamanho real
shortcut-this-sheet = Esta folha
shortcut-hjkl = esquerda baixo cima direita (cada passo amplia a seleção)
shortcut-word-motion = no início da próxima palavra / da palavra anterior, ou no fim da palavra
shortcut-line-ends = início da linha / fim da linha / primeiro caractere não branco
shortcut-file-ends = início do arquivo / fim do arquivo / linha 12
shortcut-find-char = localizar um caractere na linha; repetir / para trás
shortcut-select-line = selecionar a linha inteira (depois d a apaga)
shortcut-delete-yank = apagar / alterar / copiar a seleção
shortcut-visual-mode = modo de seleção: os movimentos só ampliam
shortcut-paste = colar depois / antes da seleção
shortcut-insert = inserir antes / depois, no início / no fim da linha
shortcut-open-line = inserir uma linha nova abaixo / acima
shortcut-undo-redo = desfazer / refazer
shortcut-select-all-keys = selecionar tudo
shortcut-escape = voltar ao modo normal (seleção de um caractere)
shortcut-counts = um número é uma repetição ou um número de linha

# A folha Exibir.
view-font = Fonte
view-size = Tamanho
view-brightness = Brilho da página
view-outline = Estrutura de tópicos
view-settings-outline = Sumário das configurações
view-history = Registro de mensagens
view-language-services = Serviços de linguagem
view-wrap = Quebra automática de linha
view-fold = Recolher / expandir este bloco
view-unfold-all = Expandir tudo
view-large-file = Ler arquivos grandes por inteiro
view-theme = Tema
view-theme-system = Seguir o sistema
view-keymode = Teclas
view-keymode-normal = Comum
view-keymode-helix-hint = Teclas: Helix (i insere, Esc volta)
view-keymode-normal-hint = Teclas: comum
view-on-top = Sempre visível

# O registro de mensagens.
notice-clear = Limpar
notice-empty = Ainda não há mensagens
notice-copied = Mensagem copiada
notice-copied-path = Endereço do arquivo copiado
notice-copy-one = Copiar esta mensagem
notice-level-error = Erro
notice-level-info = Informação
notice-ago-now = agora mesmo
notice-ago-seconds = { $count ->
    [one] há { $count } segundo
   *[other] há { $count } segundos
}
notice-ago-minutes = { $count ->
    [one] há { $count } minuto
   *[other] há { $count } minutos
}
notice-ago-hours = { $count ->
    [one] há { $count } hora
   *[other] há { $count } horas
}
status-read-only-size =
    { $readonly } · { $large } ({ $mb } MB)

# Substituir na pasta inteira.
replace-with = Substituir por
replace-all = Substituir tudo
replace-all-hint = Substituir cada ocorrência pelo texto acima; nada é adivinhado
replace-bad-query = Padrão de busca incorreto: { $error }
replace-nothing = Nada para substituir
replace-nothing-skipped = { $files ->
    [one] Um arquivo foi ignorado; não há mais nada para substituir
   *[other] { $files } arquivos foram ignorados; não há mais nada para substituir
}
replace-skipped-file = { $name } ({ $reason })
replace-dialog-title = Substituir tudo
replace-summary = { $files ->
    [one] { $places } ocorrência de «{ $query }» em um arquivo passa a «{ $with }»
   *[other] { $places } ocorrências de «{ $query }» em { $files } arquivos passam a «{ $with }»
}
replace-per-file = · { $name }: { $count ->
    [one] { $count } ocorrência
   *[other] { $count } ocorrências
}
replace-more-files = { $files ->
    [one] …e mais um arquivo
   *[other] …e mais { $files } arquivos
}
replace-over-limit = Mais de 200 arquivos correspondem; só os 200 primeiros mudam
replace-skipped-line = { $line } ignorada
replace-irreversible = Não dá para desfazer de uma vez; os arquivos abertos com alterações não salvas foram ignorados
replace-go = Substituir
replace-cancel = Cancelar
replace-done = { $files ->
    [one] Um arquivo substituído
   *[other] { $files } arquivos substituídos
}
replace-failed = { $files ->
    [one] Não foi possível gravar um arquivo: { $name }: { $reason }
   *[other] Não foi possível gravar { $files } arquivos; o primeiro é { $name }: { $reason }
}

# Temas e pacotes de sintaxe.
pack-bad-json = JSON inválido: { $error }
pack-not-object = O nível superior do pacote precisa ser um objeto
pack-needs-name = O pacote precisa de um nome
pack-field-object = «{ $field }» precisa ser um objeto
pack-field-text = «{ $field }.{ $file }» precisa ser texto
pack-unreadable = Não foi possível ler o pacote: { $error }
pack-no-root = Não foi possível encontrar onde ficam as configurações
pack-shipped = «{ $file }» faz parte do programa; um pacote não pode sobrescrevê-lo
pack-cannot-create = Não foi possível criar «{ $folder }»: { $error }
pack-cannot-write = Não foi possível gravar «{ $file }»: { $error }
pack-cannot-record = Não foi possível registrar o pacote: { $error }
pack-imported = { $name } importado: { $presets ->
    [one] { $presets } predefinição
   *[other] { $presets } predefinições
}, { $syntaxes ->
    [one] { $syntaxes } sintaxe
   *[other] { $syntaxes } sintaxes
}
pack-missing = Não há pacote chamado { $name }
pack-cannot-write-to = Não foi possível gravar em «{ $path }»: { $error }
pack-cannot-delete = Não foi possível excluir o pacote: { $error }

# A barra de ferramentas do Markdown.
md-link = Link
md-link-hint = Transformar a seleção em um link (Ctrl+K)
md-body = Texto do corpo
md-heading = Título { $level }
md-bullets = Lista com marcadores
md-numbered = Lista numerada
md-task-toggle = Alternar a tarefa
md-link-menu = Link…
md-table = Tabela
md-insert-table = Inserir uma tabela { $rows } × { $cols }
md-table-size = Tabela { $rows } × { $cols }
md-row-below = Adicionar uma linha abaixo
md-row-remove = Remover esta linha
md-col-left = Adicionar uma coluna à esquerda
md-col-remove = Remover esta coluna
md-align-left = Alinhar à esquerda
md-align-center = Centralizar
md-align-right = Alinhar à direita
md-reflow = Reajustar a página conforme o que diz o arquivo

# O menu de contexto do texto.
menu-undo = Desfazer
menu-redo = Refazer
menu-copy = Copiar
menu-cut = Recortar
menu-paste = Colar
menu-select-all = Selecionar tudo
menu-fold-block = Recolher este bloco
menu-unfold-all = Expandir tudo
menu-save = Salvar
menu-close-tab = Fechar guia

# As dicas das teclas Helix.
hx-file = Abrir um arquivo…
hx-buffers = Trocar de buffer…
hx-yank = Copiar para a área de transferência
hx-paste = Colar da área de transferência
hx-close-list = Fechar esta lista
hx-goto-start = Ir para o início do arquivo
hx-goto-end = Ir para o fim do arquivo
hx-line-start = Ir para o início da linha
hx-line-end = Ir para o fim da linha
hx-first-nonspace = Ir para o primeiro caractere não branco
hx-match = Pular para o parêntese correspondente
hx-surround-add = Envolver a seleção
hx-surround-remove = Remover o envolvimento
hx-surround-replace = Trocar o envolvimento
hx-select-inside = Selecionar dentro dos parênteses
hx-select-around = Selecionar também os parênteses

# Salvar.
save-not-text = Este arquivo não é texto; não há nada para salvar
save-not-loaded = Este arquivo ainda não foi carregado; salve assim que ele chegar
save-archive-member = É um membro de um compactado e não pode ser salvo sozinho
save-changed-on-disk = O arquivo mudou no disco; salvar de novo sobrescreverá essa alteração
save-done = { $path } salvo
save-settings-reloaded = Configurações recarregadas
save-failed = Não foi possível salvar: { $error }
save-untitled = Sem título
save-as-failed = Não foi possível salvar como: { $error }

# Alterações não salvas e visualizações somente leitura.
unsaved-title = Alterações não salvas
unsaved-in-archive = dentro de um compactado
unsaved-cost-window = { $count ->
    [one] Fechar a janela perde a alteração de um arquivo.
   *[other] Fechar a janela perde as alterações de { $count } arquivos.
}
unsaved-cost-tab = Fechar esta guia perde suas alterações.
unsaved-save-all = Salvar tudo (S)
unsaved-save = Salvar (S)
unsaved-dont-save = Não salvar (D)
unsaved-cancel = Cancelar (Esc)
readonly-refused = { $reason }: para editar, escolha à esquerda uma configuração que permita alterar
readonly-big = Aberto como somente leitura porque o arquivo é grande
readonly-forced = Arquivo grande forçado como somente leitura
readonly-view = Esta visualização é somente leitura
readonly-big-chip = Arquivo grande ({ $megabytes } MB) aberto como somente leitura · clique na configuração à direita para editar

# Botões da janela e menu das guias.
win-close-app = Fechar o programa (todas as guias fecham)
win-maximize = Maximizar / restaurar
win-minimize = Minimizar
tab-rename = Renomear
tab-copy-path = Copiar endereço do arquivo
tab-path-hint = Clique com o botão direito para copiar
tab-close = Fechar

# JSON, imagens, a faixa de modo, os links e o zoom.
json-bad-at = Linha { $line }, coluna { $column }: { $reason }
json-more-hidden = …e { $hidden ->
    [one] mais um elemento
   *[other] mais { $hidden } elementos
} não expandido
json-copy-path = Copiar o caminho
json-copy-value = Copiar o valor
pic-image = Imagem
pic-caption = Legenda
pic-caption-hint = O que a imagem mostra
pic-url = Endereço
pic-url-hint = Caminho ou endereço web da imagem
dialog-replace = Substituir
dialog-insert = Inserir
dialog-cancel = Cancelar
strip-mode-normal = Comum
strip-mode-extend = Ampliar
strip-mode-insert = Inserir
strip-mode-hint = Teclas: Helix, modo { $name }. i insere, Esc volta; veja Ajuda → Atalhos
strip-crlf-hint = Clique para mudar o fim de linha
strip-config-hint = Clique para escolher a configuração
side-link = Link
side-text = Texto
side-url = Endereço
side-url-hint = Link para uma página web existente
zoom-hint = O zoom atual: 100 % equivale a um pixel de imagem por ponto
zoom-out = Diminuir um quarto, até 10 %
zoom-in = Aumentar um quarto, até 400 %
zoom-fit = Tamanho real
zoom-fit-hint = Voltar a 100 %: um pixel de imagem por ponto

# Mensagens sobre arquivos, cópias de segurança e sessões.
notice-link-missing = Este link aponta para um arquivo que não existe: { $path }
notice-shortcut-missing = O atalho aponta para um lugar que não existe: { $path }
notice-shortcut-unreadable = Não foi possível ler o lugar deste atalho: { $path }
notice-folder-opened = Pasta aberta
notice-renamed = Renomeado para { $name }
notice-rename-failed = Não foi possível renomear: { $error }
notice-rename-exists = O arquivo de destino já existe; ele não foi sobrescrito.
notice-restored-backup = { $path } restaurado a partir da cópia de segurança após falha
notice-restored-buffers = { $count ->
    [one] Foi restaurado um buffer não salvo
   *[other] Foram restaurados { $count } buffers não salvos
}
tab-untitled = Sem título
tab-restored-buffer = Buffer restaurado
tab-restored-origin = Restaurado: { $origin }
skip-dirty = alterações não salvas
skip-unreadable = não é possível ler
skip-not-text = não é texto
session-over-limit = { $over ->
    [one] uma guia acima do limite de { $max }
   *[other] { $over } guias acima do limite de { $max }
}
session-missing-files = { $missing ->
    [one] o arquivo de uma guia desapareceu
   *[other] os arquivos de { $missing } guias desapareceram
}
session-some-lost = A última sessão perdeu { $count ->
    [one] uma guia
   *[other] { $count } guias
}: { $list }
list-sep = { ", " }

# Painéis, a barra de localização, a página binária e o aviso de desenho por software.
outline-close = Fechar
outline-contents = Conteúdo
outline-title = Estrutura de tópicos · { $count ->
    [one] uma entrada
   *[other] { $count } entradas
}
outline-empty = Este arquivo não tem declarações para listar
outline-line = linha { $line }
find-hint = Localizar na pasta
find-scanning = { $count ->
    [one] uma ocorrência
   *[other] { $count } ocorrências
} · localizando…
find-none = Nem o texto nem os nomes contêm «{ $query }»
find-done = { $count ->
    [one] uma ocorrência
   *[other] { $count } ocorrências
} · { $files ->
    [one] um arquivo
   *[other] { $files } arquivos
}
binary-title = Isto parece um arquivo binário
binary-not-text = Os bytes não são texto; não há nada para editar aqui.
binary-hint = Você pode ver os bytes em hexadecimal, ou escolher uma configuração que o represente.
binary-hex = Exibição hexadecimal
binary-pick = Escolher uma configuração…
notice-no-settings-file = Esta máquina não tem um arquivo de configurações para abrir
notice-software-render = Nenhum driver gráfico utilizável; desenho por software com WARP (lento). Use --software ou renderer = software

# Nomes de família, abertura rápida, arrastar e soltar, substituições e a forma da tabela.
family-mono = Monoespaçada
family-serif = Serifada
family-sans = Sem serifa
family-custom = Fonte do sistema
tool-goto = Ir para a linha
tool-find = Localizar
tool-wrap = Quebra
quick-title = Abertura rápida
quick-hint = Digite um nome de arquivo…
quick-none = Nenhum arquivo corresponde · Esc fecha
quick-keys = ↑↓ escolher · Enter abre · Esc fecha
drop-one = Solte para abrir este arquivo
drop-many = Solte para abrir estes { $count } arquivos
drop-opened-one = Arquivo solto aberto
drop-opened-many = { $count } arquivos soltos abertos
rename-hint = Digite um nome novo e pressione Enter (Esc cancela)
notice-read-only-view = Somente leitura: passe para uma configuração que permita alterar
notice-no-zoom = Esta configuração não tem zoom para ajustar
replace-one-left = Um substituído · restam { $left }
replace-count = { $count ->
    [one] um substituído
   *[other] { $count } substituídos
}
replace-all-done = Todos os { $count ->
    [one] um
   *[other] { $count }
} substituídos
find-file-lines = O arquivo tem só { $lines ->
    [one] uma linha
   *[other] { $lines } linhas
}
csv-shape = { $rows } linhas × { $columns } colunas
csv-shape-truncated = { $rows } linhas × { $columns } colunas (só as primeiras { $max } linhas aparecem)
csv-editing-cell =   ·  Célula em edição: Enter confirma, Esc cancela
csv-cell-at =   ·  linha { $row }, coluna { $column } · Ctrl+C copia
tool-tip = { $name } ({ $keys })
notice-external-changed = { $count ->
    [one] Uma guia mudou no disco; salvar sobrescreveria a alteração externa
   *[other] { $count } guias mudaram no disco; salvar sobrescreveria as alterações externas
}
notice-reloaded-external = { $count ->
    [one] Foi recarregado um arquivo modificado fora
   *[other] Foram recarregados { $count } arquivos modificados fora
}
find-regex-partial = Regex: os primeiros { $mb } MB foram percorridos; Enter percorre o arquivo inteiro
notice-bad-regex = Expressão regular inválida: { $error }
enc-binary = Binário
enc-lossy = UTF-8 (com perdas)
page-zoom = Zoom %
svg-in-archive = Um SVG dentro de um compactado ainda não pode ser exibido
svg-failed = Não foi possível desenhar o SVG: { $error }
image-in-archive = Uma imagem dentro de um compactado ainda não pode ser exibida
hex-empty = Este arquivo está vazio
hex-unreadable = Não foi possível ler estes bytes: { $error }
md-link-text = texto do link
md-column-header = Coluna { $n }
open-missing = Não foi possível abrir { $path }: o arquivo não existe
shell-no-window = Não foi possível abrir uma janela: { $error }
shell-no-surface = Esta janela não pode ser desenhada por software: { $error }
save-failed-unsaved = { $name } não foi salvo; a janela continua aberta
save-failed-reason = { $name } não foi salvo: { $reason }; a janela continua aberta
editable-now = Editável agora: o arquivo inteiro está carregado ({ $mb } MB, cerca de { $ms } ms, cerca de { $mem } MB de memória)
fold-marker = ⋯ { $hidden } linhas
member-unreadable = Não foi possível ler este membro: { $error }
busy-reflow = Recompor { $done } de { $rows } linhas
busy-layout = Ajustando o layout…
busy-loading = Carregando { $mb } MB · { $pct } %
complete-symbol = Símbolo
complete-word = Palavra
complete-keyword = Palavra-chave
complete-builtin-title = Autocompletar palavras
complete-manual = Manual
complete-auto = Automático
recent-empty = (ainda não há arquivos abertos)
shortcuts = Atalhos
probe-compile = Não foi possível compilar a consulta: { $error }
rename = Renomear
rename-enter = Renomear (Enter)
cancel-esc = Cancelar (Esc)
window-moved = Janela movida para o byte { $byte } aproximadamente (um arquivo grande é editado por janelas; ir para a linha e localizar a movem)
frame-skipped = Erro interno: este quadro foi ignorado (detalhes em %TEMP%\\silens-panic.log)

config-default = Padrão
config-readonly = Somente leitura
config-table = Tabela
config-hex = Hex
config-image = Imagem
aspect-render = somente leitura
aspect-edit = editar
json-parse-failed = Não foi possível analisar o JSON: { $error }
outline-untitled = Sem título
md-code-language = Idioma

# The line-ending and character-count parts of the status strip.
strip-eol-hint = Clique para escolher o fim de linha
strip-eol-crlf = Windows (CRLF)
strip-eol-lf = Unix (LF)
status-chars = { $count } caracteres
strip-encoding-hint = Clique para escolher a codificação
status-encoding-read = Arquivo lido novamente como { $name }
status-encoding-save-as = Editado, então { $name } vale ao salvar

# Settings page
settings-title = Configurações
settings-switch-on = Ativado
settings-switch-off = Desativado
settings-group-appearance = Aparência
settings-group-editor = Editor
settings-group-window = Janela
settings-group-keys = Teclado
settings-group-session = Sessão
settings-group-configuration = Configuração
settings-search = Pesquisar configurações
settings-reload = Recarregar configurações
settings-restore = Restaurar padrões
settings-reset-one = Restaurar padrão
settings-restore-confirm = Restaurar todas as configurações para os padrões deste idioma da interface? O settings.conf atual será mantido como settings.conf.bak. Documentos não salvos não serão alterados.
settings-restore-yes = Restaurar padrões
settings-reloaded = Configurações recarregadas
settings-reload-failed = Não foi possível recarregar as configurações; as configurações anteriores continuam em uso
settings-save-invalid = As configurações não foram salvas: corrija primeiro os problemas abaixo
settings-file-changed = O arquivo de configurações mudou no disco. Clique em Recarregar configurações para aplicar.
settings-restored = Configurações restauradas para os padrões
settings-repaired = Arquivo de configurações reparado e recarregado
settings-repaired-draft = Documento de configurações reparado; salve para aplicar
settings-repair-clean = O arquivo de configurações já está completo
settings-repair-missing = Não há arquivo de configurações para reparar
settings-repair-failed = Não foi possível reparar o arquivo de configurações
settings-indentation = Indentação
settings-tab-width = Largura da tabulação
settings-indent-tabs = Inserir tabulações em vez de espaços
settings-renderer = Renderizador
settings-restart-note = O renderizador será aplicado após reiniciar.
view-theme-light = Claro
view-theme-dark = Escuro
config-outline = Estrutura
menu-file-reload_settings = Recarregar configurações
menu-file-repair_settings = Reparar configurações
menu-file-restore_defaults = Restaurar configurações padrão
view-mica = Fundo Mica
view-theme-name = Pacote de tema
view-theme-pack = Ativar pacote de tema
view-font-file = Arquivo de fonte
view-sidebar-open = Mostrar barra lateral
view-sidebar-width = Largura da barra lateral
view-tools = Botões da barra de ferramentas

settings-font-file-hint = Arquivo de fonte (.ttf / .otf)
settings-number-range = Digite um número entre { $min } e { $max }.
settings-number-whole = Digite um número inteiro entre { $min } e { $max }.
settings-pick-file = Escolher arquivo…
settings-pick-folder = Escolher pasta…
settings-font-file-filter = Fontes (*.ttf;*.otf)
settings-note-appearance = As alterações são aplicadas ao salvar. O tema segue o sistema até você escolher claro ou escuro.
settings-note-editor = Estas opções afetam como os documentos são exibidos e editados, incluindo quebra de linha, indentação e arquivos grandes.
settings-note-window = O idioma, a barra lateral e a aparência da janela são lembrados para a próxima inicialização.
settings-note-keys = Os atalhos valem enquanto um documento está em foco. **Salve** após alterá-los; separe várias combinações com vírgulas.
settings-guide = Precisa de mais ajuda? Leia [Primeiros passos](https://github.com/5-6-1/silens/blob/main/README.md), a [documentação](https://github.com/5-6-1/silens/blob/main/docs/README.md) ou [relate um problema](https://github.com/5-6-1/silens/issues).
settings-line-error = Linha { $line }: { $message }
settings-required-missing = Configuração obrigatória ausente: { $name }

settings-hint-key_mode = Modo de teclado: normal usa os atalhos padrão, helix adiciona seleção estilo Helix.
settings-hint-lsp-enabled = Chave geral dos serviços de linguagem; cada projeto ainda é aprovado separadamente.
settings-hint-lsp-inlay_hints = Mostra tipos e nomes de parâmetros inferidos pelo servidor de linguagem.
settings-hint-lsp-on_type_formatting = Pedir ao servidor de linguagem para formatar o documento enquanto digita.
settings-hint-lsp-semantic_colors = Colore tokens com as informações semânticas do servidor de linguagem.
settings-hint-font_size = Tamanho da fonte em pixels (6–96); aplica na hora.
settings-hint-font = Índice da fonte predefinida (0–3); aplica na hora.
settings-hint-wrap = Quebra linhas longas em vez de rolar horizontalmente; imediato.
settings-hint-auto_load_large = Carrega arquivos grandes inteiros automaticamente; se desligado, abrem somente leitura até confirmar.
settings-hint-mica = Usa o fundo translúcido Mica do Windows (ao salvar).
settings-hint-tab_width = Largura de uma tabulação em espaços (1–16).
settings-hint-indent_tabs = Insere tabulações em vez de espaços ao pressionar Tab.
settings-hint-theme = Segue o tema do sistema ou força claro/escuro; imediato.
settings-hint-lang = Idioma da interface; auto segue o sistema e as mudanças são imediatas.
settings-hint-theme_name = Nome do pacote de tema; usado quando «Ativar pacote de tema» está ligado.
settings-hint-theme_pack = Aplica este pacote de tema sobre a paleta clara/escura quando ativado.
settings-hint-brightness = Deslocamento de brilho (-20 a 20); 0 mantém igual.
settings-hint-renderer = Backend de renderização, vale no próximo início: auto, glow, wgpu ou software.
settings-hint-font_file = Caminho de fonte personalizada (.ttf/.otf); vazio usa as fontes internas.
settings-hint-sidebar_open = Mostra a barra lateral ao abrir a janela.
settings-hint-sidebar_width = Largura da barra lateral em pixels (140–480).
settings-hint-tools = Nomes dos botões da barra de ferramentas separados por vírgulas; vazio usa os padrões.

# Shortcut recorder
settings-shortcut-record = Gravar
settings-shortcut-clear = Limpar
settings-shortcut-listening = Pressione uma combinação… Esc cancela
settings-shortcut-conflict = Também atribuído a { $name }.
settings-shortcut-replace = Substituir
settings-shortcut-cancel = Cancelar

# Language services
lsp-status-on = ativado
lsp-status-could-not-start = não foi possível iniciar
lsp-status-stopped = interrompido
lsp-status-starting = iniciando
lsp-status-needs-approval = aguardando autorização
lsp-status-indexing = criando índice
lsp-status-ready = pronto
lsp-status-failed = falhou
lsp-failure-unexpected = O servidor de linguagem foi encerrado inesperadamente.
lsp-failure-timeout = O servidor de linguagem não respondeu a tempo.
lsp-status-counts = Erros: { $errors } · Avisos: { $warnings }
lsp-panel-intro = Servidores de linguagem externos são opcionais e ficam desativados por padrão.
lsp-panel-trust = Os servidores podem executar código do projeto. Ative-os apenas em projetos confiáveis.
lsp-panel-enable = Ativar serviços de linguagem
lsp-panel-open-editable = Abra um arquivo-fonte editável em uma linguagem compatível.
lsp-panel-target = Linguagem: { $language } · Projeto: { $project }
lsp-panel-command = Comando: { $command }
lsp-panel-approve = Ativar para este projeto
lsp-panel-retry = Tentar iniciar o servidor novamente
lsp-panel-stop = Parar servidor
lsp-panel-start = Iniciar servidor
lsp-panel-start-failed = Não foi possível iniciar: { $message }
lsp-panel-status = Status: { $status }
lsp-panel-status-message = Status: { $status } — { $message }
lsp-panel-log = Log do servidor
lsp-panel-diagnostics = Diagnósticos: { $count }
lsp-panel-shortcuts-1 = F12 definição · Ctrl+K informações · Ctrl+Space autocompletar · Shift+F12 referências
lsp-panel-shortcuts-2 = Ctrl+Shift+I formatar · F2 renomear · Ctrl+. ações de código
lsp-popup-hover = Informações ao passar o mouse
lsp-popup-completion = Autocompletar
lsp-popup-locations = Locais
lsp-popup-references = Referências
lsp-popup-implementations = Implementações
lsp-popup-actions = Ações de código
lsp-popup-close = Esc fecha
lsp-popup-hint = ↑/↓ escolher · Enter aplicar · Esc fechar
lsp-rename-title = Renomear símbolo
lsp-rename-hint = Novo nome
lsp-rename-confirm = Renomear
lsp-rename-live-hint = Digite um novo nome · Enter confirma · Esc cancela
lsp-severity-error = erro
lsp-severity-warning = aviso
lsp-severity-info = informação
lsp-severity-hint = dica
lsp-notice-no-server = Nenhum servidor de linguagem está em execução para este arquivo
lsp-notice-applied = Aplicado
lsp-notice-request-failed = A solicitação falhou
lsp-notice-no-hover = Nenhuma informação ao passar o mouse aqui
lsp-notice-no-definition = Nenhuma definição encontrada
lsp-notice-no-references = Nenhuma referência encontrada
lsp-notice-already-formatted = Já está formatado
lsp-notice-tab-closed = A aba que seria formatada foi fechada
lsp-notice-formatted = Formatado
lsp-notice-renamed = Renomeado
lsp-notice-nothing-to-rename = Nada para renomear
lsp-notice-no-completions = Nenhuma sugestão de autocompletar
lsp-notice-no-actions = Nenhuma ação de código aplicável
lsp-notice-no-changes = Nenhuma alteração
lsp-notice-action-made-no-edit = Esta ação não fez nenhuma edição
lsp-notice-command-no-name = Este comando não tem nome
lsp-notice-new-name-first = Digite primeiro um novo nome
lsp-notice-timeout = { $name } não respondeu a { $method }
lsp-notice-stopped = { $name } foi interrompido: { $reason }
lsp-notice-exit-code = (código de saída { $code })
lsp-panel-inlay-hints = Dicas embutidas
lsp-panel-inlay-hints-hint = Mostrar os tipos inferidos e nomes de parâmetros ao lado do código.
lsp-panel-semantic-colors = Cores semânticas
lsp-panel-semantic-colors-hint = Usar tokens semânticos do Rust para distinguir parâmetros, campos, métodos e tipos.
lsp-panel-on-type-formatting = Formatar durante a digitação
lsp-panel-on-type-formatting-hint = Pedir ao servidor de linguagem para formatar nos caracteres de ativação suportados.
lsp-panel-quick-fix = Correção rápida
lsp-popup-signature = Ajuda de assinatura
lsp-signature-hint = Parâmetro atual destacado · Esc fecha
lsp-rename-preview-title = Prévia da renomeação
lsp-codeaction-preview-title = Prévia da ação de código
lsp-notice-stale = O arquivo mudou depois que estas alterações foram preparadas. Nada foi aplicado.
lsp-notice-no-implementations = Nenhuma implementação encontrada
lsp-notice-no-type-definition = Nenhuma definição de tipo encontrada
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
