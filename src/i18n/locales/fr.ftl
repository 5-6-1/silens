# La barre de menus. Les clés sont `zone-chose` ; un `_hint` en fin est une infobulle, pas un libellé.

menu-outline = Plan
menu-sidebar_hint = Barre latérale ({ $shortcut })
menu-file = Fichier
menu-file-new = Nouveau
menu-file-rename = Renommer cet onglet…
menu-file-open = Ouvrir un fichier…
menu-file-open_folder = Ouvrir un dossier…
menu-file-open_settings = Ouvrir le fichier de réglages…
menu-file-recent = Récents
menu-file-save = Enregistrer
menu-file-save_as = Enregistrer sous…
menu-file-close_tab = Fermer l’onglet
menu-file-quit = Quitter
menu-edit = Édition
menu-edit-undo = Annuler
menu-edit-redo = Rétablir
menu-edit-select_all = Tout sélectionner
menu-edit-find = Rechercher / Remplacer
menu-edit-goto = Aller à la ligne
menu-view = Affichage
menu-help_hint = Raccourcis (F1)

view-language = Langue de l’interface
view-language-auto = Suivre le système

notices-title = { $count ->
    [one] Journal des messages · { $count } message
   *[other] Journal des messages · { $count } messages
}

status-ready = Prêt
status-rows =
    { $total ->
        [one] { $total } ligne
       *[other] { $total } lignes
    }
status-items =
    { $count ->
        [one] { $count } élément
       *[other] { $count } éléments
    }
status-wrap-index = Index de renvoi { $percent } %
status-search = Recherche { $percent } %
status-index = Indexation { $percent } %
status-unsaved = Non enregistré
status-read-only = Lecture seule
status-large-file = Fichier volumineux
status-tabs =
    { $count ->
        [one] { $count } onglet
       *[other] { $count } onglets
    }
status-rtl = RTL
status-disk = Sur le disque { $disk } B
status-load = Chargement complet { $mb } Mo · { $pct } %
status-needs-crlf = Fins de ligne : CRLF (appliquées à l’enregistrement)
status-needs-lf = Fins de ligne : LF (appliquées à l’enregistrement)
status-read-only-window = Lecture seule : seule la partie chargée est gardée
status-config = Configuration : { $name }
page-archive = Archive
page-binary = Binaire
page-text = Texte
empty-title = Ouvrir un fichier ou un dossier
empty-subtitle = Espace de travail en texte brut · affichage ou édition, à tout moment
empty-open-file = Ouvrir un fichier…
empty-open-folder = Ouvrir un dossier…
empty-pick-left = Choisir un fichier à gauche

# La fenêtre des polices et le choix de police.
font-sheet-title = Police
font-none = (aucune choisie)
font-choose = Choisir une police…
font-sheet-count = Choisir une police · { $count } disponibles
font-search = Chercher un nom de police
font-none-available = Aucune police disponible
font-not-installed = { $name } n’est pas installée ici
font-picked-none = aucune choisie
font-sample = Aa 0123 aperçu

# La fiche « Aller à la ligne » et la barre de conflit avec le disque.
goto-title = Aller à la ligne
goto-line = Ligne
goto-go = Aller
goto-bad = Saisir un numéro de ligne supérieur à 0
goto-jumped = Allé à la ligne { $line }
goto-jumped-renderer = Allé à la ligne { $line } (géré par le rendu)
goto-jumped-unsupported = Ligne { $line } : ce rendu ne sait pas trouver les lignes
conflict-title = { $name } a changé sur le disque ; cet onglet a des modifications non enregistrées
conflict-keep = Garder ma version
conflict-reload = Recharger depuis le disque
conflict-reloaded = Version du disque rechargée

# La barre de recherche.
find-browser = Chercher dans le navigateur
find-count = { $at }/{ $total } · { $percent } %
find-collapse = Masquer le remplacement
find-expand = Afficher le remplacement
find-what = Rechercher
find-with = Remplacer par
find-replace = Remplacer
find-replace-all = Tout remplacer
find-previous = Précédent
find-next = Suivant
find-close = Fermer
find-regex = Expression régulière
find-regex-hint = Lire la saisie comme un motif .*
find-whole-word = Mot entier seulement
find-case = Respecter la casse

# La liste des raccourcis. Ses clés sont des clés du catalogue : la liste ne peut pas se désaccorder du code.
shortcut-sec-file = Fichier
shortcut-sec-edit = Édition
shortcut-sec-view = Affichage
shortcut-sec-helix = Touches (disposition Helix)
shortcut-open-file = Ouvrir un fichier
shortcut-open-by-name = Ouvrir par nom
shortcut-new-untitled = Nouvel onglet sans titre
shortcut-save = Enregistrer
shortcut-close-tab = Fermer l’onglet
shortcut-next-tab = Onglet suivant
shortcut-rename-tab = Renommer cet onglet
shortcut-undo = Annuler
shortcut-redo = Rétablir
shortcut-select-all = Tout sélectionner
shortcut-indent = Indenter / désindenter
shortcut-find = Rechercher
shortcut-find-replace = Rechercher et remplacer
shortcut-goto = Aller à la ligne
shortcut-toggle-mode = Affichage / édition
shortcut-sidebar = Barre latérale
shortcut-zoom = Zoom avant / arrière
shortcut-zoom-reset = Taille réelle
shortcut-this-sheet = Cette fenêtre
# Mêmes clés que la table anglaise : `shortcut-escape` et `shortcut-counts` sont plus bas
shortcut-hjkl = gauche bas haut droite (chaque pas élargit la sélection)
shortcut-word-motion = au début du mot suivant / précédent, ou à la fin du mot
shortcut-line-ends = début de ligne / fin de ligne / premier caractère non blanc
shortcut-file-ends = début du fichier / fin du fichier / ligne 12
shortcut-find-char = chercher un caractère dans la ligne ; répéter / en arrière
shortcut-select-line = sélectionner la ligne entière (puis d la supprime)
shortcut-delete-yank = supprimer / changer / copier la sélection
shortcut-visual-mode = mode sélection : les déplacements ne font qu’élargir
shortcut-paste = coller après / avant la sélection
shortcut-insert = insérer avant / après, en début / fin de ligne
shortcut-open-line = insérer une nouvelle ligne en dessous / au-dessus
shortcut-undo-redo = annuler / rétablir
shortcut-select-all-keys = tout sélectionner
shortcut-escape = revenir au mode normal (sélection d’un caractère)
shortcut-counts = un nombre est une répétition ou un numéro de ligne

# La fenêtre Affichage.
view-font = Police
view-size = Taille
view-brightness = Luminosité de la page
view-outline = Symboles
view-settings-outline = Plan des paramètres
view-history = Journal des messages
view-language-services = Services de langage
view-wrap = Renvoi à la ligne
view-fold = Plier / déplier ce bloc
view-unfold-all = Tout déplier
view-large-file = Charger les fichiers volumineux en entier
view-theme = Thème
view-theme-system = Suivre le système
view-keymode = Touches
view-keymode-normal = Ordinaire
view-keymode-helix-hint = Touches : Helix (i insère, Échap revient)
view-keymode-normal-hint = Touches : ordinaire
view-on-top = Toujours au premier plan

# Le journal des messages.
notice-clear = Effacer
notice-empty = Pas encore de message
notice-copied = Message copié
notice-copied-path = Adresse du fichier copiée
notice-copy-one = Copier ce message
notice-level-error = Erreur
notice-level-info = Information
notice-ago-now = à l’instant
notice-ago-seconds = { $count ->
    [one] il y a { $count } seconde
   *[other] il y a { $count } secondes
}
notice-ago-minutes = { $count ->
    [one] il y a { $count } minute
   *[other] il y a { $count } minutes
}
notice-ago-hours = { $count ->
    [one] il y a { $count } heure
   *[other] il y a { $count } heures
}
status-read-only-size =
    { $readonly } · { $large } ({ $mb } Mo)

# Remplacer dans tout le dossier.
replace-with = Remplacer par
replace-all = Tout remplacer
replace-all-hint = Remplacer chaque occurrence par le texte ci-dessus ; rien n’est deviné
replace-bad-query = Motif de recherche incorrect : { $error }
replace-nothing = Rien à remplacer
replace-nothing-skipped = { $files ->
    [one] Un fichier a été ignoré ; plus rien à remplacer
   *[other] { $files } fichiers ont été ignorés ; plus rien à remplacer
}
replace-skipped-file = { $name } ({ $reason })
replace-dialog-title = Tout remplacer
replace-summary = { $files ->
    [one] { $places } occurrence de « { $query } » dans un fichier devient « { $with } »
   *[other] { $places } occurrences de « { $query } » dans { $files } fichiers deviennent « { $with } »
}
replace-per-file = · { $name } : { $count ->
    [one] { $count } occurrence
   *[other] { $count } occurrences
}
replace-more-files = { $files ->
    [one] …et un fichier de plus
   *[other] …et { $files } fichiers de plus
}
replace-over-limit = Plus de 200 fichiers correspondent ; seuls les 200 premiers changent
replace-skipped-line = { $line } ignorée
replace-irreversible = Impossible de revenir en arrière d’un coup ; les fichiers ouverts avec des modifications non enregistrées ont été ignorés
replace-go = Remplacer
replace-cancel = Annuler
replace-done = { $files ->
    [one] Un fichier remplacé
   *[other] { $files } fichiers remplacés
}
replace-failed = { $files ->
    [one] Un fichier n’a pas pu être écrit : { $name } : { $reason }
   *[other] { $files } fichiers n’ont pas pu être écrits ; le premier est { $name } : { $reason }
}

# Thèmes et paquets de syntaxe.
pack-bad-json = JSON invalide : { $error }
pack-not-object = Le niveau supérieur du paquet doit être un objet
pack-needs-name = Le paquet a besoin d’un nom
pack-field-object = « { $field } » doit être un objet
pack-field-text = « { $field }.{ $file } » doit être du texte
pack-unreadable = Impossible de lire le paquet : { $error }
pack-no-root = Impossible de trouver où vivent les réglages
pack-shipped = « { $file } » fait partie du programme ; un paquet ne peut pas l’écraser
pack-cannot-create = Impossible de créer « { $folder } » : { $error }
pack-cannot-write = Impossible d’écrire « { $file } » : { $error }
pack-cannot-record = Impossible d’enregistrer le paquet : { $error }
pack-imported = { $name } importé : { $presets ->
    [one] { $presets } préréglage
   *[other] { $presets } préréglages
}, { $syntaxes ->
    [one] { $syntaxes } syntaxe
   *[other] { $syntaxes } syntaxes
}
pack-missing = Pas de paquet nommé { $name }
pack-cannot-write-to = Impossible d’écrire « { $path } » : { $error }
pack-cannot-delete = Impossible de supprimer le paquet : { $error }

# Barre d’outils d’édition Markdown.
md-link = Lien
md-link-hint = Transformer la sélection en lien (Ctrl+K)
md-body = Corps de texte
md-heading = Titre { $level }
md-bullets = Liste à puces
md-numbered = Liste numérotée
md-task-toggle = Basculer la tâche
md-link-menu = Lien…
md-table = Tableau
md-insert-table = Insérer un tableau { $rows } × { $cols }
md-table-size = Tableau { $rows } × { $cols }
md-row-below = Ajouter une ligne en dessous
md-row-remove = Supprimer cette ligne
md-col-left = Ajouter une colonne à gauche
md-col-remove = Supprimer cette colonne
md-align-left = Aligner à gauche
md-align-center = Centrer
md-align-right = Aligner à droite
md-reflow = Recomposer la page à partir de ce que dit le fichier

# Menu contextuel du texte.
menu-undo = Annuler
menu-redo = Rétablir
menu-copy = Copier
menu-cut = Couper
menu-paste = Coller
menu-select-all = Tout sélectionner
menu-fold-block = Plier ce bloc
menu-unfold-all = Tout déplier
menu-save = Enregistrer
menu-close-tab = Fermer l’onglet

# Aides des touches Helix.
hx-file = Ouvrir un fichier…
hx-buffers = Changer de tampon…
hx-yank = Copier dans le presse-papiers
hx-paste = Coller depuis le presse-papiers
hx-close-list = Fermer cette liste
hx-goto-start = Aller au début du fichier
hx-goto-end = Aller à la fin du fichier
hx-line-start = Aller au début de la ligne
hx-line-end = Aller à la fin de la ligne
hx-first-nonspace = Aller au premier caractère non blanc
hx-match = Sauter à la parenthèse correspondante
hx-surround-add = Entourer la sélection
hx-surround-remove = Retirer ce qui entoure
hx-surround-replace = Remplacer ce qui entoure
hx-select-inside = Sélectionner à l’intérieur des parenthèses
hx-select-around = Sélectionner aussi les parenthèses

# Enregistrement.
save-not-text = Ce fichier n’est pas du texte ; il n’y a rien à enregistrer
save-not-loaded = Ce fichier n’est pas encore chargé ; l’enregistrer dès qu’il est là
save-archive-member = C’est un membre d’une archive, il ne peut pas être enregistré seul
save-changed-on-disk = Le fichier a changé sur le disque ; enregistrer de nouveau écrasera ce changement
save-done = { $path } enregistré
save-settings-reloaded = Réglages rechargés
save-failed = Échec de l’enregistrement : { $error }
save-untitled = Sans titre
save-as-failed = Échec de l’enregistrement sous : { $error }

# Modifications non enregistrées et vues en lecture seule.
unsaved-title = Modifications non enregistrées
unsaved-in-archive = dans une archive
unsaved-cost-window = { $count ->
    [one] Fermer la fenêtre perd la modification d’un fichier.
   *[other] Fermer la fenêtre perd les modifications de { $count } fichiers.
}
unsaved-cost-tab = Fermer cet onglet perd ses modifications.
unsaved-save-all = Tout enregistrer (S)
unsaved-save = Enregistrer (S)
unsaved-dont-save = Ne pas enregistrer (D)
unsaved-cancel = Annuler (Échap)
readonly-refused = { $reason } : pour modifier, choisir à gauche une configuration modifiable
readonly-big = Ouvert en lecture seule parce que le fichier est volumineux
readonly-forced = Fichier volumineux en lecture seule forcée
readonly-view = Cette vue est en lecture seule
readonly-big-chip = Fichier volumineux ({ $megabytes } Mo) ouvert en lecture seule · cliquer sur la configuration à droite pour modifier

# Boutons de fenêtre et menu des onglets.
win-close-app = Fermer le programme (tous les onglets se ferment)
win-maximize = Agrandir / restaurer
win-minimize = Réduire
tab-rename = Renommer
tab-copy-path = Copier l’adresse du fichier
tab-path-hint = Clic droit pour copier
tab-close = Fermer

# JSON, images, la ligne de mode, les liens et le zoom.
json-bad-at = Ligne { $line }, colonne { $column } : { $reason }
json-more-hidden = …et { $hidden ->
    [one] un autre élément
   *[other] { $hidden } autres éléments
} non dépliés
json-copy-path = Copier le chemin
json-copy-value = Copier la valeur
pic-image = Image
pic-caption = Légende
pic-caption-hint = Ce que montre l’image
pic-url = Adresse
pic-url-hint = Chemin ou adresse web de l’image
dialog-replace = Remplacer
dialog-insert = Insérer
dialog-cancel = Annuler
strip-mode-normal = Normal
strip-mode-extend = Étendre
strip-mode-insert = Insérer
strip-mode-hint = Touches : Helix, mode { $name }. i insère, Échap revient ; voir Aide → Raccourcis
strip-crlf-hint = Cliquer pour changer la fin de ligne
strip-config-hint = Cliquez pour choisir la configuration
side-link = Lien
side-text = Texte
side-url = Adresse
side-url-hint = Lien vers une page web existante
zoom-hint = Zoom actuel : 100 % vaut un pixel d’image par point
zoom-out = Réduire d’un quart, jusqu’à 10 %
zoom-in = Agrandir d’un quart, jusqu’à 400 %
zoom-fit = Taille réelle
zoom-fit-hint = Revenir à 100 % : un pixel d’image par point

# Messages sur les fichiers, les sauvegardes et les sessions.
notice-link-missing = Ce lien pointe vers un fichier absent : { $path }
notice-shortcut-missing = Le raccourci pointe vers un endroit absent : { $path }
notice-shortcut-unreadable = Impossible de lire l’endroit de ce raccourci : { $path }
notice-folder-opened = Dossier ouvert
notice-renamed = Renommé en { $name }
notice-rename-failed = Échec du renommage : { $error }
notice-rename-exists = Le fichier cible existe déjà ; il n’a pas été remplacé.
notice-restored-backup = { $path } restauré depuis la sauvegarde d’après plantage
notice-restored-buffers = { $count ->
    [one] Un tampon non enregistré restauré
   *[other] { $count } tampons non enregistrés restaurés
}
tab-untitled = Sans titre
tab-restored-buffer = Tampon restauré
tab-restored-origin = Restauré : { $origin }
skip-dirty = modifications non enregistrées
skip-unreadable = impossible à lire
skip-not-text = pas du texte
session-over-limit = { $over ->
    [one] un onglet au-delà de la limite de { $max }
   *[other] { $over } onglets au-delà de la limite de { $max }
}
session-missing-files = { $missing ->
    [one] le fichier d’un onglet a disparu
   *[other] les fichiers de { $missing } onglets ont disparu
}
session-some-lost = La dernière session a perdu { $count ->
    [one] un onglet
   *[other] { $count } onglets
} : { $list }
list-sep = { ", " }

# Panneaux, barre de recherche, page binaire et l’avis de rendu logiciel.
outline-close = Fermer
outline-contents = Sommaire
outline-title = Symboles · { $count ->
    [one] une entrée
   *[other] { $count } entrées
}
outline-empty = Ce fichier n’a aucune déclaration à lister
outline-line = ligne { $line }
find-hint = Chercher dans le dossier
find-scanning = { $count ->
    [one] 1 occurrence
   *[other] { $count } occurrences
} · recherche…
find-none = Ni le texte ni les noms ne contiennent « { $query } »
find-done = { $count ->
    [one] 1 occurrence
   *[other] { $count } occurrences
} · { $files ->
    [one] un fichier
   *[other] { $files } fichiers
}
binary-title = Ceci ressemble à un fichier binaire
binary-not-text = Ses octets ne sont pas du texte ; il n’y a rien à modifier ici.
binary-hint = Vous pouvez voir les octets en hexadécimal, ou choisir une configuration qui le rend.
binary-hex = Vue hexadécimale
binary-pick = Choisir une configuration…
notice-no-settings-file = Cette machine n’a pas de fichier de réglages à ouvrir
notice-software-render = Pas de pilote graphique utilisable ; dessin logiciel avec WARP (lent). Utiliser --software ou renderer = software

# Libellés d’outils, ouverture rapide, dépôt, remplacements et la ligne de forme du tableau.
family-mono = Chasse fixe
family-serif = Serif
family-sans = Sans serif
family-custom = Police du système
tool-goto = Aller à la ligne
tool-find = Rechercher
tool-wrap = Renvoi
quick-title = Ouverture rapide
quick-hint = Saisir un nom de fichier…
quick-none = Aucun fichier correspondant · Échap ferme
quick-keys = ↑↓ choisir · Entrée ouvre · Échap ferme
drop-one = Déposer pour ouvrir ce fichier
drop-many = Déposer pour ouvrir ces { $count } fichiers
drop-opened-one = Fichier déposé ouvert
drop-opened-many = { $count } fichiers déposés ouverts
rename-hint = Saisir un nouveau nom et appuyer sur Entrée (Échap annule)
notice-read-only-view = Lecture seule : passer à une configuration qui peut modifier
notice-no-zoom = Cette configuration n’a pas de zoom à régler
replace-one-left = Un remplacé · { $left } restants
replace-count = { $count ->
    [one] un
   *[other] { $count }
} remplacé
replace-all-done = Tous les { $count ->
    [one] un
   *[other] { $count }
} remplacés
find-file-lines = Le fichier n’a que { $lines ->
    [one] une ligne
   *[other] { $lines } lignes
}
csv-shape = { $rows } lignes × { $columns } colonnes
csv-shape-truncated = { $rows } lignes × { $columns } colonnes (seules les { $max } premières lignes sont affichées)
csv-editing-cell =   ·  Cellule en cours d’édition : Entrée valide, Échap annule
csv-cell-at =   ·  ligne { $row }, colonne { $column } · Ctrl+C copie
tool-tip = { $name } ({ $keys })
notice-external-changed = { $count ->
    [one] Un onglet a changé sur le disque ; enregistrer écraserait la modification venue de l’extérieur
   *[other] { $count } onglets ont changé sur le disque ; enregistrer écraserait les modifications venues de l’extérieur
}
notice-reloaded-external = { $count ->
    [one] Un fichier modifié à l’extérieur a été rechargé
   *[other] { $count } fichiers modifiés à l’extérieur ont été rechargés
}
find-regex-partial = Regex : les { $mb } premiers Mo ont été parcourus ; Entrée parcourt tout le fichier
notice-bad-regex = Expression régulière invalide : { $error }
enc-binary = Binaire
enc-lossy = UTF-8 (avec pertes)
page-zoom = Zoom %
svg-in-archive = Un SVG dans une archive ne peut pas encore être affiché
svg-failed = Le SVG n’a pas pu être rendu : { $error }
image-in-archive = Une image dans une archive ne peut pas encore être affichée
hex-empty = Ce fichier est vide
hex-unreadable = Ces octets n’ont pas pu être lus : { $error }
md-link-text = texte du lien
md-column-header = Colonne { $n }
open-missing = { $path } n’a pas pu être ouvert : le fichier n’existe pas
shell-no-window = Impossible d’ouvrir une fenêtre : { $error }
shell-no-surface = Cette fenêtre ne peut pas être dessinée en logiciel : { $error }
save-failed-unsaved = { $name } n’a pas été enregistré ; la fenêtre reste ouverte
save-failed-reason = { $name } n’a pas été enregistré : { $reason } ; la fenêtre reste ouverte
editable-now = Modifiable maintenant : tout le fichier est chargé ({ $mb } Mo, environ { $ms } ms, environ { $mem } Mo de mémoire)
fold-marker = ⋯ { $hidden } lignes
member-unreadable = Impossible de lire ce membre : { $error }
busy-reflow = Recomposer { $done } lignes sur { $rows }
busy-layout = Ajustement de la mise en page…
busy-loading = Chargement { $mb } Mo · { $pct } %
complete-symbol = Symbole
complete-word = Mot
complete-keyword = Mot-clé
complete-builtin-title = Complétion de mots
complete-manual = Manuel
complete-auto = Automatique
recent-empty = (aucun fichier ouvert pour l’instant)
shortcuts = Raccourcis
probe-compile = La requête n’a pas pu être compilée : { $error }
rename = Renommer
rename-enter = Renommer (Entrée)
cancel-esc = Annuler (Échap)
window-moved = Fenêtre déplacée vers l’octet { $byte } environ (un gros fichier s’édite par fenêtre ; aller à la ligne et rechercher la déplacent)
frame-skipped = Erreur interne : cette image a été ignorée (détails dans %TEMP%\\silens-panic.log)

config-default = Par défaut
config-readonly = Lecture seule
config-table = Tableau
config-hex = Hex
config-image = Image
aspect-render = lecture seule
aspect-edit = modifier
json-parse-failed = Le JSON n’a pas pu être analysé : { $error }
outline-untitled = Sans titre
md-code-language = Langue

# The line-ending and character-count parts of the status strip.
strip-eol-hint = Cliquez pour choisir la fin de ligne
strip-eol-crlf = Windows (CRLF)
strip-eol-lf = Unix (LF)
status-chars = { $count } caractères
strip-encoding-hint = Cliquez pour choisir l'encodage
status-encoding-read = Fichier relu comme { $name }
status-encoding-save-as = Modifié, donc { $name } s'appliquera à l'enregistrement

# Settings page
settings-title = Paramètres
settings-switch-on = Activé
settings-switch-off = Désactivé
settings-group-appearance = Apparence
settings-group-editor = Éditeur
settings-group-window = Fenêtre
settings-group-keys = Clavier
settings-group-session = Session
settings-group-configuration = Configuration
settings-search = Rechercher des paramètres
settings-reload = Recharger les paramètres
settings-restore = Restaurer les valeurs par défaut
settings-reset-one = Restaurer la valeur par défaut
settings-restore-confirm = Rétablir tous les paramètres par défaut pour cette langue d’interface ? Le fichier settings.conf actuel est conservé une fois sous settings.conf.bak. Les documents non enregistrés restent intacts.
settings-restore-yes = Restaurer les valeurs par défaut
settings-reloaded = Paramètres rechargés
settings-reload-failed = Impossible de recharger les paramètres ; les paramètres précédents restent actifs
settings-save-invalid = Les paramètres n’ont pas été enregistrés : corrigez d’abord les problèmes ci-dessous
settings-file-changed = Le fichier de paramètres a changé sur le disque. Cliquez sur Recharger les paramètres pour l’appliquer.
settings-restored = Paramètres restaurés par défaut
settings-repaired = Fichier de paramètres réparé et rechargé
settings-repaired-draft = Document de paramètres réparé ; enregistrez pour appliquer
settings-repair-clean = Le fichier de paramètres est déjà complet
settings-repair-missing = Aucun fichier de paramètres à réparer
settings-repair-failed = Impossible de réparer le fichier de paramètres
settings-indentation = Indentation
settings-tab-width = Largeur de tabulation
settings-indent-tabs = Insérer des tabulations au lieu d’espaces
settings-renderer = Moteur de rendu
settings-restart-note = Le moteur de rendu sera appliqué au prochain démarrage.
view-theme-light = Clair
view-theme-dark = Sombre
config-outline = Plan
menu-file-reload_settings = Recharger les paramètres
menu-file-repair_settings = Réparer les paramètres
menu-file-restore_defaults = Restaurer les paramètres par défaut
view-mica = Arrière-plan Mica
view-theme-name = Pack de thème
view-theme-pack = Activer le pack de thème
view-font-file = Fichier de police
view-sidebar-open = Afficher la barre latérale
view-sidebar-width = Largeur de la barre latérale
view-tools = Boutons de la barre d’outils

settings-font-file-hint = Fichier de police (.ttf / .otf)
settings-number-range = Saisissez un nombre entre { $min } et { $max }.
settings-number-whole = Saisissez un nombre entier entre { $min } et { $max }.
settings-pick-file = Choisir un fichier…
settings-pick-folder = Choisir un dossier…
settings-font-file-filter = Polices (*.ttf;*.otf)
settings-note-appearance = Les modifications s’appliquent après l’enregistrement. Le thème suit le système jusqu’à ce que vous choisissiez clair ou sombre.
settings-note-editor = Ces options déterminent l’affichage et l’édition des documents : retour à la ligne, indentation et fichiers volumineux.
settings-note-window = La langue, la barre latérale et l’apparence de la fenêtre sont mémorisées pour le prochain lancement.
settings-note-keys = Les raccourcis s’appliquent lorsqu’un document a le focus. **Enregistrez** après modification ; séparez plusieurs combinaisons par des virgules.
settings-guide = Besoin d’aide ? Consultez [Premiers pas](https://github.com/5-6-1/silens/blob/main/README.md), la [documentation](https://github.com/5-6-1/silens/blob/main/docs/README.md) ou [signalez un problème](https://github.com/5-6-1/silens/issues).
settings-line-error = Ligne { $line } : { $message }
settings-required-missing = Paramètre obligatoire manquant : { $name }

settings-hint-key_mode = Mode de clavier : normal utilise les liaisons par défaut, helix ajoute la sélection façon Helix.
settings-hint-lsp-enabled = Interrupteur global des services de langue ; chaque projet reste approuvé séparément.
settings-hint-lsp-inlay_hints = Affiche les types et noms de paramètres déduits par le serveur de langue.
settings-hint-lsp-on_type_formatting = Demander au serveur de langue de formater le document pendant la saisie.
settings-hint-lsp-semantic_colors = Colorer les jetons selon les informations sémantiques du serveur de langue.
settings-hint-font_size = Taille de police en pixels (6–96) ; appliquée immédiatement.
settings-hint-font = Index de la police prédéfinie (0–3) ; appliqué immédiatement.
settings-hint-wrap = Renvoie les longues lignes au lieu de défiler horizontalement ; immédiat.
settings-hint-auto_load_large = Charge entièrement les gros fichiers automatiquement ; sinon ils s’ouvrent en lecture seule jusqu’à confirmation.
settings-hint-mica = Utilise l’arrière-plan translucide Mica de Windows (à l’enregistrement).
settings-hint-tab_width = Largeur d’une tabulation en espaces (1–16).
settings-hint-indent_tabs = Insère des tabulations au lieu d’espaces avec la touche Tab.
settings-hint-theme = Suit le thème du système ou force clair/sombre ; immédiat.
settings-hint-lang = Langue de l’interface ; auto suit le système, les changements sont immédiats.
settings-hint-theme_name = Nom du pack de thème ; utilisé quand « Activer le pack de thème » est activé.
settings-hint-theme_pack = Applique ce pack de thème sur la palette claire/sombre lorsqu'il est activé.
settings-hint-brightness = Décalage de luminosité (-20 à 20) ; 0 laisse inchangé.
settings-hint-renderer = Moteur de rendu, effectif au prochain lancement : auto, glow, wgpu ou software.
settings-hint-font_file = Chemin d’une police personnalisée (.ttf/.otf) ; vide utilise les polices intégrées.
settings-hint-sidebar_open = Affiche la barre latérale à l’ouverture de la fenêtre.
settings-hint-sidebar_width = Largeur de la barre latérale en pixels (140–480).
settings-hint-tools = Noms des boutons de la barre d’outils séparés par des virgules ; vide utilise les boutons par défaut.

# Shortcut recorder
settings-shortcut-record = Enregistrer
settings-shortcut-clear = Effacer
settings-shortcut-listening = Appuyez sur une combinaison… Échap annule
settings-shortcut-conflict = Aussi associé à { $name }.
settings-shortcut-replace = Remplacer
settings-shortcut-cancel = Annuler

# Language services
lsp-status-on = activé
lsp-status-could-not-start = impossible de démarrer
lsp-status-stopped = arrêté
lsp-status-starting = démarrage
lsp-status-needs-approval = en attente d’autorisation
lsp-status-indexing = indexation
lsp-status-ready = prêt
lsp-status-failed = échec
lsp-failure-unexpected = Le serveur de langage s’est arrêté de manière inattendue.
lsp-failure-timeout = Le serveur de langage n’a pas répondu à temps.
lsp-status-counts = Erreurs : { $errors } · Avertissements : { $warnings }
lsp-panel-intro = Les serveurs de langage externes sont facultatifs et désactivés par défaut.
lsp-panel-trust = Les serveurs peuvent exécuter du code du projet. Activez-les uniquement pour les projets de confiance.
lsp-panel-enable = Activer les services de langage
lsp-panel-open-editable = Ouvrez un fichier source modifiable dans un langage pris en charge.
lsp-panel-target = Langage : { $language } · Projet : { $project }
lsp-panel-command = Commande : { $command }
lsp-panel-approve = Activer pour ce projet
lsp-panel-retry = Réessayer le serveur
lsp-panel-stop = Arrêter le serveur
lsp-panel-start = Démarrer le serveur
lsp-panel-start-failed = Impossible de démarrer : { $message }
lsp-panel-status = État : { $status }
lsp-panel-status-message = État : { $status } — { $message }
lsp-panel-log = Journal du serveur
lsp-panel-diagnostics = Diagnostics : { $count }
lsp-panel-shortcuts-1 = F12 définition · Ctrl+K survol · Ctrl+Space complétion · Shift+F12 références
lsp-panel-shortcuts-2 = Ctrl+Shift+I formater · F2 renommer · Ctrl+. actions de code
lsp-popup-hover = Informations au survol
lsp-popup-completion = Complétion
lsp-popup-locations = Emplacements
lsp-popup-references = Références
lsp-popup-implementations = Implémentations
lsp-popup-actions = Actions de code
lsp-popup-close = Échap ferme
lsp-popup-hint = ↑/↓ choisir · Entrée appliquer · Échap fermer
lsp-rename-title = Renommer le symbole
lsp-rename-hint = Nouveau nom
lsp-rename-confirm = Renommer
lsp-rename-live-hint = Saisissez un nouveau nom · Entrée valide · Échap annule
lsp-severity-error = erreur
lsp-severity-warning = avertissement
lsp-severity-info = information
lsp-severity-hint = indication
lsp-notice-no-server = Aucun serveur de langage n’est en cours d’exécution pour ce fichier
lsp-notice-applied = Appliqué
lsp-notice-request-failed = Échec de la requête
lsp-notice-no-hover = Pas d’informations au survol ici
lsp-notice-no-definition = Aucune définition trouvée
lsp-notice-no-references = Aucune référence trouvée
lsp-notice-already-formatted = Déjà formaté
lsp-notice-tab-closed = L’onglet à formater a été fermé
lsp-notice-formatted = Formaté
lsp-notice-renamed = Renommé
lsp-notice-nothing-to-rename = Rien à renommer
lsp-notice-no-completions = Aucune suggestion de complétion
lsp-notice-no-actions = Aucune action de code applicable
lsp-notice-no-changes = Aucune modification
lsp-notice-action-made-no-edit = Cette action n’a effectué aucune modification
lsp-notice-command-no-name = Cette commande n’a pas de nom
lsp-notice-new-name-first = Saisissez d’abord un nouveau nom
lsp-notice-timeout = { $name } n’a pas répondu à { $method }
lsp-notice-stopped = { $name } s’est arrêté : { $reason }
lsp-notice-exit-code = (code de sortie { $code })
lsp-panel-inlay-hints = Indices en incrustation
lsp-panel-inlay-hints-hint = Afficher les types déduits et les noms de paramètres à côté du code.
lsp-panel-semantic-colors = Couleurs sémantiques
lsp-panel-semantic-colors-hint = Distinguer paramètres, champs, méthodes et types grâce aux jetons Rust.
lsp-panel-on-type-formatting = Formater pendant la saisie
lsp-panel-on-type-formatting-hint = Demander au serveur de langue de formater sur les caractères déclencheurs pris en charge.
lsp-panel-quick-fix = Correction rapide
lsp-popup-signature = Aide à la signature
lsp-signature-hint = Paramètre actuel mis en évidence · Échap ferme
lsp-rename-preview-title = Aperçu du renommage
lsp-codeaction-preview-title = Aperçu de l'action de code
lsp-notice-stale = Le fichier a changé après la préparation de ces modifications. Rien n'a été appliqué.
lsp-notice-no-implementations = Aucune implémentation trouvée
lsp-notice-no-type-definition = Aucune définition de type trouvée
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
