//! Every `@tr` text in `ui/` has a Portuguese translation, and none is left over.

use std::collections::BTreeSet;
use std::fs;

/// The string literal that starts at the beginning of `text`.
fn literal(text: &str) -> &str {
    let text = text.strip_prefix('"').expect("a string literal");
    &text[..text.find('"').expect("the closing quote")]
}

#[test]
fn portuguese_covers_the_interface() {
    let mut used = BTreeSet::new();
    for file in fs::read_dir("ui").unwrap() {
        let source = fs::read_to_string(file.unwrap().path()).unwrap();
        used.extend(source.split("@tr(").skip(1).map(|t| literal(t).to_owned()));
    }
    assert!(used.contains("Pill mode"));

    let catalog = fs::read_to_string("lang/pt/LC_MESSAGES/romodoro.po").unwrap();
    let mut translated = BTreeSet::new();
    // The header is the only entry without a blank line before it.
    for entry in catalog.split("\n\nmsgid ").skip(1) {
        let (id, rest) = entry.split_once("\nmsgstr ").expect("msgstr after msgid");
        let (id, text) = (literal(id), literal(rest));
        assert!(!text.is_empty(), "no translation for {id:?}");
        assert_eq!(
            id.matches("{}").count(),
            text.matches("{}").count(),
            "placeholders of {id:?}"
        );
        assert!(translated.insert(id.to_owned()), "repeated: {id:?}");
    }
    assert_eq!(translated, used);
}
