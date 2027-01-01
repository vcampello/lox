use std::collections::HashMap;

use crate::{ast::*, common::Span};

#[derive(Debug, Default)]
pub struct Resolver {
    pub scopes: Vec<HashMap<String, bool>>,
    pub locals: HashMap<Span, usize>,
}

impl Resolver {
    pub fn resolve(&mut self, stmts: &[Stmt]) {
        for stmt in stmts {
            self.visit_stmt(stmt);
        }
    }

    fn resolve_local(&mut self, span: Span, name: &str) {
        if let Some(index) = self.scopes.iter().rev().position(|s| s.contains_key(name)) {
            self.locals.insert(span, index);
            return;
        }
    }

    fn begin_scope(&mut self) {
        self.scopes.push(Default::default());
    }

    fn end_scope(&mut self) {
        self.scopes.pop();
    }

    /// Declares a variable in the innermost scope and mark it as not ready
    fn declare(&mut self, name: String) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name, false);
        }
    }

    /// Mark a variable in the innermost scope as ready
    fn define(&mut self, name: &str) {
        if let Some(scope) = self.scopes.last_mut()
            && let Some(is_ready) = scope.get_mut(name)
        {
            *is_ready = true;
        }
    }
}

impl ExprVisitor for Resolver {
    type Output = ();

    fn visit_assignment(&mut self, _expr: &AssignmentExpr) -> Self::Output {}

    fn visit_binary(&mut self, _expr: &BinaryExpr) -> Self::Output {}

    fn visit_bool(&mut self, _expr: &BoolLiteralExpr) -> Self::Output {}

    fn visit_call(&mut self, _expr: &CallExpr) -> Self::Output {}

    fn visit_grouping(&mut self, _expr: &GroupingExpr) -> Self::Output {}

    fn visit_logical(&mut self, _expr: &LogicalExpr) -> Self::Output {}

    fn visit_nil(&mut self, _expr: &NilExpr) -> Self::Output {}

    fn visit_number(&mut self, _expr: &NumberLiteralExpr) -> Self::Output {}

    fn visit_string(&mut self, _expr: &StringLiteralExpr) -> Self::Output {}

    fn visit_unary(&mut self, _expr: &UnaryExpr) -> Self::Output {}

    fn visit_variable(&mut self, expr: &VariableExpr) -> Self::Output {
        if let Some(scope) = self.scopes.last()
            && !scope.get(&expr.var.lexeme).unwrap_or(&false)
        {
            todo!("Can't read local variable in its own initializer.");
        }

        self.resolve_local(expr.span, &expr.var.lexeme);
    }
}

impl StmtVisitor for Resolver {
    type Output = ();

    fn visit_block(&mut self, stmt: &BlockStmt) -> Self::Output {
        self.begin_scope();
        self.resolve(&stmt.stmts);
        self.end_scope();
    }

    fn visit_break(&mut self, _stmt: &BreakStmt) -> Self::Output {}

    fn visit_conditional(&mut self, _stmt: &ConditionalStmt) -> Self::Output {}

    fn visit_continue(&mut self, _stmt: &ContinueStmt) -> Self::Output {}

    fn visit_expr_stmt(&mut self, _stmt: &ExprStmt) -> Self::Output {}

    fn visit_for(&mut self, _stmt: &ForStmt) -> Self::Output {}

    fn visit_function(&mut self, _stmt: &FunctionStmt) -> Self::Output {}

    fn visit_return(&mut self, _stmt: &ReturnStmt) -> Self::Output {}

    fn visit_variable(&mut self, stmt: &VariableStmt) -> Self::Output {
        self.declare(stmt.name.clone());
        if let Some(initializer) = &stmt.initializer {
            self.visit_expr(initializer);
        }
        self.define(&stmt.name);
    }

    fn visit_while(&mut self, _stmt: &WhileStmt) -> Self::Output {}
}
