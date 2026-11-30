use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ast {
    App(Box<Ast>, Box<Ast>),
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
            Ast::App(l, r) => match r.as_ref() {
                Ast::App(_, _) => write!(f, "{}({})", l, r),
                Ast::Comb(_) => write!(f, "{}{}", l, r),
            },
            Ast::Comb(comb) => write!(f, "{}", comb),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(l: Ast, r: Ast) -> Ast {
        Ast::App(Box::new(l), Box::new(r))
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
