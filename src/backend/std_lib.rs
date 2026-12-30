use std::io::{Write, stdout};

use super::*;

pub fn register(interpreter: &mut Interpreter) {
    let registry = [native_print(), native_clock()];
    for func in registry {
        interpreter.env.define_global(func.name, func.into());
    }
}

fn native_clock() -> NativeFunctionValue {
    NativeFunctionValue::new("clock", 0, |_| {
        use std::time::SystemTime;

        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|v| Value::Number(v.as_secs_f64()))
            .map_err(|e| e.to_string())
    })
}

fn native_print() -> NativeFunctionValue {
    NativeFunctionValue::new("print", 1, |args| {
        // there should only be 1 argument
        writeln!(&stdout(), "{}", args[0]).map_err(|e| e.to_string())?;

        Ok(Value::Nil)
    })
}
