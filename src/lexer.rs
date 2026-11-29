use logos::Logos;

#[derive(Logos, Debug, PartialEq, Copy, Clone)]
#[logos(skip r"[ \t\n\f]+")] // Whitespace
#[logos(skip(r"--[^\n]*?"))] // Comments
pub enum Token {
    #[token("S")]
    S,

    #[token("K")]
    K,

    #[token("I")]
    I,

    #[token("(")]
    LParen,

    #[token(")")]
    RParen,
}
