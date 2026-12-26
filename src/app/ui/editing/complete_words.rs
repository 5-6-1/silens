//! The words a language reserves, offered alongside the file's vocabulary and outline symbols.
//!
//! One space-separated string per language rather than a table of literals: the list is data,
//! and a line-per-word table makes this file half again as long for no reader's benefit.
//!
//! Kept as literals rather than read from the syntax definition: a completion list needs the
//! words a reader types, not every token a highlighter must colour. Only the languages this
//! program is actually used on are here; anything else simply has no keyword tier. Keywords are
//! ranked after both the outline symbols and words already present in the file.

/// A language's reserved words, chosen by the file's suffix or syntax hint.
pub(crate) fn keywords(hint: &str) -> &'static str {
    match hint {
        "rs" => RUST,
        "py" | "pyi" => PYTHON,
        "js" | "mjs" | "cjs" | "jsx" => JAVASCRIPT,
        "ts" | "tsx" | "mts" | "cts" => TYPESCRIPT,
        "java" => JAVA,
        "c" | "h" => C,
        "cc" | "cpp" | "cxx" | "hpp" | "hh" | "hxx" => CPP,
        "cs" => CSHARP,
        "go" => GO,
        "rb" => RUBY,
        "lua" => LUA,
        "sh" | "bash" | "zsh" => SHELL,
        "sql" => SQL,
        "kt" | "kts" => KOTLIN,
        "swift" => SWIFT,
        "php" => PHP,
        "css" | "scss" | "less" => CSS,
        _ => "",
    }
}

const RUST: &str = "as async await break const continue crate dyn else enum extern false fn for \
if impl in let loop match mod move mut pub ref return self static struct super trait true type \
unsafe use where while";

const PYTHON: &str = "and as assert async await break class continue def del elif else except \
False finally for from global if import in is lambda None nonlocal not or pass raise return \
True try while with yield";

const JAVASCRIPT: &str = "async await break case catch class const continue debugger default \
delete do else export extends false finally for function if import in instanceof let new null of \
return static super switch this throw true try typeof undefined var void while yield";

const TYPESCRIPT: &str = "abstract as async await break case catch class const continue declare \
default delete do else enum export extends false finally for function if implements import in \
instanceof interface keyof let namespace new null private protected public readonly return static \
super switch this throw true try type typeof var void while yield";

const JAVA: &str = "abstract boolean break byte case catch char class const continue default do \
double else enum extends final finally float for if implements import instanceof int interface \
long new null package private protected public return short static super switch synchronized \
this throw throws try void volatile while";

const C: &str = "auto break case char const continue default do double else enum extern float for \
goto if int long register return short signed sizeof static struct switch typedef union unsigned \
void volatile while";

const CPP: &str = "auto bool break case catch char class const constexpr continue default delete \
do double else enum explicit extern false float for friend if inline int long namespace new \
noexcept nullptr operator override private protected public return short sizeof static struct \
switch template this throw true try typename using virtual void volatile while";

const CSHARP: &str = "abstract async await bool break byte case catch char class const continue \
decimal default delegate do double else enum event explicit extern false finally float for \
foreach get if implicit in int interface internal is lock long namespace new null object \
operator out override params private protected public readonly ref return sealed set short \
sizeof static string struct switch this throw true try typeof using var virtual void while";

const GO: &str = "break case chan const continue default defer else fallthrough for func go goto \
if import interface map package range return select struct switch type var";

const RUBY: &str = "alias begin break case class def defined do else elsif end ensure false for if \
in module next nil not or redo rescue retry return self super then true undef unless until when \
while yield";

const LUA: &str = "and break do else elseif end false for function goto if in local nil not or \
repeat return then true until while";

const SHELL: &str = "case do done elif else esac export fi for function if in local readonly \
return set then until while";

const SQL: &str = "ALTER AND AS ASC BEGIN BETWEEN BY CASE COMMIT CREATE DELETE DESC DISTINCT DROP \
ELSE END EXISTS FROM GROUP HAVING IN INDEX INNER INSERT INTO JOIN LEFT LIMIT NOT NULL OFFSET ON \
OR ORDER OUTER RIGHT ROLLBACK SELECT SET TABLE THEN UNION UPDATE VALUES WHEN WHERE";

const KOTLIN: &str = "as break class companion const continue data do else enum false for fun if \
in interface internal is null object open override package private protected public return \
sealed super this throw true try typealias val var when while";

const SWIFT: &str = "as associatedtype break case catch class continue default defer do else enum \
extension false for func guard if import in init inout internal is let nil open private protocol \
public return self static struct switch throw throws true try typealias var where while";

const PHP: &str = "abstract array as break case catch class const continue default do echo else \
elseif empty extends false final finally for foreach function if implements include instanceof \
interface isset namespace new null private protected public require return static switch throw \
trait true try unset use while";

const CSS: &str = "absolute background border color display flex gap grid height inherit margin \
none opacity overflow padding position relative transparent width";

#[cfg(test)]
#[path = "complete_words_tests.rs"]
mod tests;
