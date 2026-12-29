use super::*;

#[test]
fn table_counts_words_and_prefixes() {
    let words = [
        ("go", 100),
        ("google", 300),
        ("good", 50),
        ("park", 10),
        ("go", 5),
    ];
    let table = EnglishTable::from_words(words.map(|(w, n)| (w.to_owned(), n)));
    let one = EnglishTable::from_words([("x".to_owned(), 100), ("y".to_owned(), 350)]);
    assert_eq!(table.cost("go"), one.cost("x"));
    assert_eq!(table.cost_of_prefix("goo"), one.cost("y"));
    assert_eq!(table.cost("goo"), None);
    assert_eq!(table.cost_of_prefix("q"), None);
    assert!(table.cost("google") < table.cost("park"));
}

#[test]
fn table_reads_both_lists() {
    let table = EnglishTable::parse(
        "mitsume-english 1\n#words\npdf\t500\tPDF\npic.twitter.com\t9\n#en grams 1\nzzz\t5\n",
        "# 説明\nクラブ\tClub\nピーディーエフ\tPDF\n",
    );
    assert!(table.cost("pdf") < table.cost("club"));
    assert_eq!(table.cost("zzz"), None);
}

#[test]
fn before_tells_the_language_being_written() {
    for (left, expected) in [
        ("", Before::Nothing),
        ("前の行\n", Before::Nothing),
        ("今日は", Before::Japanese),
        ("今日は ", Before::Japanese),
        ("Google", Before::Japanese),
        ("I ", Before::English(1)),
        ("I want ", Before::English(2)),
        ("I want to go ", Before::English(3)),
        ("明日 Google ", Before::English(1)),
        ("今日はGitHub ", Before::English(1)),
        ("12 ", Before::Nothing),
        ("We meet at 3 ", Before::English(3)),
        ("1. ", Before::Nothing),
    ] {
        assert_eq!(Before::of(left), expected, "{left}");
    }
}

#[test]
fn counts_kana_spelled_with_c() {
    assert_eq!(crate::split::spelled_with_c("canocuco"), 3);
    assert_eq!(crate::split::spelled_with_c("chikaku"), 0);
}

#[test]
fn finds_addresses_and_shortened_words() {
    use crate::split::{is_address, shortened};
    assert!(is_address("https://example.com/a.html"));
    assert!(!is_address("httpwotukau"));
    assert!(shortened("don't", 4, "t"));
    assert!(shortened("we'll", 3, "ll"));
    assert!(!shortened("'t", 1, "t"));
    assert!(!shortened("don't", 0, "don"));
}

#[test]
fn space_after_the_first_word_depends_on_the_word() {
    use crate::{
        english::opens_sentence,
        split::{ends_in_english, is_number},
    };
    for word in ["She", "Fix", "GitHub", "I", "i", "thanks", "let's", "Yes,"] {
        assert!(opens_sentence(word), "{word}");
    }
    for word in ["github", "line", "test"] {
        assert!(!opens_sentence(word), "{word}");
    }
    assert!(ends_in_english("I have a pen.\n"));
    assert!(!ends_in_english("今日は晴れ。\n"));
    assert!(!ends_in_english(""));
    assert!(is_number("3") && is_number("10:30") && is_number("$5"));
    assert!(!is_number("3ji") && !is_number("-"));
}
