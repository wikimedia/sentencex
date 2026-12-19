use rustc_hash::FxHashSet;
use std::sync::LazyLock;

use super::Language;
use super::parse_lowercase_word_list;

#[derive(Debug, Clone)]
pub struct Italian {}

static ITALIAN_ABBREVIATIONS: LazyLock<FxHashSet<String>> =
    LazyLock::new(|| parse_lowercase_word_list([include_str!("./abbrev/it.txt")]));
impl Language for Italian {
    fn get_abbreviations(&self) -> &FxHashSet<String> {
        &ITALIAN_ABBREVIATIONS
    }

    /// The last word, after an elided article: `dell'U.E.` gives `E`, `l'avv` gives `avv`.
    /// Scans back from the end only, so the cost does not depend on the length of `text`.
    fn last_word_rule(&self) -> super::language::LastWordRule {
        super::language::LastWordRule::AfterElision
    }

    fn get_last_word<'a>(&self, text: &'a str) -> &'a str {
        let last_word = text
            .rsplit(|c: char| c.is_whitespace() || c == '.')
            .next()
            .expect("str::rsplit always yields at least one element");

        last_word
            .rsplit("l'")
            .next()
            .expect("str::rsplit always yields at least one element")
    }

    fn continue_in_next_word(&self, text_after_boundary: &str) -> bool {
        // `^[0-9a-z]`, without compiling a regex at each terminator.
        text_after_boundary
            .as_bytes()
            .first()
            .is_some_and(|b| b.is_ascii_digit() || b.is_ascii_lowercase())
    }
}

#[cfg(test)]
mod tests {
    use crate::languages::tests::run_language_tests;

    use super::*;

    #[test]
    fn test_segment() {
        run_language_tests(Italian {}, "tests/it.txt");
    }
}
