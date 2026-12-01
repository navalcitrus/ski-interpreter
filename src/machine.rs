use std::fmt;
use std::rc::Rc;

use crate::ast::{Arg, Ast, Combinator};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Machine {
    head: Combinator,
    stack: Vec<Rc<Ast>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Reduced(Combinator),
    Halted,
}

impl Machine {
    pub fn new(ast: Ast) -> Self {
        let mut stack = Vec::new();
        let head = unwind(&mut stack, Rc::new(ast));
        Self { head, stack }
    }

    pub fn step(&mut self) -> Step {
        let fired = self.head;
        let next = match fired {
            Combinator::I => {
                let Some([x]) = self.pop_args() else {
                    return Step::Halted;
                };
                x
            }
            Combinator::K => {
                let Some([x, _y]) = self.pop_args() else {
                    return Step::Halted;
                };
                x
            }
            Combinator::S => {
                let Some([x, y, z]) = self.pop_args() else {
                    return Step::Halted;
                };
                self.stack.push(Rc::new(Ast::App(y, Rc::clone(&z))));
                self.stack.push(z);
                x
            }
        };
        self.head = unwind(&mut self.stack, next);
        Step::Reduced(fired)
    }

    pub fn to_ast(&self) -> Ast {
        self.stack.iter().rev().fold(Ast::Comb(self.head), |g, x| {
            Ast::App(Rc::new(g), Rc::clone(x))
        })
    }

    /// Pops the first `N` arguments, or none if fewer than `N` are present.
    fn pop_args<const N: usize>(&mut self) -> Option<[Rc<Ast>; N]> {
        (self.stack.len() >= N)
            .then(|| std::array::from_fn(|_| self.stack.pop().expect("length checked")))
    }
}

fn unwind(stack: &mut Vec<Rc<Ast>>, mut term: Rc<Ast>) -> Combinator {
    loop {
        match Rc::unwrap_or_clone(term) {
            Ast::App(g, x) => {
                stack.push(x);
                term = g;
            }
            Ast::Comb(c) => break c,
        }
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
        for arg in self.stack.iter().rev() {
            write!(f, "{}", Arg(arg))?;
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

    #[test]
    fn s_shares_its_third_argument() {
        let mut m = machine("SKS(KI)");
        assert_eq!(m.step(), Step::Reduced(Combinator::S));
        let Ast::App(_, z_in_app) = m.stack[0].as_ref() else {
            panic!("expected y z application");
        };
        assert!(Rc::ptr_eq(z_in_app, &m.stack[1]));
    }

    #[test]
    fn long_program_runs_without_deep_recursion() {
        let src = "K".repeat(100000);
        let mut m = machine(&src);
        assert!(m.to_string() == src);
        assert_eq!(m.step(), Step::Reduced(Combinator::K));
        assert!(m.to_string() == "K".repeat(99998));
    }
}
