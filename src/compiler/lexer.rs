// Lexer implementation of the DSL
// Scans a  strings and turns them into streams of tokens
use std::cmp::PartialEq;
use std::fmt::{Display, Formatter};
use scanner_rust::Scanner;
use crate::compiler::constants::*;

#[derive(Debug, Clone)]
pub struct Token {
    pub kind: TokenKind,
    pub len: usize,
}
impl Token {
    pub fn keyword(keyword: &str) -> Token {
        Token { kind: TokenKind::Keyword(keyword.parse().unwrap()), len: keyword.len() }
    }
    pub fn identifier(identifier: &str) -> Token {
        Token { kind: TokenKind::Identifier(identifier.parse().unwrap()), len: identifier.len() }
    }
    pub fn literal(literal: &str) -> Token {
        Token { kind: TokenKind::Literal(literal.parse().unwrap()), len: literal.len() }
    }
    pub fn punctuation(punctuation: &str) -> Token {
        Token { kind: TokenKind::Punctuation(punctuation.parse().unwrap()), len: punctuation.len() }
    }
    pub fn operator(operator: &str) -> Token {
        Token { kind: TokenKind::Operator(operator.parse().unwrap()), len: operator.len() }
    }
    pub fn types(types: String, len: usize) -> Token {
        Token { kind: TokenKind::Type(types), len }
    }
    pub fn empty() -> Token {
        Token { kind: TokenKind::Empty, len: 0 }
    }
    pub fn new(kind: TokenKind, len: usize) -> Self {
        Token { kind, len }
    }
}
impl PartialEq for Token {
    fn eq(&self, other: &Self) -> bool {
        self.kind == other.kind
    }
}

impl Display for Token {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.kind)
    }
}
#[derive(Debug, Clone)]
pub enum TokenKind {
    Keyword(String),
    Identifier(String),
    Literal(String),
    Punctuation(String),
    Operator(String),
    Type(String),
    Empty,
    Comment,
    Error,
}

#[derive(Clone, Debug)]
pub enum Type {
    ARRAY,
    FLOAT,
    INT,
    LONG,
}
impl Display for Type {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "")
    }
}

impl PartialEq for TokenKind {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (TokenKind::Keyword(keyword), TokenKind::Keyword(other_keyword)) => {
                keyword == other_keyword
            }
            (TokenKind::Identifier(ident), TokenKind::Identifier(other_ident)) => {
                true
            }
            (TokenKind::Literal(literal), TokenKind::Literal(other_literal)) => {
                true
            }
            (TokenKind::Punctuation(punct), TokenKind::Punctuation(other_punct)) => {
                punct == other_punct
            }
            (TokenKind::Operator(operator), TokenKind::Operator(other_operator)) => {
                operator == other_operator
            }
            (TokenKind::Type(types), TokenKind::Type(other_types)) => {
                types == other_types
            }
            (TokenKind::Empty, _) => {
                true
            }
            (_, _) => {
                false
            }
        }
    }
}

impl Display for TokenKind {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            TokenKind::Keyword(s) => write!(f, "Keyword({})", s),
            TokenKind::Identifier(s) => write!(f, "Identifier({})", s),
            TokenKind::Literal(s) => write!(f, "Literal({})", s),
            TokenKind::Punctuation(s) => write!(f, "Punctuation({})", s),
            TokenKind::Operator(s) => write!(f, "Operator({})", s),
            TokenKind::Type(s) => write!(f, "Type({})", s),
            TokenKind::Empty => write!(f, "Empty"),
            TokenKind::Comment => write!(f, "Comment"),
            TokenKind::Error => write!(f, "Error"),
        }
    }
}
/// Scans for reserved keywords
fn keyword(word: &str) -> Option<Token> {
    if KEYWORDS.contains(&word) {
        Some(Token { kind: TokenKind::Keyword(word.to_string()), len: word.len() })
    } else {
        None
    }
}

/// Scans for identifiers
fn identifier(word: &str) -> Option<Token> {
    let mut chars = word.chars();
    let first = chars.next()?;
    if !first.is_alphabetic() && first != '_' {
        return None;
    }

    if chars.any(|c| !c.is_alphanumeric() && c != '_') {
        None
    } else {
        Some(Token {
            kind: TokenKind::Identifier(word.to_string()),
            len: word.len(),
        })
    }
}

/// Scans for literals/primitives, i.e. booleans, numbers and strings
fn literal(word: &str) -> Option<Token> {
    if word == "true" || word == "false" {
        Some(Token {
            kind: TokenKind::Literal(word.to_string()),
            len: word.len(),
        })
    } else if word.parse::<f64>().is_ok() {
        Some(Token {
            kind: TokenKind::Literal(word.to_string()),
            len: word.len(),
        })
    } else if word.len() >= 2
        && word.chars().nth(word.len() - 1).unwrap() == '"'
        && word.chars().nth(0).unwrap() == '"' {
        Some(Token {
            kind: TokenKind::Literal(word[1..word.len() - 1].to_string()),
            len: word.len() - 2,
        })
    } else {
        None
    }
}

/// Scans for punctuations
fn punctuation(word: &str) -> Option<Token> {
    if PUNCTUATIONS.contains(&word) {
        Some(Token { kind: TokenKind::Punctuation(word.to_string()), len: word.len() })
    } else {
        None
    }
}
/// Scans for operators
fn operator(word: &str) -> Option<Token> {
    if OPERATORS.contains(&word) {
        Some(Token { kind: TokenKind::Operator(word.to_string()), len: word.len() })
    } else {
        None
    }
}
/// Scans for types
fn types(word: &str) -> Option<Token> {
    if TYPES.contains(&word) {
        Some(Token { kind: TokenKind::Type(word.to_string()), len: word.len() })
    } else { None }
}

/// Scans for comments
fn comment(word: &str) -> Option<Token> {
    if word == "//" {
        Some(Token { kind: TokenKind::Comment, len: word.len() })
    } else {
        None
    }
}

fn is_valid_token(word: &str) -> bool {
    if let Some(_) = keyword(&word) {
        true
    } else if let Some(_) = types(&word) {
        true
    } else if let Some(_) = identifier(&word) {
        true
    } else if let Some(_) = literal(&word) {
        true
    } else if let Some(_) = punctuation(&word) {
        true
    } else if let Some(_) = operator(&word) {
        true
    } else if let Some(_) = comment(&word) {
        true
    } else {
        false
    }
}


/// Attempts to tokenize a word.
fn tokenize_word(word: &String) -> Token {
    if let Some(token) = keyword(&word) {
        token
    } else if let Some(token) = types(&word) {
        token
    } else if let Some(token) = literal(&word) {
        token
    } else if let Some(token) = punctuation(&word) {
        token
    } else if let Some(token) = operator(&word) {
        token
    } else if let Some(token) = identifier(&word) {
        token
    } else if let Some(token) = comment(&word) {
        token
    } else {
        Token { kind: TokenKind::Error, len: 0 }
    }
}
/// Preprocesses the file by removing comments
/// Somewhat inefficient, but makes lexing easier
pub fn preprocess(file: &str) -> String {
    let file = file.replace("\r\n", "\n");
    let mut result = String::new();
    let mut scanner = Scanner::new(file.as_bytes());
    'outer: while let Some(char) = scanner.next_char().unwrap() {
        if char == '/' {
            if let Some(char) = scanner.next_char().unwrap() {
                // here it is a comment
                if char == '/' {
                    while let Some(char) = scanner.next_char().unwrap() {
                        if char == '\n' || char == '\r' {
                            continue 'outer;
                        }
                    }
                } else {
                    result.push(char);
                }
            }
        } else {
            result.push(char);
        }
    }

    result
}

/// Character based scanner. Takes a file and turns it into a list of tokens.
pub fn lex(file: &str) -> Vec<Token> {
    let mut tokens: Vec<Token> = Vec::new();
    let processed_file: String = preprocess(file);
    let mut scanner = Scanner::new(processed_file.as_bytes());
    let mut lexeme = String::new();

    while let Some(char) = scanner.next_char().unwrap() {
        if char.is_whitespace() || char == ';' {
            if (!lexeme.is_empty()) {
                tokens.push(tokenize_word(&lexeme));
                lexeme = String::new();
                if (char == ';') {
                    let x = String::from(";");
                    tokens.push(tokenize_word(&x));
                }
            }

            continue;
        }
        let mut peeked: String = lexeme.clone();
        peeked.push(char);
        if (is_valid_token(&lexeme) && !is_valid_token(&peeked)) {
            tokens.push(tokenize_word(&lexeme));
            lexeme = String::new();
        }
        lexeme.push(char);
    }
    if !lexeme.is_empty() {
        tokens.push(tokenize_word(&lexeme));
    }

    tokens
}