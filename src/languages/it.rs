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
        let regex = regex::Regex::new(r"^[0-9a-z]").unwrap();
        regex.is_match(text_after_boundary)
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

    #[test]
    fn last_word_follows_the_elided_article() {
        for (text, expected) in [
            ("", ""),
            ("Parla con l'avv", "avv"),
            ("dell'U.E", "E"),
            ("l'al'b", "b"),
            ("fine ", ""),
            ("fine.", ""),
            ("una\u{a0}frase", "frase"),
        ] {
            assert_eq!(Italian {}.get_last_word(text), expected, "{text:?}");
        }
    }
}
