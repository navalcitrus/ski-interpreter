use std::env;
use std::fmt;
use std::fs;
use std::io;
use std::num::ParseIntError;
use std::process::ExitCode;

use ski_interpreter::machine::MachineState;

#[derive(Debug)]
enum CliError {
    Usage(&'static str),
    InvalidSteps(ParseIntError),
    Io(io::Error),
    Syntax(ski_interpreter::Error),
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CliError::Usage(msg) => write!(f, "{msg}\nusage: ski-interpreter <file> <steps>"),
            CliError::InvalidSteps(e) => write!(f, "Invalid step count: {e}"),
            CliError::Io(e) => write!(f, "I/O error: {e}"),
            CliError::Syntax(e) => write!(f, "{e}"),
        }
    }
}

impl From<io::Error> for CliError {
    fn from(e: io::Error) -> Self {
        CliError::Io(e)
    }
}

impl From<ParseIntError> for CliError {
    fn from(e: ParseIntError) -> Self {
        CliError::InvalidSteps(e)
    }
}

impl From<ski_interpreter::Error> for CliError {
    fn from(e: ski_interpreter::Error) -> Self {
        CliError::Syntax(e)
    }
}

fn run() -> Result<(), CliError> {
    let mut args = env::args().skip(1);
    let file = args
        .next()
        .ok_or(CliError::Usage("Please provide a filename as an argument."))?;
    let steps: usize = args
        .next()
        .ok_or(CliError::Usage(
            "Please provide a reduction step count as an argument.",
        ))?
        .parse()?;

    let contents = fs::read_to_string(file)?;
    let ast = ski_interpreter::parse(&contents)?;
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

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
