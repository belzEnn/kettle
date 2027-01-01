use std::fmt;

use logos::Logos;
pub use logos::Span;

pub fn lex(source: &str) -> impl Iterator<Item = (Result<Token<'_>, LexError>, Span)> {
    Token::lexer(source).spanned()
}

#[derive(Logos, Debug, Clone, PartialEq, Eq)]
#[logos(error = LexError)]
#[logos(skip r"[ \t\r\n]+")]
#[logos(skip(r"//[^\r\n]*", allow_greedy = true))]
pub enum Token<'src> {
    #[token("contract")]
    Contract,
    #[token("task")]
    Task,
    #[token("use")]
    Use,
    #[token("enum")]
    Enum,
    #[token("goal")]
    Goal,
    #[token("bool")]
    Bool,
    #[token("int")]
    Int,
    #[token("string")]
    String,
    #[token("true")]
    True,
    #[token("false")]
    False,

    #[token("{")]
    LBrace,
    #[token("}")]
    RBrace,
    #[token(":")]
    Colon,
    #[token(",")]
    Comma,

    #[regex(r"[A-Za-z_][A-Za-z0-9_]*", |lex| lex.slice())]
    Ident(&'src str),

    // Keep a suffix like the "abc" in "123abc" in the same error span.
    #[regex(r"-?[0-9][A-Za-z0-9_]*", |lex| decode_integer(lex.slice()))]
    IntLiteral(i64),

    // Include incomplete strings so a missing quote produces a single error.
    #[regex(r#""([^"\\\r\n]|\\[^\r\n])*("|\\)?"#, |lex| decode_string(lex.slice()))]
    StringLiteral(String),
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub enum LexError {
    #[default]
    UnexpectedCharacter,
    NegativeInteger,
    LeadingZero,
    InvalidIntegerSuffix,
    IntegerOverflow,
    InvalidEscape(char),
    UnterminatedString,
}

impl LexError {
    pub const CODE: &'static str = "E001";
}

impl fmt::Display for LexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedCharacter => f.write_str("unexpected character"),
            Self::NegativeInteger => f.write_str("integer literals must be non-negative"),
            Self::LeadingZero => f.write_str("integer literals cannot have leading zeros"),
            Self::InvalidIntegerSuffix => {
                f.write_str("an integer cannot be immediately followed by a letter or underscore")
            }
            Self::IntegerOverflow => write!(f, "integer literal exceeds {}", i64::MAX),
            Self::InvalidEscape(c) => write!(f, "invalid escape sequence '\\{}'", c.escape_debug()),
            Self::UnterminatedString => f.write_str("unterminated string literal"),
        }
    }
}

fn decode_integer(literal: &str) -> Result<i64, LexError> {
    if literal.starts_with('-') {
        return Err(LexError::NegativeInteger);
    }
    if !literal.bytes().all(|b| b.is_ascii_digit()) {
        return Err(LexError::InvalidIntegerSuffix);
    }
    if literal.len() > 1 && literal.starts_with('0') {
        return Err(LexError::LeadingZero);
    }
    literal.parse().map_err(|_| LexError::IntegerOverflow)
}

fn decode_string(literal: &str) -> Result<String, LexError> {
    let mut chars = literal.chars().skip(1);
    let mut value = String::new();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Ok(value),
            '\\' => value.push(match chars.next() {
                Some('"') => '"',
                Some('\\') => '\\',
                Some('n') => '\n',
                Some('t') => '\t',
                Some(other) => return Err(LexError::InvalidEscape(other)),
                None => return Err(LexError::UnterminatedString),
            }),
            _ => value.push(c),
        }
    }
    Err(LexError::UnterminatedString)
}
