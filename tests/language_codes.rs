use sentencex::segment;

// German keeps "am 3. Oktober" together; the English rules split after "3.".
const GERMAN: &str = "Wir sehen uns am 3. Oktober wieder.";
// Portuguese knows "Sra."; the English rules split after it.
const PORTUGUESE: &str = "A Sra. Silva chegou.";

fn uses_rules_of(code: &str, reference: &str, text: &str) -> bool {
    segment(code, text) == segment(reference, text)
}

#[test]
fn region_subtag_falls_back_to_the_base_language() {
    for code in ["de-DE", "de-de", "de-LU", "de_DE"] {
        assert!(
            uses_rules_of(code, "de", GERMAN),
            "{code} should use German rules"
        );
    }
}

#[test]
fn codes_are_matched_case_insensitively() {
    for code in ["DE", "De", "de-AT", "pt-BR", "PT-br"] {
        let (reference, text) = if code.to_ascii_lowercase().starts_with("pt") {
            ("pt", PORTUGUESE)
        } else {
            ("de", GERMAN)
        };
        assert!(
            uses_rules_of(code, reference, text),
            "{code} should use {reference} rules"
        );
    }
}

#[test]
fn several_subtags_are_dropped_one_at_a_time() {
    assert!(uses_rules_of("de-CH-1996", "de", GERMAN));
    assert!(uses_rules_of("pt-Latn-BR", "pt", PORTUGUESE));
}

#[test]
fn surrounding_whitespace_is_ignored() {
    assert!(uses_rules_of(" de-DE ", "de", GERMAN));
}

#[test]
fn unknown_codes_still_use_english() {
    for code in ["xx", "xx-YY", "", "-", "-de"] {
        assert!(
            uses_rules_of(code, "en", GERMAN),
            "{code:?} should use English rules"
        );
        assert_ne!(segment(code, GERMAN), segment("de", GERMAN));
    }
}

#[test]
fn the_fallback_table_still_wins_over_truncation() {
    // "de-at" and "gsw" are in the table and map to German.
    assert!(uses_rules_of("de-at", "de", GERMAN));
    assert!(uses_rules_of("gsw", "de", GERMAN));
}
