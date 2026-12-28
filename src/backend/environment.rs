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

    // TODO: this should consume the value instead of cloning it silently
    pub fn define(&mut self, name: &str, value: &Value) {
        self.vars.insert(name.to_string(), value.clone());
    }

    pub fn assign(&mut self, name: &str, value: &Value) -> EnvResult<()> {
        if self.vars.contains_key(name) {
            self.vars.insert(name.into(), value.clone());
            return Ok(());
        }

        if let Some(parent) = &self.parent {
            return parent.borrow_mut().assign(name, value);
        }

        Err(EnvironmentError::UndefinedVariable {
            name: name.to_string(),
        })
    }

    pub fn get(&self, name: &str) -> EnvResult<Value> {
        // Search the current scope
        if let Some(value) = self.vars.get(name) {
            return Ok(value.clone());
        }

        // Search the parent scope
        if let Some(parent) = &self.parent {
            return parent.borrow().get(name);
        }

        // Oh ooh
        Err(EnvironmentError::UndefinedVariable {
            name: name.to_string(),
        })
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
        self.current_scope().borrow_mut().define(name, value);
    }

    pub fn assign(&mut self, name: &str, value: &Value) -> EnvResult<()> {
        self.current_scope().borrow_mut().assign(name, value)
    }

    pub fn get(&self, name: &str) -> EnvResult<Value> {
        self.current_scope().borrow().get(name)
    }

    // TODO: there should be a better way of doing this
    pub fn enter_frame(&mut self, scope: LinkedScope) {
        self.scopes.push(scope);
        self.begin_scope();
    }

    // TODO: there should be a better way of doing this
    pub fn leave_frame(&mut self) {
        self.end_scope(); // end the scope
        self.end_scope(); // pop the frame
    }
}
