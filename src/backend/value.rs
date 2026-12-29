use std::{
    fmt,
    io::Write,
    sync::atomic::{AtomicU64, Ordering},
};

use crate::{ast::FunctionStmt, backend::LinkedScope};

#[derive(Clone, Debug)]
pub struct FunctionValue {
    id: u64, // used for comparing function identities
    pub stmt: FunctionStmt,
    pub scope: LinkedScope, // This leaks memory but I'm not sure how to resolve it without an arena
}

impl FunctionValue {
    pub fn new(stmt: FunctionStmt, scope: LinkedScope) -> Self {
        static ID: AtomicU64 = AtomicU64::new(0);
        Self {
            id: ID.fetch_add(1, Ordering::Relaxed),
            stmt,
            scope,
        }
    }
}

impl PartialEq for FunctionValue {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl PartialOrd for FunctionValue {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.id.partial_cmp(&other.id)
    }
}

impl From<FunctionValue> for Value {
    fn from(value: FunctionValue) -> Self {
        Self::Function(Box::new(value))
    }
}

#[derive(Clone, Debug)]
pub struct NativeFunctionValue {
    id: u64, // used for comparing function identities
    pub name: &'static str,
    pub arity: usize,

    pub f: NativeFunctionClosure,
}

// TODO: decide whether to use a ValueError enum
pub type NativeFunctionClosure = fn(ctx: NativeFunctionContext, &[Value]) -> Result<Value, String>;

pub struct NativeFunctionContext<'a> {
    pub stdout: &'a mut dyn Write,
}

impl NativeFunctionValue {
    pub fn new(name: &'static str, arity: usize, f: NativeFunctionClosure) -> Self {
        static ID: AtomicU64 = AtomicU64::new(0);
        Self {
            name,
            id: ID.fetch_add(1, Ordering::Relaxed),
            arity,
            f,
        }
    }
}

impl PartialEq for NativeFunctionValue {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl PartialOrd for NativeFunctionValue {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.id.partial_cmp(&other.id)
    }
}

impl From<NativeFunctionValue> for Value {
    fn from(value: NativeFunctionValue) -> Self {
        Self::NativeFunction(Box::new(value))
    }
}

#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub enum Value {
    Bool(bool),
    Number(f64),
    String(String),
    Function(Box<FunctionValue>),
    NativeFunction(Box<NativeFunctionValue>),
    Nil,
}

impl Value {
    pub fn is_truthy(&self) -> bool {
        match &self {
            Value::Nil => false,
            Value::Bool(v) => *v,

            // lox follows the ruby rules: everything aside from nil is true
            _ => true,
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::String(v) => write!(f, "{v}"),
            Self::Number(v) => write!(f, "{v}"),
            Self::Bool(v) => write!(f, "{v}"),
            Self::Nil => write!(f, "nil"),
            Self::Function(v) => write!(f, "<fun {}>", v.stmt.name),
            Self::NativeFunction(v) => write!(f, "<native fun {}>", v.name),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nil_is_false() {
        assert!(!Value::Nil.is_truthy());
    }

    #[test]
    fn true_is_true() {
        // I know this test seems redundant...
        assert!(Value::Bool(true).is_truthy());
    }

    #[test]
    fn false_is_false() {
        // I know this test seems redundant...
        assert!(!Value::Bool(false).is_truthy());
    }

    #[test]
    fn zero_is_true() {
        assert!(Value::Number(0.0).is_truthy());
    }

    #[test]
    fn one_is_true() {
        assert!(Value::Number(1.0).is_truthy());
    }

    #[test]
    fn empty_string_is_true() {
        assert!(Value::String(String::new()).is_truthy());
    }

    #[test]
    fn string_is_true() {
        assert!(Value::String("abc".to_string()).is_truthy());
    }
}
