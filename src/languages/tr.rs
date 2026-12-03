use rustc_hash::FxHashSet;
use std::sync::LazyLock;

use regex::Regex;

use super::Language;
use super::parse_lowercase_word_list;

#[derive(Debug, Clone)]
pub struct Turkish {}

static TURKISH_ABBREVIATIONS: LazyLock<FxHashSet<String>> =
    LazyLock::new(|| parse_lowercase_word_list([include_str!("./abbrev/tr.txt")]));

// Turkish writes ordinals as a digit and a period ("3. taksit", "15. yüzyıl"),
// so a lowercase word after a period and a space continues the sentence,
// including words that start with a Turkish letter (ç, ğ, ı, ö, ş, ü). A digit
// continues only right after the period ("1.250"): after a space it starts a
// new sentence ("Toplam 3 taksit var. 2 tanesi ödendi.").
static TURKISH_CONTINUE_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:[0-9]|\W*[a-zçğıöşüâîû])").unwrap());

static TURKISH_ELLIPSIS_CONTINUE_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s+[0-9a-zçğıöşüâîû]").unwrap());

impl Language for Turkish {
    fn get_abbreviations(&self) -> &FxHashSet<String> {
        &TURKISH_ABBREVIATIONS
    }

    fn continue_in_next_word(&self, text_after_boundary: &str) -> bool {
        TURKISH_CONTINUE_REGEX.is_match(text_after_boundary)
    }

    fn is_ellipsis_continuation(&self, text_after_run: &str) -> bool {
        TURKISH_ELLIPSIS_CONTINUE_REGEX.is_match(text_after_run)
    }
}

#[cfg(test)]
mod tests {
    use crate::languages::tests::run_language_tests;

    use super::*;

    #[test]
    fn test_segment() {
        run_language_tests(Turkish {}, "tests/tr.txt");
    }

    #[test]
    fn test_ellipsis_before_turkish_lowercase_continues() {
        let tr = Turkish {};
        assert_eq!(
            tr.segment("Bekledim... ışıklar yandı. Sonra gittim."),
            vec!["Bekledim... ışıklar yandı. ", "Sonra gittim."]
        );
    }
}
