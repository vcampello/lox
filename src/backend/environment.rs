#![allow(dead_code)] // remove thas one it replaces the other implementation

use thiserror::Error;

use super::Value;
use std::{cell::RefCell, collections::HashMap, rc::Rc};

pub type LinkedScope = Rc<RefCell<Scope>>;

impl From<Scope> for LinkedScope {
    fn from(value: Scope) -> Self {
        Rc::new(RefCell::new(value))
    }
}

#[derive(Debug, Default)]
pub struct Scope {
    parent: Option<LinkedScope>,
    vars: HashMap<String, Value>,
}

impl Scope {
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
    global: LinkedScope,
    scopes: Vec<LinkedScope>,
}

impl Default for Env {
    fn default() -> Self {
        Self::new()
    }
}

impl Env {
    pub fn new() -> Self {
        Self {
            global: Scope::new(None).into(),
            scopes: vec![],
        }
    }

    pub fn begin_scope(&mut self) {
        let parent = self.current_scope();
        let new_scope = Scope::new(Some(parent));
        self.scopes.push(new_scope.into());
    }

    pub fn end_scope(&mut self) {
        self.scopes.pop();
    }

    pub fn current_scope(&self) -> LinkedScope {
        self.scopes.last().unwrap_or(&self.global).clone()
    }

    /// Define a variable in the global scope
    pub fn define_global(&mut self, name: &str, value: &Value) {
        self.global.borrow_mut().define(name, value);
    }

    /// Define a variable in the current scope
    pub fn define(&mut self, name: &str, value: &Value) {
        self.current_scope().borrow_mut().define(name, value);
    }

    pub fn assign(&mut self, name: &str, value: &Value) -> EnvResult<()> {
        self.current_scope().borrow_mut().assign(name, value)
    }

    pub fn get(&self, name: &str) -> EnvResult<Value> {
        self.current_scope().borrow().get(name)
    }

    /// Starts a call scope whose parent is the closure's scope, not the caller's.
    pub fn enter_frame(&mut self, closure: LinkedScope) {
        self.scopes.push(Scope::new(Some(closure)).into());
    }

    /// Ends a call scope whose parent is the closure's scope, not the caller's.
    pub fn leave_frame(&mut self) {
        self.end_scope();
    }
}
