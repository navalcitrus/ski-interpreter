use std::fmt;

use crate::ast::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HaltState {
    NotHalted,
    Halted,
}

/// Invariant: Top of a (non-empty) stack must always be a bare Combinator
type Stack = Vec<AST>;

#[derive(Clone)]
pub struct MachineState {
    stack: Stack,
    halted: HaltState,
}

impl MachineState {
    pub fn from_ast(ast: AST) -> Self {
        Self {
            stack: ast_to_stack(ast),
            halted: HaltState::NotHalted,
        }
    }

    /// Panics if a non-empty Stack does not have a bare combinator as the top.
    pub fn step(&mut self) {
        match self.stack.pop() {
            Some(AST::Comb(Combinator::S)) => self.halted = reduce_s(&mut self.stack),
            Some(AST::Comb(Combinator::K)) => self.halted = reduce_k(&mut self.stack),
            Some(AST::Comb(Combinator::I)) => self.halted = reduce_i(&mut self.stack),
            Some(AST::App(_, _)) => panic!("Head of stack was not a bare Combinator"),
            None => self.halted = HaltState::Halted,
        }
    }

    pub fn is_halted(&self) -> bool {
        match self.halted {
            HaltState::Halted => true,
            HaltState::NotHalted => false,
        }
    }
}

impl fmt::Display for MachineState {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", stack_to_ast(self.stack.clone()).unwrap())
    }
}

fn ast_to_stack(mut ast: AST) -> Stack {
    let mut stack: Vec<AST> = Vec::new();

    while let AST::App(left, right) = ast {
        stack.push(*right);
        ast = *left;
    }
    stack.push(ast); // Ensures the top of the stack is a bare Combinator

    return stack;
}

fn stack_to_ast(mut stack: Stack) -> Option<AST> {
    if stack.is_empty() {
        return None;
    }
    let mut ast: AST = stack.pop().unwrap();
    for node in stack.iter().rev() {
        ast = AST::App(Box::new(ast), Box::new(node.clone()))
    }

    return Some(ast);
}

fn reduce_s(stack: &mut Stack) -> HaltState {
    if stack.len() >= 3 {
        let x: AST = stack.pop().unwrap();
        let y: AST = stack.pop().unwrap();
        let z: AST = stack.pop().unwrap();
        stack.push(AST::App(Box::new(y), Box::new(z.clone())));
        stack.push(z);
        stack.extend(ast_to_stack(x)); // Ensures the top of the stack is a bare combinator
        return HaltState::NotHalted;
    } else {
        stack.push(AST::Comb(Combinator::S));
        return HaltState::Halted;
    }
}

fn reduce_k(stack: &mut Stack) -> HaltState {
    if stack.len() >= 2 {
        let x: AST = stack.pop().unwrap();
        let _y: AST = stack.pop().unwrap();
        stack.extend(ast_to_stack(x)); // Ensures the top of the stack is a bare Combinator
        return HaltState::NotHalted;
    } else {
        stack.push(AST::Comb(Combinator::K));
        return HaltState::Halted;
    }
}

fn reduce_i(stack: &mut Stack) -> HaltState {
    if stack.len() >= 1 {
        let top = stack.pop().unwrap();
        stack.extend(ast_to_stack(top)); // Ensures the top of the stack is a bare Combinator
        return HaltState::NotHalted;
    } else {
        stack.push(AST::Comb(Combinator::I));
        return HaltState::Halted;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_s() {
        let mut stack: Vec<AST> = vec![
            AST::Comb(Combinator::I),
            AST::Comb(Combinator::S),
            AST::Comb(Combinator::K),
        ];
        reduce_s(&mut stack);

        assert_eq!(stack.pop(), Some(AST::Comb(Combinator::K)));

        assert_eq!(stack.pop(), Some(AST::Comb(Combinator::I)));

        let app: AST = stack.pop().expect("Expected app");
        match app {
            AST::App(left, right) => {
                assert_eq!(*left, AST::Comb(Combinator::S));
                assert_eq!(*right, AST::Comb(Combinator::I));
            }
            _ => panic!("Expected app"),
        }
        assert_eq!(stack.pop(), None);
    }

    #[test]
    fn test_k() {
        let mut stack: Vec<AST> = vec![AST::Comb(Combinator::K), AST::Comb(Combinator::I)];
        reduce_k(&mut stack);

        assert_eq!(stack.pop(), Some(AST::Comb(Combinator::I)));

        assert_eq!(stack.pop(), None);
    }

    #[test]
    fn test_i() {
        let mut stack: Vec<AST> = vec![AST::Comb(Combinator::K)];
        reduce_i(&mut stack);

        assert_eq!(stack.pop(), Some(AST::Comb(Combinator::K)));

        assert_eq!(stack.pop(), None);
    }
}
