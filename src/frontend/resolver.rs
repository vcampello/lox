use crate::ast::Stmt;
use std::{collections::HashMap, slice::Iter};

use crate::ast::{ExprVisitor, StmtVisitor};

#[derive(Debug)]
pub struct Resolver<'a> {
    iter: Iter<'a, Stmt>,
    scopes: Vec<HashMap<String, bool>>,
}

impl<'a> Resolver<'a> {
    pub fn new(stms: &'a [Stmt]) -> Self {
        Self {
            iter: stms.iter(),
            scopes: Default::default(),
        }
    }
}

impl<'a> ExprVisitor for Resolver<'a> {
    type Output = ();

    fn visit_assignment(&mut self, expr: &crate::ast::AssignmentExpr) -> Self::Output {
        todo!()
    }

    fn visit_binary(&mut self, expr: &crate::ast::BinaryExpr) -> Self::Output {
        todo!()
    }

    fn visit_bool(&mut self, expr: &crate::ast::BoolLiteralExpr) -> Self::Output {
        todo!()
    }

    fn visit_call(&mut self, expr: &crate::ast::CallExpr) -> Self::Output {
        todo!()
    }

    fn visit_grouping(&mut self, expr: &crate::ast::GroupingExpr) -> Self::Output {
        todo!()
    }

    fn visit_logical(&mut self, expr: &crate::ast::LogicalExpr) -> Self::Output {
        todo!()
    }

    fn visit_nil(&mut self, expr: &crate::ast::NilExpr) -> Self::Output {
        todo!()
    }

    fn visit_number(&mut self, expr: &crate::ast::NumberLiteralExpr) -> Self::Output {
        todo!()
    }

    fn visit_string(&mut self, expr: &crate::ast::StringLiteralExpr) -> Self::Output {
        todo!()
    }

    fn visit_unary(&mut self, expr: &crate::ast::UnaryExpr) -> Self::Output {
        todo!()
    }

    fn visit_variable(&mut self, expr: &crate::ast::VariableExpr) -> Self::Output {
        todo!()
    }
}

impl<'a> StmtVisitor for Resolver<'a> {
    type Output = ();

    fn visit_block(&mut self, stmt: &crate::ast::BlockStmt) -> Self::Output {
        todo!()
    }

    fn visit_break(&mut self, stmt: &crate::ast::BreakStmt) -> Self::Output {
        todo!()
    }

    fn visit_conditional(&mut self, stmt: &crate::ast::ConditionalStmt) -> Self::Output {
        todo!()
    }

    fn visit_continue(&mut self, stmt: &crate::ast::ContinueStmt) -> Self::Output {
        todo!()
    }

    fn visit_expr_stmt(&mut self, stmt: &crate::ast::ExprStmt) -> Self::Output {
        todo!()
    }

    fn visit_for(&mut self, stmt: &crate::ast::ForStmt) -> Self::Output {
        todo!()
    }

    fn visit_function(&mut self, stmt: &crate::ast::FunctionStmt) -> Self::Output {
        todo!()
    }

    fn visit_return(&mut self, stmt: &crate::ast::ReturnStmt) -> Self::Output {
        todo!()
    }

    fn visit_variable(&mut self, stmt: &crate::ast::VariableStmt) -> Self::Output {
        todo!()
    }

    fn visit_while(&mut self, stmt: &crate::ast::WhileStmt) -> Self::Output {
        todo!()
    }
}
