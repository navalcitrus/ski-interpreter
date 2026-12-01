use std::fmt;
use std::rc::Rc;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ast {
    App(Rc<Ast>, Rc<Ast>),
    Comb(Combinator),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Combinator {
    S,
    K,
    I,
}

impl fmt::Display for Combinator {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let string: &str = match self {
            Combinator::S => "S",
            Combinator::K => "K",
            Combinator::I => "I",
        };
        write!(f, "{}", string)
    }
}

impl fmt::Display for Ast {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Ast::App(g, x) => write!(f, "{g}{}", Arg(x)),
            Ast::Comb(c) => write!(f, "{c}"),
        }
    }
}

pub(crate) struct Arg<'a>(pub(crate) &'a Ast);

impl fmt::Display for Arg<'_> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.0 {
            Ast::App(_, _) => write!(f, "({})", self.0),
            Ast::Comb(c) => write!(f, "{c}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(l: Ast, r: Ast) -> Ast {
        Ast::App(Rc::new(l), Rc::new(r))
    }
    const S: Ast = Ast::Comb(Combinator::S);
    const K: Ast = Ast::Comb(Combinator::K);
    const I: Ast = Ast::Comb(Combinator::I);

    #[test]
    fn display_left_spine_has_no_parens() {
        assert_eq!(app(app(S, K), I).to_string(), "SKI");
    }

    #[test]
    fn display_right_app_is_parenthesised() {
        assert_eq!(app(S, app(K, I)).to_string(), "S(KI)");
    }

    #[test]
    fn display_nested_right_apps() {
        // Regression: used to print "S(KSI)".
        assert_eq!(app(S, app(K, app(S, I))).to_string(), "S(K(SI))");
    }

    #[test]
    fn display_right_app_with_left_spine() {
        assert_eq!(app(S, app(app(K, I), S)).to_string(), "S(KIS)");
    }
}
