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

fn type_name(ty: atom_air::Type, module: &Module) -> String {
    match ty {
        atom_air::Type::I32 => "i32".into(),
        atom_air::Type::Bool => "bool".into(),
        atom_air::Type::Str => "str".into(),
        atom_air::Type::Void => "void".into(),
        atom_air::Type::Enum(id) => format!("enum{id}"),
        atom_air::Type::Aggregate(id) => match &module.shapes[id as usize] {
            atom_air::Shape::Array(element, len) => {
                format!("[{}; {len}]", type_name(*element, module))
            }
            atom_air::Shape::Struct(_) => format!("struct{id}"),
        },
    }
}

pub fn dump(module: &Module) -> String {
    let mut output = String::new();
    let mut imports: Vec<_> = module.imports.iter().collect();
    imports.sort_unstable_by_key(|(name, _)| *name);
    for (name, sig) in imports {
        let params = sig
            .params
            .iter()
            .enumerate()
            .map(|(index, ty)| format!("arg{index}: {}", type_name(*ty, module)))
            .collect::<Vec<_>>()
            .join(", ");
        output.push_str(&format!(
            "import {name}({params}) -> {}\n",
            type_name(sig.result, module)
        ));
    }
    if !output.is_empty() {
        output.push('\n');
    }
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
