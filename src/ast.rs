use std::fmt;

#[derive(Debug, PartialEq, Clone)]
pub enum AST {
    App(Box<AST>, Box<AST>),
    Comb(Combinator),
}

#[derive(Debug, PartialEq, Clone)]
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

impl fmt::Display for AST {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AST::App(l1, r1) => match r1.as_ref() {
                AST::App(l2, r2) => write!(f, "{}({}{})", l1, l2, r2),
                comb @ AST::Comb(_) => write!(f, "{}{}", l1, comb),
            },
            AST::Comb(comb) => write!(f, "{}", comb),
        }
    }
}
