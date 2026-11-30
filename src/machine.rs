use std::fmt;

use crate::ast::{Ast, Combinator};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Machine {
    head: Combinator,
    args: Vec<Ast>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Reduced(Combinator),
    Halted,
}

impl Machine {
    pub fn new(ast: Ast) -> Self {
        let mut machine = Self {
            head: Combinator::I,
            args: Vec::new(),
        };
        machine.unwind(ast);
        machine
    }

    fn args(&self) -> impl ExactSizeIterator<Item = &Ast> + DoubleEndedIterator {
        self.args.iter().rev()
    }

    pub fn step(&mut self) -> Step {
        let head = self.head;
        match head {
            Combinator::I => {
                let Some([x]) = self.pop_args() else {
                    return Step::Halted;
                };
                self.unwind(x);
            }
            Combinator::K => {
                let Some([x, _y]) = self.pop_args() else {
                    return Step::Halted;
                };
                self.unwind(x);
            }
            Combinator::S => {
                let Some([x, y, z]) = self.pop_args() else {
                    return Step::Halted;
                };
                self.args.push(Ast::App(Box::new(y), Box::new(z.clone())));
                self.args.push(z);
                self.unwind(x);
            }
        }
        Step::Reduced(head)
    }

    pub fn to_ast(&self) -> Ast {
        self.args().fold(Ast::Comb(self.head), |f, x| {
            Ast::App(Box::new(f), Box::new(x.clone()))
        })
    }

    fn pop_args<const N: usize>(&mut self) -> Option<[Ast; N]> {
        (self.args.len() >= N)
            .then(|| std::array::from_fn(|_| self.args.pop().expect("length checked")))
    }

    fn unwind(&mut self, mut ast: Ast) {
        self.head = loop {
            match ast {
                Ast::App(f, x) => {
                    self.args.push(*x);
                    ast = *f;
                }
                Ast::Comb(c) => break c,
            }
        };
    }
}

impl From<Ast> for Machine {
    fn from(ast: Ast) -> Self {
        Self::new(ast)
    }
}

impl fmt::Display for Machine {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.head)?;
        for arg in self.args() {
            match arg {
                Ast::App(_, _) => write!(f, "({arg})")?,
                Ast::Comb(_) => write!(f, "{arg}")?,
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn machine(src: &str) -> Machine {
        Machine::new(crate::parse(src).expect("parse"))
    }

    fn step_once(src: &str) -> (Step, String) {
        let mut m = machine(src);
        let step = m.step();
        (step, m.to_string())
    }

    #[test]
    fn reduces_i() {
        assert_eq!(
            step_once("I(KS)S"),
            (Step::Reduced(Combinator::I), "KSS".into())
        );
    }

    #[test]
    fn reduces_k() {
        assert_eq!(
            step_once("K(SI)SK"),
            (Step::Reduced(Combinator::K), "SIK".into())
        );
    }

    #[test]
    fn reduces_s() {
        assert_eq!(
            step_once("SKSI"),
            (Step::Reduced(Combinator::S), "KI(SI)".into())
        );
    }

    #[test]
    fn halts_on_partial_application() {
        for src in ["I", "K", "KS", "S", "SK", "SKI"] {
            let mut m = machine(src);
            assert_eq!(m.step(), Step::Halted, "{src} should be halted");
            assert_eq!(m.to_string(), src, "halted step must not change {src}");
        }
    }

    #[test]
    fn halts_in_weak_head_normal_form() {
        let mut m = machine("K(II)");
        assert_eq!(m.step(), Step::Halted);
        assert_eq!(m.to_string(), "K(II)");
    }

    #[test]
    fn display_and_to_ast_agree_with_source() {
        for src in ["S", "SKI", "S(KI)(SI)K", "S(K(SI))", "SII(SII)"] {
            let m = machine(src);
            assert_eq!(m.to_string(), src);
            assert_eq!(m.to_ast(), crate::parse(src).unwrap());
        }
    }

    #[test]
    fn skk_behaves_as_identity() {
        let mut m = machine("SKKS");
        let mut fired = Vec::new();
        while let Step::Reduced(c) = m.step() {
            fired.push(c);
        }
        assert_eq!(fired, [Combinator::S, Combinator::K]);
        assert_eq!(m.to_string(), "S");
    }
}
