use std::fmt;
use std::io;
use std::num::ParseIntError;
use std::ops::Range;

use chumsky::error::{Rich, RichReason};
use chumsky::span::SimpleSpan;

use crate::lexer::Token;

#[derive(Debug)]
pub enum Error {
    Usage(&'static str),
    InvalidSteps(ParseIntError),
    Io(io::Error),
    Lex {
        span: Range<usize>,
        offending: String,
    },
    Parse(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Usage(msg) => write!(f, "{msg}"),
            Error::InvalidSteps(e) => write!(f, "Invalid step count: {e}"),
            Error::Io(e) => write!(f, "I/O error: {e}"),
            Error::Lex { span, offending } => write!(
                f,
                "Lexing error at {}..{}: unexpected input {offending:?}",
                span.start, span.end
            ),
            Error::Parse(msg) => write!(f, "Parse error: {msg}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::InvalidSteps(e) => Some(e),
            Error::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        Error::Io(e)
    }
}

impl From<ParseIntError> for Error {
    fn from(e: ParseIntError) -> Self {
        Error::InvalidSteps(e)
    }
}

impl Error {
    pub fn from_parse_errors(errs: Vec<Rich<'_, Token, SimpleSpan>>) -> Self {
        let formatted = errs
            .into_iter()
            .map(|e| {
                let span = e.span();
                match e.reason() {
                    RichReason::ExpectedFound { expected, found } => {
                        let found_desc = found
                            .as_ref()
                            .map(|t| format!("{t:?}"))
                            .unwrap_or_else(|| "end of input".to_string());
                        let expected_desc: Vec<String> =
                            expected.iter().map(|exp| format!("{exp:?}")).collect();
                        let expected_str = if expected_desc.is_empty() {
                            "valid syntax".to_string()
                        } else {
                            expected_desc.join(", ")
                        };
                        format!(
                            "at {}..{}: found {found_desc}, expected {expected_str}",
                            span.start, span.end
                        )
                    }
                    other => format!("at {}..{}: {other:?}", span.start, span.end),
                }
            })
            .collect::<Vec<_>>()
            .join("; ");
        Error::Parse(formatted)
    }
}
