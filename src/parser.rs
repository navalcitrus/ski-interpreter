use std::rc::Rc;

use chumsky::input::ValueInput;
use chumsky::prelude::*;

use crate::ast::*;
use crate::lexer::Token;

fn combinator<'tokens, I>()
-> impl Parser<'tokens, I, Ast, extra::Err<Rich<'tokens, Token, SimpleSpan>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    choice((
        just(Token::S).to(Ast::Comb(Combinator::S)),
        just(Token::K).to(Ast::Comb(Combinator::K)),
        just(Token::I).to(Ast::Comb(Combinator::I)),
    ))
}

pub fn parser<'tokens, I>()
-> impl Parser<'tokens, I, Ast, extra::Err<Rich<'tokens, Token, SimpleSpan>>> + Clone
where
    I: ValueInput<'tokens, Token = Token, Span = SimpleSpan>,
{
    recursive(|expr| {
        let atom = combinator().or(expr.delimited_by(just(Token::LParen), just(Token::RParen)));

        atom.clone().foldl(atom.repeated(), |lhs, rhs| {
            Ast::App(Rc::new(lhs), Rc::new(rhs))
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_base_combinators() {
        assert_eq!(
            parser().parse(&[Token::S]).into_result(),
            Ok(Ast::Comb(Combinator::S))
        );
        assert_eq!(
            parser().parse(&[Token::K]).into_result(),
            Ok(Ast::Comb(Combinator::K))
        );
        assert_eq!(
            parser().parse(&[Token::I]).into_result(),
            Ok(Ast::Comb(Combinator::I))
        );
    }

    #[test]
    fn test_parenthised_combinator() {
        assert_eq!(
            parser()
                .parse(&[Token::LParen, Token::S, Token::RParen])
                .into_result(),
            Ok(Ast::Comb(Combinator::S))
        );
    }

    #[test]
    fn test_left_associative() {
        let parsed = parser()
            .parse(&[Token::S, Token::K, Token::I])
            .into_result()
            .expect("expected OK");
        let Ast::App(left, right) = &parsed else {
            panic!("expected outer App");
        };

        let Ast::App(left2, right2) = left.as_ref() else {
            panic!("expected inner App");
        };

        assert_eq!(**left2, Ast::Comb(Combinator::S));
        assert_eq!(**right2, Ast::Comb(Combinator::K));
        assert_eq!(**right, Ast::Comb(Combinator::I));
    }
}
