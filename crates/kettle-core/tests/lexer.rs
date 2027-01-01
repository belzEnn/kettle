use kettle_core::lexer::{LexError, Token, Token::*, lex};

fn tokens(source: &str) -> Vec<Token<'_>> {
    lex(source).map(|(token, _)| token.unwrap()).collect()
}

#[test]
fn recognizes_all_reserved_words() {
    assert_eq!(
        tokens("contract task use enum goal bool int string true false"),
        [
            Contract, Task, Use, Enum, Goal, Bool, Int, String, True, False
        ]
    );
}

#[test]
fn identifiers_are_case_sensitive_and_can_contain_keywords() {
    assert_eq!(
        tokens("_ _2 Task task2 contract_name trueValue aZ09"),
        [
            Ident("_"),
            Ident("_2"),
            Ident("Task"),
            Ident("task2"),
            Ident("contract_name"),
            Ident("trueValue"),
            Ident("aZ09"),
        ]
    );
}

#[test]
fn adjacent_punctuation_needs_no_whitespace() {
    assert_eq!(
        tokens("provider:enum{Local,Google,}"),
        [
            Ident("provider"),
            Colon,
            Enum,
            LBrace,
            Ident("Local"),
            Comma,
            Ident("Google"),
            Comma,
            RBrace,
        ]
    );
}

#[test]
fn skips_whitespace_and_comments_through_line_end_or_eof() {
    assert!(tokens("").is_empty());
    assert!(tokens(" \t\r\n//").is_empty());
    assert_eq!(
        tokens("\ttask// ignored \" } \r\nA //\n{\r}// no final newline"),
        [Task, Ident("A"), LBrace, RBrace]
    );
}

#[test]
fn only_spaces_tabs_and_line_breaks_are_whitespace() {
    for separator in [" ", "\t", "\n", "\r\n", "\r"] {
        assert_eq!(
            tokens(&format!("1{separator}a")),
            [IntLiteral(1), Ident("a")]
        );
    }
    for other in [
        "\u{0b}", "\u{0c}", "\u{85}", "\u{a0}", "\u{2028}", "\u{2029}",
    ] {
        assert_eq!(
            lex(other).collect::<Vec<_>>(),
            [(Err(LexError::UnexpectedCharacter), 0..other.len())]
        );
    }
}

#[test]
fn integers_include_zero_and_the_i64_maximum() {
    assert_eq!(
        tokens("0 5 9223372036854775807"),
        [IntLiteral(0), IntLiteral(5), IntLiteral(i64::MAX)]
    );
}

#[test]
fn only_zero_itself_can_start_with_zero() {
    assert_eq!(
        lex("0 00 007 10").collect::<Vec<_>>(),
        [
            (Ok(IntLiteral(0)), 0..1),
            (Err(LexError::LeadingZero), 2..4),
            (Err(LexError::LeadingZero), 5..8),
            (Ok(IntLiteral(10)), 9..11),
        ]
    );
}

#[test]
fn digits_followed_by_an_identifier_produce_one_lexical_error() {
    assert_eq!(LexError::CODE, "E001");
    for source in ["123abc", "0_", "1Foo_2", "42true"] {
        assert_eq!(
            lex(source).collect::<Vec<_>>(),
            [(Err(LexError::InvalidIntegerSuffix), 0..source.len())]
        );
    }
}

#[test]
fn invalid_integer_suffix_stops_before_the_next_punctuation() {
    assert_eq!(
        lex("a:1b:2").collect::<Vec<_>>(),
        [
            (Ok(Ident("a")), 0..1),
            (Ok(Colon), 1..2),
            (Err(LexError::InvalidIntegerSuffix), 2..4),
            (Ok(Colon), 4..5),
            (Ok(IntLiteral(2)), 5..6),
        ]
    );
}

#[test]
fn each_out_of_range_integer_is_one_error_with_its_full_span() {
    assert_eq!(
        lex("-42 9223372036854775808 1").collect::<Vec<_>>(),
        [
            (Err(LexError::NegativeInteger), 0..3),
            (Err(LexError::IntegerOverflow), 4..23),
            (Ok(IntLiteral(1)), 24..25),
        ]
    );
    let long = "9".repeat(100_000);
    assert_eq!(
        lex(&long).collect::<Vec<_>>(),
        [(Err(LexError::IntegerOverflow), 0..long.len())]
    );
}

#[test]
fn strings_can_be_empty_or_contain_unicode_and_comment_markers() {
    assert_eq!(
        tokens(r#""" "Привет // 🌍""#),
        [
            StringLiteral("".into()),
            StringLiteral("Привет // 🌍".into())
        ]
    );
}

#[test]
fn decodes_only_the_four_supported_escapes() {
    assert_eq!(
        tokens(r#""a\"b\\c\nd\te" "\\n""#),
        [
            StringLiteral("a\"b\\c\nd\te".into()),
            StringLiteral("\\n".into())
        ]
    );
    for c in ['r', '0', 'x', 'u', 'é'] {
        let source = format!("\"\\{c}\"");
        assert_eq!(
            lex(&source).collect::<Vec<_>>(),
            [(Err(LexError::InvalidEscape(c)), 0..source.len())]
        );
    }
}

#[test]
fn string_span_includes_the_quotes_and_original_escape_bytes() {
    assert_eq!(
        lex(r#"goal: "Я\n""#).collect::<Vec<_>>(),
        [
            (Ok(Goal), 0..4),
            (Ok(Colon), 4..5),
            (Ok(StringLiteral("Я\n".into())), 6..12),
        ]
    );
}

#[test]
fn bad_escape_does_not_turn_string_contents_into_more_tokens() {
    assert_eq!(
        lex(r#""\q task" true"#).collect::<Vec<_>>(),
        [
            (Err(LexError::InvalidEscape('q')), 0..9),
            (Ok(True), 10..14)
        ]
    );
}

#[test]
fn reports_unclosed_strings_at_eof_including_incomplete_escapes() {
    for source in ["\"", "\"text", "\"text\\", "\"text\\\""] {
        assert_eq!(
            lex(source).collect::<Vec<_>>(),
            [(Err(LexError::UnterminatedString), 0..source.len())]
        );
    }
}

#[test]
fn a_string_cannot_cross_a_line_even_after_a_backslash() {
    for ending in ["\n", "\r", "\r\n"] {
        for start in ["\"text", "\"text\\"] {
            let source = format!("{start}{ending}goal");
            assert_eq!(
                lex(&source).collect::<Vec<_>>(),
                [
                    (Err(LexError::UnterminatedString), 0..start.len()),
                    (Ok(Goal), start.len() + ending.len()..source.len()),
                ]
            );
        }
    }
}

#[test]
fn spans_count_utf8_bytes_and_unknown_characters_do_not_stop_lexing() {
    assert_eq!(
        lex("//Я\r\n\"🚀\" λ@a/").collect::<Vec<_>>(),
        [
            (Ok(StringLiteral("🚀".into())), 6..12),
            (Err(LexError::UnexpectedCharacter), 13..15),
            (Err(LexError::UnexpectedCharacter), 15..16),
            (Ok(Ident("a")), 16..17),
            (Err(LexError::UnexpectedCharacter), 17..18),
        ]
    );
}
