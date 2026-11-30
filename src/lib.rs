//! An SKI combinator calculus interpreter.
//!
//! Parse source text with [`parse`], then reduce it step by step with
//! [`Machine`].

pub mod ast;
pub mod error;
pub mod machine;

mod lexer;
mod parser;

use chumsky::prelude::*;
use logos::Logos;

use crate::ast::Ast;
pub use crate::error::{Error, ParseError};
use crate::lexer::Token;
pub use crate::machine::{Machine, Step};

/// Lex and parse SKI source text into an [`Ast`].
pub fn parse(src: &str) -> Result<Ast, Error> {
    let tokens = lex(src)?;
    let eoi: SimpleSpan = (src.len()..src.len()).into();
    let input = tokens.as_slice().map(eoi, |(tok, span)| (tok, span));

    parser::parser()
        .parse(input)
        .into_result()
        .map_err(Error::from_parse_errors)
}

fn lex(src: &str) -> Result<Vec<(Token, SimpleSpan)>, Error> {
    let mut tokens = Vec::new();
    for (res, span) in Token::lexer(src).spanned() {
        match res {
            Ok(tok) => tokens.push((tok, span.into())),
            Err(()) => {
                let bad = &src[span.clone()];
                let offending = bad
                    .chars()
                    .next()
                    .map(|c| c.to_string())
                    .unwrap_or_else(|| bad.to_owned());
                return Err(Error::Lex { span, offending });
            }
        }
    }
    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_round_trips_through_parser() {
        for src in [
            "S",
            "SKI",
            "S(KI)",
            "S(K(SI))",
            "SII(SII)",
            "S(S(KS)K)(K(SKK))",
            "K(S(I(K(S))))I",
        ] {
            let ast = parse(src).expect("parse");
            let printed = ast.to_string();
            assert_eq!(
                parse(&printed).expect("reparse"),
                ast,
                "round trip failed for {src} -> {printed}"
            );
        }
    }

    #[test]
    fn comments_and_whitespace_are_skipped() {
        assert_eq!(parse("-- hello\n S K\tI\n").unwrap(), parse("SKI").unwrap());
    }

    #[test]
    fn lex_error_reports_span_and_char() {
        assert!(matches!(
            parse("SKx"),
            Err(Error::Lex { span, offending }) if span == (2..3) && offending == "x"
        ));
    }

    #[test]
    fn parse_error_reports_span() {
        let Err(Error::Parse(errs)) = parse("S(KI") else {
            panic!("expected parse error");
        };
        assert_eq!(errs.len(), 1);
        assert_eq!(errs[0].span, 4..4);
    }
}
