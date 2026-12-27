mod bytecode;
mod imports;
mod machine;

use atom_air::{Module, Type, Value};

pub fn run(module: &Module, program_args: &[String]) -> Result<i32, String> {
    let index = module
        .functions
        .iter()
        .position(|function| function.name == "main")
        .ok_or("missing main function")?;
    let main = &module.functions[index];
    if !main.sig.params.is_empty() || main.sig.result != Type::I32 {
        return Err("main must have signature fn main() -> i32".into());
    }
    let code = module
        .functions
        .iter()
        .map(bytecode::bytecode)
        .collect::<Vec<_>>();
    match machine::execute(module, &code, index, Vec::new(), program_args) {
        Ok(Some(Value::Int(code))) => Ok(code),
        Ok(_) => Err("main did not return an i32".into()),
        Err(error) => {
            eprintln!("Atom runtime error: {error}");
            Ok(255)
        }
    }
}

pub fn tests(module: &Module) -> Result<i32, String> {
    let tests = module
        .functions
        .iter()
        .enumerate()
        .filter(|(_, function)| function.name.starts_with("test_"))
        .collect::<Vec<_>>();
    let code = module
        .functions
        .iter()
        .map(bytecode::bytecode)
        .collect::<Vec<_>>();
    let mut failed = 0;

    for (index, function) in &tests {
        if !function.sig.params.is_empty() || function.sig.result != Type::Bool {
            return Err(format!(
                "test function '{}' must have signature fn {}() -> bool",
                function.name, function.name
            ));
        }
        match machine::execute(module, &code, *index, Vec::new(), &[]) {
            Ok(Some(Value::Bool(true))) => println!("test {} ... ok", function.name),
            Ok(Some(Value::Bool(false))) => {
                failed += 1;
                println!("test {} ... FAILED", function.name);
            }
            Ok(_) => {
                failed += 1;
                println!("test {} ... FAILED (invalid result)", function.name);
            }
            Err(error) => {
                failed += 1;
                println!("test {} ... FAILED ({error})", function.name);
            }
        }
    }

    println!("{} tests, {failed} failed", tests.len());
    Ok(i32::from(failed != 0))
}

pub fn dump(module: &Module) -> String {
    let mut output = String::new();
    for function in &module.functions {
        output.push_str(&format!("fn {}:\n", function.name));
        for (index, step) in bytecode::bytecode(function).iter().enumerate() {
            let text = match step {
                bytecode::Step::Inst(inst) => crate::tools::instruction(inst, function, module),
                bytecode::Step::Return(Some(value)) => format!("return v{value}"),
                bytecode::Step::Return(None) => "return".into(),
                bytecode::Step::Jump(target) => format!("jump @{target:04}"),
                bytecode::Step::Branch(value, yes, no) => {
                    format!("branch v{value}, @{yes:04}, @{no:04}")
                }
            };
            output.push_str(&format!("  @{index:04}  {text}\n"));
        }
        output.push('\n');
    }
    output
}
