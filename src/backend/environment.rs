#![allow(dead_code)] // remove thas one it replaces the other implementation

use thiserror::Error;

use super::Value;
use std::{cell::RefCell, collections::HashMap, rc::Rc};

#[derive(Debug, Default)]
pub struct Scope {
    parent: Option<LinkedScope>,
    vars: HashMap<String, Value>,
}

// REVIEW: is it possible to impl PartialOrd + PartialEq for this? It would solve the ugly impl for
// FunctionValue in ./value.rs
pub type LinkedScope = Rc<RefCell<Scope>>;

impl Scope {
    fn share(self) -> LinkedScope {
        Rc::new(RefCell::new(self))
    }

    fn new(parent: Option<LinkedScope>) -> Self {
        Self {
            parent,
            ..Default::default()
        }
    }
}

pub type EnvResult<T> = Result<T, EnvironmentError>;

// NOTE: this error should be self contained as the called needs to add extra information about the token location.
#[derive(Error, Debug)]
pub enum EnvironmentError {
    #[error("Undefined variable '{name}'")]
    UndefinedVariable { name: String },
}

#[derive(Debug)]
pub struct Env {
    scopes: Vec<LinkedScope>,
}

impl Default for Env {
    fn default() -> Self {
        // env.scopes always has at least 1 item (the global scope)
        Self::new()
    }
}

impl Env {
    pub fn new() -> Self {
        Self {
            scopes: vec![Scope::new(None).share()],
        }
    }
    pub fn begin_scope(&mut self) {
        let parent = self.current_scope();
        let new_scope = Scope::new(Some(parent));
        self.scopes.push(new_scope.share());
    }

    pub fn end_scope(&mut self) {
        // never pop the global scope
        if self.scopes.len() > 1 {
            self.scopes.pop();
        }
    }

    pub fn current_scope(&self) -> LinkedScope {
        self.scopes
            .last()
            .expect("Scope is undefined. This should never happen")
            .clone()
    }

    pub fn define(&mut self, name: &str, value: &Value) {
        let scope = self.current_scope();
        scope
            .borrow_mut()
            .vars
            .insert(name.to_string(), value.clone());
    }

    pub fn assign(&mut self, name: &str, value: &Value) -> EnvResult<()> {
        let mut maybe_scope = Some(self.current_scope());

        while let Some(scope) = maybe_scope {
            if scope.borrow().vars.contains_key(name) {
                scope
                    .borrow_mut()
                    .vars
                    .insert(name.to_string(), value.clone());
                return Ok(());
            } else {
                maybe_scope = scope.borrow().parent.clone();
            }
        }

        Err(EnvironmentError::UndefinedVariable {
            name: name.to_string(),
        })
    }

    pub fn get(&self, name: &str) -> EnvResult<Value> {
        let mut maybe_scope = Some(self.current_scope());
        while let Some(scope) = maybe_scope {
            if let Some(value) = scope.borrow().vars.get(name) {
                return Ok(value.clone());
            } else {
                maybe_scope = scope.borrow().parent.clone();
            }
        }

        Err(EnvironmentError::UndefinedVariable {
            name: name.to_string(),
        })
    }
}
