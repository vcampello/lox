// Allow unused assignments - required by miette::Diagnostic derive macro
#![allow(unused_assignments)]

use crate::common::Span;
use miette::{Diagnostic, SourceSpan};
use thiserror::Error;

#[derive(Clone, Error, Debug, Diagnostic)]
#[error("{kind}")]
pub struct RuntimeError {
    pub kind: RuntimeErrorKind,

    #[label("{kind}")]
    pub span: SourceSpan,
}

impl RuntimeError {
    pub fn invalid_op(operation: String, span: Span) -> Self {
        Self {
            kind: RuntimeErrorKind::InvalidOperation { operation },
            span: span.into(),
        }
    }

    pub fn undefined_var(name: String, span: Span) -> Self {
        Self {
            kind: RuntimeErrorKind::UndefinedVariable { name },
            span: span.into(),
        }
    }

    pub fn not_callable(span: Span) -> Self {
        Self {
            span: span.into(),
            kind: RuntimeErrorKind::NotCallable,
        }
    }

    pub fn incorrect_arity(expected: usize, received: usize, span: Span) -> Self {
        Self {
            span: span.into(),
            kind: RuntimeErrorKind::IncorrectArity { expected, received },
        }
    }

    pub fn failed_to_write(message: String, span: Span) -> Self {
        Self {
            span: span.into(),
            kind: RuntimeErrorKind::FailedToWrite { message },
        }
    }

    pub fn misplaced_control_flow(signal: String, span: Span) -> Self {
        Self {
            span: span.into(),
            kind: RuntimeErrorKind::MisplacedControlFlow { keyword: signal },
        }
    }

    pub fn native(name: &'static str, message: String, span: Span) -> Self {
        Self {
            span: span.into(),
            kind: RuntimeErrorKind::Native { name, message },
        }
    }
}

#[derive(Clone, Error, Debug, Diagnostic)]
pub enum RuntimeErrorKind {
    #[error("invalid {operation} operation")]
    InvalidOperation { operation: String },

    #[error("undefined variable '{name}'")]
    UndefinedVariable { name: String },

    #[error("not callable")]
    NotCallable,

    #[error("incorrect arity. Expected {expected} arguments but received {received}")]
    IncorrectArity { expected: usize, received: usize },

    #[error("failed to write to output buffer: {message}")]
    FailedToWrite { message: String },

    #[error("misplaced {keyword}")]
    MisplacedControlFlow { keyword: String },

    #[error("native {name}: {message}")]
    Native { name: &'static str, message: String },
}
