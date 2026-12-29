use atom_air::Value;

pub(super) fn imported(
    name: &str,
    args: &[Value],
    program_args: &[String],
) -> Result<Value, String> {
    match (name, args) {
        ("args.count", []) => Ok(Value::Int(atom_std::arg_count(program_args))),
        ("args.get", [Value::Int(i)]) => atom_std::arg_get(program_args, *i)
            .map(|s| Value::Str(s.to_owned()))
            .ok_or_else(|| "argument index out of bounds".into()),
        (
            "process.run",
            [
                Value::Str(executable),
                Value::Str(argument),
                Value::Str(extra),
            ],
        ) => Ok(Value::Int(atom_std::process_run(
            executable, argument, extra,
        ))),
        ("process.shell", [Value::Str(command), Value::Str(argument)]) => {
            Ok(Value::Int(atom_std::process_shell(command, argument)))
        }
        ("io.print" | "io.println", [Value::Str(s)]) => {
            Ok(Value::Int(atom_std::print(s, name == "io.println")))
        }
        ("math.min", [Value::Int(a), Value::Int(b)]) => {
            Ok(Value::Int(atom_std::atom_std_min(*a, *b)))
        }
        ("math.max", [Value::Int(a), Value::Int(b)]) => {
            Ok(Value::Int(atom_std::atom_std_max(*a, *b)))
        }
        ("math.abs", [Value::Int(a)]) => Ok(Value::Int(atom_std::atom_std_abs(*a))),
        ("strings.length", [Value::Str(s)]) => Ok(Value::Int(atom_std::length(s))),
        ("strings.equal", [Value::Str(a), Value::Str(b)]) => Ok(Value::Bool(atom_std::equal(a, b))),
        _ => Err(format!("unknown runtime function {name}")),
    }
}
