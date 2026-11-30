use std::fmt;
use std::ops::Range;

use chumsky::error::{Rich, RichReason};
use chumsky::span::SimpleSpan;

use crate::lexer::Token;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    Lex {
        span: Range<usize>,
        offending: String,
    },
    Parse(Vec<ParseError>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub span: Range<usize>,
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "at {}..{}: {}",
            self.span.start, self.span.end, self.message
        )
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Lex { span, offending } => write!(
                f,
                "Lexing error at {}..{}: unexpected input {offending:?}",
                span.start, span.end
            ),
            Error::Parse(errs) => {
                write!(f, "Parse error: ")?;
                for (i, e) in errs.iter().enumerate() {
                    if i > 0 {
                        write!(f, "; ")?;
                    }
                    write!(f, "{e}")?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for Error {}

impl Error {
    pub(crate) fn from_parse_errors(errs: Vec<Rich<'_, Token, SimpleSpan>>) -> Self {
        Error::Parse(errs.into_iter().map(ParseError::from_rich).collect())
    }
}

impl ParseError {
    fn from_rich(e: Rich<'_, Token, SimpleSpan>) -> Self {
        let span = e.span().into_range();
        let message = match e.reason() {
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
                format!("found {found_desc}, expected {expected_str}")
            }
            other => format!("{other:?}"),
        };
        ParseError { span, message }
    }
}
