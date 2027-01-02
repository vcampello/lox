use std::collections::HashMap;

use crate::{ast::*, common::NodeId};

// This might become a struct eventually
pub type ResolvedLocals = HashMap<NodeId, usize>;

/// Run static analysis for variables
pub fn resolve_locals(stmts: &[Stmt]) -> ResolvedLocals {
    let mut resolver = Resolver::default();
    resolver.resolve_stmts(stmts);

    resolver.locals
}

#[derive(Debug, Default)]
struct Resolver {
    scopes: Vec<HashMap<String, bool>>,
    locals: ResolvedLocals,
}

impl Resolver {
    fn resolve_stmts(&mut self, stmts: &[Stmt]) {
        for stmt in stmts {
            self.visit_stmt(stmt);
        }
    }

    fn register_local(&mut self, node_id: NodeId, name: &str) {
        if let Some(index) = self.scopes.iter().rev().position(|s| s.contains_key(name)) {
            self.locals.insert(node_id, index);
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
        if let Some(is_ready) = self.scopes.last_mut().and_then(|s| s.get_mut(name)) {
            *is_ready = true;
        }
    }
}

impl ExprVisitor for Resolver {
    type Output = ();

    fn visit_assignment(&mut self, expr: &AssignmentExpr) -> Self::Output {
        self.visit_expr(&expr.value);
        self.register_local(expr.node_id, &expr.name.lexeme);
    }

    fn visit_binary(&mut self, expr: &BinaryExpr) {
        self.visit_expr(&expr.left);
        self.visit_expr(&expr.right);
    }

    fn visit_bool(&mut self, _expr: &BoolLiteralExpr) -> Self::Output {
        // nothing to do
    }

    fn visit_call(&mut self, expr: &CallExpr) -> Self::Output {
        self.visit_expr(&expr.callee);
        for param in &expr.arguments {
            self.visit_expr(&param);
        }
    }

    fn visit_grouping(&mut self, expr: &GroupingExpr) -> Self::Output {
        self.visit_expr(&expr.group);
    }

    fn visit_logical(&mut self, expr: &LogicalExpr) -> Self::Output {
        self.visit_expr(&expr.left);
        self.visit_expr(&expr.right);
    }

    fn visit_nil(&mut self, _expr: &NilLiteralExpr) -> Self::Output {
        // nothing to do
    }

    fn visit_number(&mut self, _expr: &NumberLiteralExpr) -> Self::Output {
        // nothing to do
    }

    fn visit_string(&mut self, _expr: &StringLiteralExpr) -> Self::Output {
        // nothing to do
    }

    fn visit_unary(&mut self, expr: &UnaryExpr) -> Self::Output {
        self.visit_expr(&expr.right);
    }

    fn visit_variable(&mut self, expr: &VariableExpr) -> Self::Output {
        if self.scopes.last().and_then(|s| s.get(&expr.var.lexeme)) == Some(&false) {
            todo!("Can't read local variable in its own initializer.");
        }

        self.register_local(expr.node_id, &expr.var.lexeme);
    }
}

impl StmtVisitor for Resolver {
    type Output = ();

    fn visit_block(&mut self, stmt: &BlockStmt) -> Self::Output {
        self.begin_scope();
        self.resolve_stmts(&stmt.stmts);
        self.end_scope();
    }

    fn visit_break(&mut self, _stmt: &BreakStmt) -> Self::Output {}

    fn visit_conditional(&mut self, stmt: &ConditionalStmt) -> Self::Output {
        self.visit_expr(&stmt.condition);
        self.visit_stmt(&stmt.when_true);
        if let Some(when_false) = stmt.when_false.as_ref() {
            self.visit_stmt(&when_false);
        }
    }

    fn visit_continue(&mut self, _stmt: &ContinueStmt) -> Self::Output {}

    fn visit_expr_stmt(&mut self, stmt: &ExprStmt) -> Self::Output {
        self.visit_expr(&stmt.expr);
    }

    fn visit_for(&mut self, stmt: &ForStmt) -> Self::Output {
        if let Some(initializer) = stmt.initializer.as_ref() {
            self.visit_stmt(initializer);
        }
        if let Some(condition) = stmt.condition.as_ref() {
            self.visit_expr(condition);
        }
        if let Some(increment) = stmt.increment.as_ref() {
            self.visit_expr(increment);
        }

        self.visit_stmt(&stmt.body);
    }

    fn visit_function(&mut self, stmt: &FunctionStmt) -> Self::Output {
        self.declare(stmt.name.clone());
        self.define(&stmt.name);

        self.begin_scope();
        for param in &stmt.params {
            self.declare(param.lexeme.clone());
            self.define(&param.lexeme);
        }

        self.visit_stmt(&stmt.body);

        self.end_scope();
    }

    fn visit_return(&mut self, stmt: &ReturnStmt) -> Self::Output {
        if let Some(value_expr) = stmt.value.as_ref() {
            self.visit_expr(value_expr)
        }
    }

    fn visit_variable(&mut self, stmt: &VariableStmt) -> Self::Output {
        self.declare(stmt.name.clone());
        if let Some(initializer) = &stmt.initializer {
            self.visit_expr(initializer);
        }
        self.define(&stmt.name);
    }

    fn visit_while(&mut self, stmt: &WhileStmt) -> Self::Output {
        self.visit_expr(&stmt.condition);
        self.visit_stmt(&stmt.body);
    }
}
