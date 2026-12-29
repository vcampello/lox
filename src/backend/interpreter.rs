use std::{
    fmt::Display,
    io::{Write, stdout},
};

use super::*;
use crate::{ast::*, common::Span};

/// Carries information for unwinding loops and errors.
#[derive(Debug, Clone)]
pub enum ControlFlow {
    Break { span: Span },
    Continue { span: Span },
    Return { span: Span, value: Value },
    Error { error: RuntimeError }, // the runtime error already has the span
}

impl Display for ControlFlow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ControlFlow::Break { .. } => write!(f, "break"),
            ControlFlow::Continue { .. } => write!(f, "continue"),
            ControlFlow::Return { .. } => write!(f, "return"),
            ControlFlow::Error { error, .. } => write!(f, "{error}"),
        }
    }
}

/// Public Interpret result
pub type InterpreterResult<T> = Result<T, RuntimeError>;

/// Internal interpreter result to unwind loops.
type SignalResult<T> = Result<T, ControlFlow>;

pub struct Interpreter {
    env: Env,
    stdout: Box<dyn Write>,
}

impl Default for Interpreter {
    fn default() -> Self {
        Self::with_stdout()
    }
}

impl Interpreter {
    pub fn with_stdout() -> Self {
        Self::with_writer(Box::new(stdout()))
    }

    pub fn with_writer(stdout: Box<dyn Write>) -> Self {
        Self {
            env: Env::new(),
            stdout,
        }
    }

    // TODO: this doesn't belong inside the interpreter
    fn register_std_lib(&mut self) {
        let clock_fn = NativeFunctionValue::new("clock", 0, |_, _| {
            use std::time::SystemTime;

            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .map(|v| Value::Number(v.as_secs_f64()))
                .map_err(|e| e.to_string())
        });
        // FIX: this needs to be the global scope. it's okay for now
        self.env.define_global(clock_fn.name, clock_fn.into());

        let print_fn = NativeFunctionValue::new("print", 1, |ctx, args| {
            // it's safe to index since the caller checks the arity
            writeln!(ctx.stdout, "{}", args[0]).map_err(|e| e.to_string())?;

            Ok(Value::Nil)
        });
        self.env.define_global(print_fn.name, print_fn.into());
    }

    /// Execute a lox program and act as a boundary between internal flow logic and the external API
    pub fn execute(&mut self, stmts: &[Stmt]) -> InterpreterResult<()> {
        // TODO: move this to a more sensible mechanism. It's okay for the PoC
        self.register_std_lib();
        match self.visit_stmts(stmts) {
            Ok(v) => Ok(v),
            Err(signal) => match signal {
                ControlFlow::Break { span }
                | ControlFlow::Continue { span }
                | ControlFlow::Return { span, .. } => Err(RuntimeError::misplaced_control_flow(
                    signal.to_string(),
                    span,
                )),
                ControlFlow::Error { error, .. } => Err(error),
            },
        }
    }

    /// Wrap execution with an environment scope
    fn with_scope<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        self.env.begin_scope();

        let result = f(self);

        self.env.end_scope();
        result
    }

    /// Loop over a list of statements. This only exists so visit_stmt can remain atomic
    fn visit_stmts(&mut self, stmts: &[Stmt]) -> SignalResult<()> {
        for stmt in stmts.iter() {
            self.visit_stmt(stmt)?;
        }

        Ok(())
    }

    /// TODO: this will be removed once print is moved to the standard library
    fn writeln(&mut self, message: &str) {
        // TODO: handle this error
        writeln!(self.stdout, "{message}")
            .expect("failed to write to stdout - this should never fail");
    }

    fn call_function(&mut self, func: &FunctionValue, args: &[Value]) -> SignalResult<Value> {
        // Enter the context of the closure
        self.env.enter_frame(func.scope.clone());

        // Bind parameters
        for (param, arg) in func.stmt.params.iter().zip(args) {
            // assign to function scope
            self.env.define(&param.lexeme, arg.clone());
        }

        // execute body
        let result = self.visit_stmt(&func.stmt.body);

        // Leave the context of the closure
        self.env.leave_frame();

        // Catch returns
        match result {
            // function always return something
            Ok(()) => Ok(Value::Nil),
            Err(signal) => match signal {
                // it returned an actual value
                ControlFlow::Return { value, .. } => Ok(value),
                // invalid signals
                ControlFlow::Break { span } | ControlFlow::Continue { span } => {
                    Err(ControlFlow::Error {
                        error: RuntimeError::misplaced_control_flow(signal.to_string(), span),
                    })
                }
                // oh no
                ControlFlow::Error { .. } => Err(signal),
            },
        }
    }
}

impl StmtVisitor for Interpreter {
    type Output = SignalResult<()>;

    fn visit_block(&mut self, stmt: &BlockStmt) -> Self::Output {
        self.with_scope(|this| this.visit_stmts(&stmt.stmts))
    }

    fn visit_expr_stmt(&mut self, stmt: &ExprStmt) -> Self::Output {
        self.visit_expr(&stmt.expr)?;
        Ok(())
    }

    /// TODO: this will be removed once print is moved to the standard library
    fn visit_print(&mut self, stmt: &PrintStmt) -> Self::Output {
        let result = self.visit_expr(&stmt.expr)?;
        self.writeln(&result.to_string());
        Ok(())
    }

    fn visit_variable(&mut self, stmt: &VariableStmt) -> Self::Output {
        let value = match &stmt.initializer {
            Some(expr) => self.visit_expr(expr)?,
            None => Value::Nil,
        };
        self.env.define(&stmt.name, value);
        Ok(())
    }

    fn visit_conditional(&mut self, stmt: &ConditionalStmt) -> Self::Output {
        if self.visit_expr(&stmt.condition)?.is_truthy() {
            // else cute if branch
            self.visit_stmt(&stmt.when_true)?;
        } else if let Some(stmt) = &stmt.when_false {
            // execute else branch if defined
            self.visit_stmt(stmt)?;
        }

        Ok(())
    }

    fn visit_while(&mut self, stmt: &WhileStmt) -> Self::Output {
        while self.visit_expr(&stmt.condition)?.is_truthy() {
            match self.visit_stmt(&stmt.body) {
                Ok(_) | Err(ControlFlow::Continue { .. }) => {}
                Err(ControlFlow::Break { .. }) => break,
                Err(signal) => return Err(signal),
            }
        }

        Ok(())
    }

    fn visit_continue(&mut self, stmt: &ContinueStmt) -> Self::Output {
        Err(ControlFlow::Continue { span: stmt.span })
    }

    fn visit_break(&mut self, stmt: &BreakStmt) -> Self::Output {
        Err(ControlFlow::Break { span: stmt.span })
    }

    fn visit_for(&mut self, stmt: &ForStmt) -> Self::Output {
        // capture for loop initializer in a new scope
        self.with_scope(|this| {
            // run the initializer once
            if let Some(initializer) = &stmt.initializer {
                this.visit_stmt(initializer)?;
            }

            loop {
                // evaluate the condition
                if let Some(expr) = &stmt.condition
                    && !this.visit_expr(expr)?.is_truthy()
                {
                    break;
                }

                // evaluate the body
                match this.visit_stmt(&stmt.body) {
                    // run the increment expression for success & continue
                    Ok(_) | Err(ControlFlow::Continue { .. }) => {
                        if let Some(increment) = &stmt.increment {
                            this.visit_expr(increment)?;
                        }
                    }
                    // escape the loop
                    Err(ControlFlow::Break { .. }) => break,
                    Err(signal @ (ControlFlow::Return { .. } | ControlFlow::Error { .. })) => {
                        return Err(signal);
                    }
                }
            }

            // loop finished
            Ok(())
        })
    }

    fn visit_function(&mut self, stmt: &FunctionStmt) -> Self::Output {
        let declaration = FunctionValue::new(stmt.clone(), self.env.current_scope());
        self.env.define(&stmt.name, declaration.into());
        Ok(())
    }

    fn visit_return(&mut self, stmt: &ReturnStmt) -> Self::Output {
        let Some(expr) = &stmt.value else {
            return Err(ControlFlow::Return {
                value: Value::Nil,
                span: stmt.span,
            });
        };

        let value = self.visit_expr(expr)?;

        Err(ControlFlow::Return {
            value,
            span: stmt.span,
        })
    }
}

impl ExprVisitor for Interpreter {
    type Output = SignalResult<Value>;

    fn visit_unary(&mut self, expr: &UnaryExpr) -> Self::Output {
        let right_result = self.visit_expr(&expr.right)?;

        match (&expr.operator.value, right_result) {
            (UnaryOp::Neg, Value::Number(v)) => Ok(Value::Number(-v)),
            (UnaryOp::Not, v) => Ok(Value::Bool(!v.is_truthy())),
            _ => Err(ControlFlow::Error {
                error: RuntimeError::invalid_op(expr.operator.to_string(), expr.span),
            }),
        }
    }

    fn visit_binary(&mut self, expr: &BinaryExpr) -> Self::Output {
        let l_val = self.visit_expr(&expr.left)?;
        let r_val = self.visit_expr(&expr.right)?;

        match (&expr.operator.value, l_val, r_val) {
            // arithmetic
            (BinaryOp::Div, Value::Number(l), Value::Number(r)) => Ok(Value::Number(l / r)),
            (BinaryOp::Mul, Value::Number(l), Value::Number(r)) => Ok(Value::Number(l * r)),
            (BinaryOp::Sub, Value::Number(l), Value::Number(r)) => Ok(Value::Number(l - r)),
            (BinaryOp::Add, Value::Number(l), Value::Number(r)) => Ok(Value::Number(l + r)),

            // string concatenation
            (BinaryOp::Add, Value::String(l), r) => Ok(Value::String(l + &r.to_string())),
            (BinaryOp::Add, l, Value::String(r)) => Ok(Value::String(l.to_string() + &r)),

            // comparison
            (BinaryOp::Greater, Value::Number(l), Value::Number(r)) => Ok(Value::Bool(l > r)),
            (BinaryOp::GreaterEqual, Value::Number(l), Value::Number(r)) => Ok(Value::Bool(l >= r)),
            (BinaryOp::Less, Value::Number(l), Value::Number(r)) => Ok(Value::Bool(l < r)),
            (BinaryOp::LessEqual, Value::Number(l), Value::Number(r)) => Ok(Value::Bool(l <= r)),

            // equality - number
            (BinaryOp::EqualEqual, l, r) => Ok(Value::Bool(l == r)),
            (BinaryOp::BangEqual, l, r) => Ok(Value::Bool(l != r)),

            (op, ..) => Err(ControlFlow::Error {
                error: RuntimeError::invalid_op(op.to_string(), expr.span),
            }),
        }
    }

    fn visit_grouping(&mut self, expr: &GroupingExpr) -> Self::Output {
        self.visit_expr(&expr.group)
    }

    fn visit_variable(&mut self, expr: &VariableExpr) -> Self::Output {
        self.env.get(&expr.var.lexeme).map_err(|e| match e {
            EnvironmentError::UndefinedVariable { name: var_name } => ControlFlow::Error {
                error: RuntimeError::undefined_var(var_name, expr.span),
            },
        })
    }

    fn visit_assignment(&mut self, expr: &AssignmentExpr) -> Self::Output {
        let result = self.visit_expr(&expr.value)?;
        self.env
            .assign(&expr.name.lexeme, result.clone())
            .map_err(|e| match e {
                EnvironmentError::UndefinedVariable { name: var_name } => ControlFlow::Error {
                    error: RuntimeError::undefined_var(var_name, expr.span),
                },
            })?;
        Ok(result)
    }

    fn visit_logical(&mut self, expr: &LogicalExpr) -> Self::Output {
        match expr.operator.value {
            LogicalOp::And => {
                let left_result = self.visit_expr(&expr.left)?;
                match left_result.is_truthy() {
                    // short circuit
                    false => Ok(left_result),
                    // keep chaining so long as it's true
                    true => self.visit_expr(&expr.right),
                }
            }
            LogicalOp::Or => {
                let left_result = self.visit_expr(&expr.left)?;
                match left_result.is_truthy() {
                    // short circuit
                    true => Ok(left_result),
                    // keep chaining
                    false => self.visit_expr(&expr.right),
                }
            }
        }
    }

    fn visit_bool(&mut self, expr: &BoolLiteralExpr) -> Self::Output {
        Ok(Value::Bool(expr.value))
    }

    fn visit_number(&mut self, expr: &NumberLiteralExpr) -> Self::Output {
        Ok(Value::Number(expr.value))
    }

    fn visit_string(&mut self, expr: &StringLiteralExpr) -> Self::Output {
        Ok(Value::String(expr.value.to_string()))
    }

    fn visit_nil(&mut self, _expr: &NilExpr) -> Self::Output {
        Ok(Value::Nil)
    }

    fn visit_call(&mut self, expr: &CallExpr) -> Self::Output {
        // fetch function definition from environment
        let callee = self.visit_expr(&expr.callee)?;

        // extract the arity
        let arity = match &callee {
            Value::Function(v) => v.stmt.params.len(),
            Value::NativeFunction(v) => v.arity,
            // should this be the span of callee instead?
            _ => {
                return Err(ControlFlow::Error {
                    error: RuntimeError::not_callable(expr.callee.span),
                });
            }
        };

        // validate that the number of arguments is correct
        if expr.arguments.len() != arity {
            return Err(ControlFlow::Error {
                error: RuntimeError::incorrect_arity(arity, expr.arguments.len(), expr.span),
            });
        }

        // evaluate args in the current scope
        let args: Vec<Value> = expr
            .arguments
            .iter()
            .map(|arg| self.visit_expr(arg))
            .collect::<Result<_, _>>()?;

        // invoke the function
        let ctx = NativeFunctionContext {
            stdout: &mut *self.stdout,
        };
        match callee {
            Value::Function(func) => self.call_function(&func, &args),
            Value::NativeFunction(native) => match (native.f)(ctx, &args) {
                Ok(v) => Ok(v),
                Err(e) => Err(ControlFlow::Error {
                    error: RuntimeError::native(native.name, e, expr.span),
                }),
            },
            _ => unreachable!("non-callables returned above"),
        }
    }
}
