//! The suffix tables: what the bundled grammar set can colour, and the neighbours to
//! borrow when it cannot.
//!
//! Kept apart from the configurations so the data stays data: the tables are long, they
//! change when the grammar set is upgraded, and nothing in them has behaviour.

/// Everything the bundled grammar set can colour, lower-cased and sorted, space separated.
///
/// This is the set's own extension table, so a suffix that some grammar claims is coloured
/// without anyone maintaining a wish list: `.tf`, `.properties`, `.env`, `.nix`, `.svelte`,
/// `.dart` and five hundred more arrived this way. Names that are not suffixes live in the
/// same table, because bat encodes `Dockerfile`, `Makefile` and `Cargo.lock` as
/// "extensions" too, so one lookup answers "does anything know how to colour this file".
///
/// A string rather than an array keeps 569 entries to a few lines; a static table, rather
/// than a query, keeps the grammar set and its memory unloaded until a file that will use
/// it opens. `every_extension_the_set_knows_is_listed` keeps the table honest when the set
/// is upgraded.
pub(crate) const SUFFIXES: &str = concat!(
    ".bash_aliases|.bash_completions|.bash_functions|.bash_login|.bash_logout|",
    ".bash_profile|.bash_variables|.bashrc|.coveragerc|.dockerfile|",
    ".editorconfig|.env|.env.default|.env.defaults|.env.dev|.env.development|",
    ".env.development.local|.env.dist|.env.dusk.local|.env.example|.env.local|",
    ".env.prod|.env.production|.env.production.local|.env.sample|.env.staging|",
    ".env.template|.env.test|.env.test.local|.env.testing|.envrc|.exrc|",
    ".flaskenv|.git|.gitattributes|.gitconfig|.gitignore|.gitlint|.gitmodules|",
    ".gvimrc|.hgrc|.htaccess|.htgroups|.htpasswd|.mailmap|.nvimrc|.profile|",
    ".pylintrc|.textmate_init|.vimrc|.zlogin|.zlogout|.zprofile|.zshenv|",
    ".zshrc|1|2|3|4|5|6|7|8|9|_exrc|_gvimrc|_vimrc|ad|adb|adoc|adp|ads|",
    "appfile|applescript|appraisals|as|asa|asciidoc|ash|asm|asp|attributes|",
    "authorized_keys|authorized_keys2|awk|babel|bash|bat|bazel|berksfile|bib|",
    "bnsh|bnsi|brewfile|bsh|build|builder|bzl|c|c++|cabal|cakefile|capfile|",
    "cargo.lock|cc|cfc|cfg|cfm|cfml|cgi|cheffile|cjs|cl|clisp|clj|cljc|cljs|",
    "cls|cm|cmake|cmakecache.txt|cmakelists.txt|cmd|cmd-help|coffee|",
    "coffee.erb|commit_editmsg|comp|conf|conf.erb|config.ru|cp|cpp|cpuinfo|",
    "cpy|cr|cron.d|crontab|crypttab|cs|cson|css|css.erb|css.less|css.liquid|",
    "csv|csx|cts|cxx|d|dart|ddl|deliverfile|desktop|di|diff|dml|dockerfile|",
    "done.txt|dot|dpr|dtml|ebuild|eclass|edn|el|elm|emakefile|eml|env|",
    "env.example|env.sample|env.template|envvars|epp|erb|erbsql|erl|es6|",
    "escript|ex|ex.re|exclude|exs|f|f03|f08|f77|f90|f95|fasl|fastcgi_params|",
    "fastfile|fcgi|fish|for|fpp|frag|fs|fsh|fshader|fsi|fstab|fsx|gd|gemfile|",
    "gemspec|geom|git-rebase-todo|gitattributes|gitconfig|gitignore|gitlog|",
    "glsl|gnu|gnumakefile|gnuplot|go|go.mod|go.sum|go.work|gopkg.lock|gp|gpl|",
    "gpr|gql|gradle|graphql|graphqls|groff|groovy|group|gs|gsh|gshader|",
    "guardfile|gv|gvimrc|gvy|gyp|gypi|h|h++|h++.in|h.in|haml|hcl|help|hgrc|hh|",
    "hh.in|hosts|hpp|hpp.in|hrl|hs|htaccess|htc|htgroups|htm|htm.j2|html|",
    "html.eex|html.erb|html.j2|html.leex|html.twig|htpasswd|http|hxx|hxx.in|",
    "idr|inc|inf|ini|inl|ipp|ipynb|irbrc|j2|java|jbuilder|jenkinsfile|jinja|",
    "jinja2|jl|jq|js|js.erb|json|jsonnet|jsp|jsx|known_hosts|known_hosts.old|",
    "kt|kts|l|lean|less|lhs|libjsonnet|libsonnet|lisp|ll|lng|log|ls|ls.erb|",
    "lsp|ltx|lua|m|mac|mailmap|mak|make|makefile|makefile.am|makefile.in|man|",
    "markdn|markdown|matlab|mboxz|mbx|md|mdown|mediawiki|meminfo|merge_msg|",
    "mesh|mime.types|mjs|mk|ml|mli|mll|mly|mm|msg|mtab|mts|mud|namelist|nasm|",
    "nginx.conf|nim|nimble|nims|ninja|nix|nsdinc|nsh|nsi|ocamlmakefile|odin|",
    "opml|org|p|pas|passwd|patch|pb.txt|pbtxt|pc|pdm.lock|php|php3|php4|php5|",
    "php7|phps|phpt|phtml|pip|pipfile|pipfile.lock|pkgbuild|pl|plot|plt|pm|",
    "pmc|pod|podfile|podspec|poetry.lock|pp|prawn|properties|proto|proto.text|",
    "protobuf|protodevel|prototxt|ps1|psd1|psm1|pub|purs|pxd|pxd.in|pxi|",
    "pxi.in|py|py3|pyi|pyw|pyx|pyx.in|qml|qmlproject|r|rabl|rahit|rails|rake|",
    "rakefile|rantfile|rb|rbx|rcall|rchit|rd|re|reg|rego|requirements.in|",
    "requirements.txt|resolv.conf|resource|rest|rgen|rhtml|rint|rjs|rkt|rmiss|",
    "rng|robot|rprofile|rpy|rs|rss|rst|ruby.rail|rxml|s|sass|sbt|sc|scala|",
    "scanfile|scgi_params|scm|sconscript|sconstruct|script editor|scss|sh|",
    "show-nonprintable|shtml|sig|simplecov|skim|slakefile|sld|slim|sls|sml|",
    "snakefile|snapfile|sol|sources.list|sql|sql.erb|ss|ssh_config|",
    "sshd_config|strace|sty|styl|stylus|sublime-build|sublime-color-scheme|",
    "sublime-commands|sublime-completions|sublime-keymap|sublime-macro|",
    "sublime-menu|sublime-mousemap|sublime-project|sublime-settings|",
    "sublime-syntax|sublime-theme|sv|svelte|svg|svh|svlt|swift|syslog|t|tab|",
    "tag_editmsg|task|tcl|tesc|tese|tex|textile|textpb|textproto|tf|tfstate|",
    "tfvars|thor|thorfile|tld|tml|todo.txt|toml|troff|ts|tsv|tsx|twig|typ|url|",
    "uv.lock|uwsgi_params|v|vagrantfile|varlink|vert|vh|vhd|vhdl|vho|vht|vim|",
    "vimhelp|vimrc|vpy|vs|vsh|vshader|vue|vy|wgsl|wiki|wikipedia|wscript|xaml|",
    "xhtml|xhtml.j2|xml|xml.j2|xsd|xslt|yaml|yasm|yaws|yml|zig|zon|zsh|",
);

/// Suffixes whose grammar is a poor fit, and the one to use instead.
///
/// `.conf` is claimed by the nginx grammar, which colours a systemd or a git config as if it
/// were a server block; `.fs` is claimed by GLSL rather than F#; `BUILD` is claimed by NAnt.
/// A wrong grammar is worse than none, so the three of them are redirected.
pub(crate) const BETTER: &[(&str, &str)] = &[("build", "bzl"), ("conf", "ini"), ("fs", "fsx")];
/// Files the set has no grammar for, and the nearest one to paint them with.
///
/// A real grammar — even a neighbouring language's — reads strings, escapes and nesting far
/// better than a keyword list written by hand, so a close relative beats a bespoke lexer:
/// Gleam is Rust-shaped, Nushell is shell-shaped, ReScript is OCaml, Raku is Perl, WAT is Lisp,
/// and the shader dialects share C's syntax. The colours are right even where the keyword sets
/// differ, which is what a reader looking at a `.gleam` file is asking for.
pub(crate) const APPROXIMATE: &[(&str, &str)] = &[
    (".dockerignore", ".gitignore"),
    ("astro", "html"),
    ("avdl", "proto"),
    ("bas", "cs"),
    ("c0", "c"),
    ("capnp", "proto"),
    ("cue", "go"),
    ("dhall", "hs"),
    ("fbs", "proto"),
    ("geojson", "json"),
    ("gleam", "rs"),
    ("h0", "c"),
    ("haxe", "cs"),
    ("hjson", "json"),
    ("hlsl", "glsl"),
    ("hx", "cs"),
    ("idl", "proto"),
    ("iml", "xml"),
    ("ipr", "xml"),
    ("iws", "xml"),
    ("json5", "json"),
    ("jsonc", "json"),
    ("jsonl", "json"),
    ("just", "makefile"),
    ("justfile", "makefile"),
    ("kdl", "rs"),
    ("metal", "glsl"),
    ("mojo", "py"),
    ("mojom", "proto"),
    ("ndjson", "json"),
    ("nu", "sh"),
    ("p6", "pl"),
    ("pkl", "kt"),
    ("prisma", "kt"),
    ("qmd", "md"),
    ("raku", "pl"),
    ("res", "ml"),
    ("resi", "ml"),
    ("rescript", "ml"),
    ("rmd", "md"),
    ("ron", "rs"),
    ("sed", "sh"),
    ("service", "ini"),
    ("smol", "glsl"),
    ("svx", "svelte"),
    ("thrift", "proto"),
    ("topojson", "json"),
    ("vb", "cs"),
    ("vbs", "cs"),
    ("wat", "lisp"),
    ("🔥", "py"),
];
