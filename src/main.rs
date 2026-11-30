mod ast;
mod error;
mod lexer;
mod machine;
mod parser;

use std::env;
use std::fs;

use chumsky::prelude::*;
use logos::Logos;

use ast::*;
use error::*;
use lexer::*;
use machine::*;
use parser::*;

pub fn lex_tokens(contents: &str) -> Result<Vec<(Token, SimpleSpan)>, Error> {
    let mut tokens = Vec::new();
    for (res, span) in Token::lexer(contents).spanned() {
        match res {
            Ok(tok) => tokens.push((tok, span.into())),
            Err(()) => {
                let bad = &contents[span.clone()];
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

fn main() -> Result<(), Error> {
    let mut args = env::args().skip(1);
    let file = args
        .next()
        .ok_or(Error::Usage("Please provide a filename as an argument."))?;
    let steps: usize = args
        .next()
        .ok_or(Error::Usage(
            "Please provide a reduction step count as an argument.",
        ))?
        .parse()?;

    let contents = fs::read_to_string(file)?;
    let tokens = lex_tokens(&contents)?;

    let eoi: SimpleSpan = (contents.len()..contents.len()).into();
    let input = tokens.as_slice().map(eoi, |(tok, span)| (tok, span));

    let ast: AST = parser()
        .parse(input)
        .into_result()
        .map_err(Error::from_parse_errors)?;

    let mut machine = MachineState::from_ast(ast);

    for step in 0..=steps {
        println!("step {}: {}", step, machine);
        if step < steps {
            machine.step();
            if machine.is_halted() {
                break;
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_str(src: &str) -> AST {
        let tokens = lex_tokens(src).expect("lex");
        let eoi: SimpleSpan = (src.len()..src.len()).into();
        parser()
            .parse(tokens.as_slice().map(eoi, |(tok, span)| (tok, span)))
            .into_result()
            .expect("parse")
    }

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
            let ast = parse_str(src);
            let printed = ast.to_string();
            assert_eq!(
                parse_str(&printed),
                ast,
                "round trip failed for {src} -> {printed}"
            );
        }
    }
}
