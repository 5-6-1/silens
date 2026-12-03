//! One definition of "this line matches", shared by the document and the folder search.
//!
//! The find bar has three switches — case, regular expression, whole word — and the sidebar used to
//! ignore all three: it lowercased the query and the line and asked `contains`. Two answers to
//! "does this match" is how a file search and a folder search disagree about the same word.

/// The three switches, as one value to pass around.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) struct Options {
    /// Match case exactly.
    pub(crate) case: bool,
    /// Treat the query as a regular expression.
    pub(crate) regex: bool,
    /// Only match where the word is not part of a longer one.
    pub(crate) whole: bool,
}

/// A query compiled once and asked about many lines.
pub(crate) struct Matcher {
    /// The literal to look for, lowercased when case-insensitive; unused for a regex.
    needle: String,
    compiled: Option<regex::Regex>,
    options: Options,
}

impl Matcher {
    /// Compile `query`; an invalid pattern comes back as its error message.
    pub(crate) fn new(query: &str, options: Options) -> Result<Self, String> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return Ok(Self { needle: String::new(), compiled: None, options });
        }
        if options.regex {
            let source = format!("{}{trimmed}", if options.case { "" } else { "(?i)" });
            let compiled = regex::Regex::new(&source).map_err(|error| error.to_string())?;
            return Ok(Self { needle: String::new(), compiled: Some(compiled), options });
        }
        let needle = if options.case { trimmed.to_owned() } else { trimmed.to_lowercase() };
        Ok(Self { needle, compiled: None, options })
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.compiled.is_none() && self.needle.is_empty()
    }

    /// Whether `line` contains a match.
    pub(crate) fn is_match(&self, line: &str) -> bool {
        if self.is_empty() {
            return false;
        }
        if let Some(compiled) = &self.compiled {
            return compiled.is_match(line);
        }
        let haystack;
        let haystack: &str = if self.options.case {
            line
        } else {
            haystack = line.to_lowercase();
            &haystack
        };
        if !self.options.whole {
            return haystack.contains(&self.needle);
        }
        // A whole-word match starts and ends where the text does not continue the word.
        let mut from = 0;
        while let Some(offset) = haystack[from..].find(&self.needle) {
            let start = from + offset;
            let end = start + self.needle.len();
            if !continues_word(haystack, start, end) {
                return true;
            }
            from = end.max(start + 1);
        }
        false
    }

    /// Byte ranges of every match in `text`.
    ///
    /// The document path still asks its configuration (a table searches its cells, a document its
    /// body), so this half is used by the tests today and by that path when it is unified.
    pub(crate) fn ranges(&self, text: &str) -> Vec<(usize, usize)> {
        if self.is_empty() {
            return Vec::new();
        }
        if let Some(compiled) = &self.compiled {
            return compiled.find_iter(text).map(|found| (found.start(), found.end())).collect();
        }
        let mut hits = Vec::new();
        let mut from = 0;
        while from < text.len() {
            let found = if self.options.case {
                text[from..].starts_with(&self.needle).then(|| from + self.needle.len())
            } else {
                ends_ignoring_case(text, from, &self.needle)
            };
            match found {
                Some(end) => {
                    if !self.options.whole || !continues_word(text, from, end) {
                        hits.push((from, end));
                    }
                    from = end.max(from + 1);
                }
                // One character forward, not one byte: a byte into a character is where a
                // replacement would slice a CJK word in half.
                None => from += text[from..].chars().next().map_or(1, char::len_utf8),
            }
            if hits.len() > 20_000 {
                break;
            }
        }
        hits
    }
}

/// Where a case-insensitive match of `needle` ends, if one starts at `start`.
///
/// The offsets are the *original* text's. Searching a lowercased copy and reusing its offsets is
/// what makes a match land inside a character once the text is not ASCII ("İ" lowers to two
/// chars), so the comparison walks both sides character by character instead.
fn ends_ignoring_case(text: &str, start: usize, needle: &str) -> Option<usize> {
    let mut at = start;
    for wanted in needle.chars() {
        let character = text[at..].chars().next()?;
        let mut lowered = character.to_lowercase();
        if lowered.next() != Some(wanted) || lowered.next().is_some() {
            return None;
        }
        at += character.len_utf8();
    }
    Some(at)
}

/// Whether the text just before `start` or just after `end` continues the same word.
///
/// Named for what it answers: a match inside a longer word is *not* a whole-word match.
fn continues_word(text: &str, start: usize, end: usize) -> bool {
    let before = text[..start].chars().next_back().is_some_and(is_word_char);
    let after = text[end..].chars().next().is_some_and(is_word_char);
    before || after
}

fn is_word_char(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options(case: bool, regex: bool, whole: bool) -> Options {
        Options { case, regex, whole }
    }

    #[test]
    fn the_three_switches_mean_one_thing_here() {
        let plain = Matcher::new("needle", options(true, false, false)).expect("ok");
        assert!(plain.is_match("a needle here"));
        assert!(!plain.is_match("a NEEDLE here"), "case matters when asked");

        let loose = Matcher::new("needle", options(false, false, false)).expect("ok");
        assert!(loose.is_match("a NEEDLE here"));

        let whole = Matcher::new("needle", options(false, false, true)).expect("ok");
        assert!(whole.is_match("a needle."));
        assert!(!whole.is_match("needlepoint"), "part of a longer word");

        let regex = Matcher::new(r"ne+dle", options(true, true, false)).expect("ok");
        assert!(regex.is_match("neeedle"));
        assert!(Matcher::new("(", options(true, true, false)).is_err(), "the error is reported");
    }

    #[test]
    fn ranges_and_is_match_agree() {
        let matcher = Matcher::new("ab", options(true, false, true)).expect("ok");
        assert_eq!(matcher.ranges("ab cab ab"), vec![(0, 2), (7, 9)]);
        assert!(matcher.is_match("ab cab ab"));
        assert!(!matcher.is_match("abcs"));
    }

    #[test]
    fn ranges_point_into_the_text_that_was_searched() {
        // A case-insensitive hit reports the original offsets, so slicing with them gives the
        // matched word back — the check a replacement depends on.
        let matcher = Matcher::new("needle", options(false, false, false)).expect("ok");
        let text = "a NEEDLE and a needle";
        let ranges = matcher.ranges(text);
        assert_eq!(ranges.len(), 2);
        let words: Vec<&str> = ranges.iter().map(|(start, end)| &text[*start..*end]).collect();
        assert_eq!(words, vec!["NEEDLE", "needle"]);

        // `İ` lowers to two chars; offsets taken from the lowered copy would land mid-character.
        let dotted = Matcher::new("i", options(false, false, false)).expect("ok");
        let text = "İstanbul i";
        // Only the standalone `i` matches: `İ` lowers to two chars, so the one-char comparison
        // refuses it — and the offsets it does report are boundaries of the original text.
        assert_eq!(dotted.ranges(text), vec![(10, 11)]);
        assert_eq!(&text[10..11], "i");
    }

    #[test]
    fn a_chinese_word_has_no_spaces_to_lean_on() {
        // CJK has no spaces, so every character is a word character: whole-word keeps the
        // document search's own rule rather than inventing a second one.
        let matcher = Matcher::new("中文", options(true, false, true)).expect("ok");
        assert!(!matcher.is_match("这是中文测试"));
    }
}
