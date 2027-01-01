use crate::{
    LoxError,
    backend::{Env, Interpreter, std_lib},
    frontend::{Parser, Resolver, Scanner},
};
use miette::{NamedSource, Report};

pub struct Lox {
    interpreter: Interpreter,
}

impl Default for Lox {
    fn default() -> Self {
        Self::new()
    }
}

pub type LoxResult<T> = Result<T, LoxError>;

impl Lox {
    pub fn new() -> Self {
        let mut env = Env::default();
        std_lib::register(&mut env);

        Self {
            interpreter: Interpreter::new(env),
        }
    }

    /// raw lox pipeline
    pub fn pipeline(&mut self, src: &str) -> LoxResult<()> {
        let mut scanner = Scanner::new(src);
        let tokens = scanner.scan_tokens()?;
        let mut parser = Parser::new(tokens);
        let stmts = parser.parse()?;
        let mut resolver = Resolver::default();
        resolver.resolve(&stmts); // TODO: wire it up properly
        dbg!(resolver);

        self.interpreter.execute(&stmts)?;

        Ok(())
    }

    /// wraps the lox pipeline to print errors
    pub fn run(&mut self, src_name: &str, src: &str) -> LoxResult<()> {
        if let Err(error) = self.pipeline(src) {
            let named_source = NamedSource::new(src_name, src.to_string());
            eprintln!(
                "{:?}",
                Report::new(error.clone()).with_source_code(named_source)
            );
            return Err(error);
        }

        Ok(())
    }
}
