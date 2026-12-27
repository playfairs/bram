use atom_air::{Module, Shape, Type};

pub(super) fn type_name(ty: Type, module: &Module) -> String {
    match ty {
        Type::I32 => "i32".into(),
        Type::Bool => "bool".into(),
        Type::Str => "str".into(),
        Type::Void => "void".into(),
        Type::Enum(id) => format!("enum {id}"),
        Type::Aggregate(id) => match &module.shapes[id as usize] {
            Shape::Array(t, len) => format!("[{}; {len}]", type_name(*t, module)),
            Shape::Struct(_) => format!("struct {id}"),
        },
    }
}

pub fn docs(module: &Module) -> String {
    let mut out = String::from("Atom API\n========\n\n");
    for f in &module.functions {
        let params = f
            .sig
            .params
            .iter()
            .enumerate()
            .map(|(i, t)| format!("arg{i}: {}", type_name(*t, module)))
            .collect::<Vec<_>>()
            .join(", ");
        out.push_str(&format!(
            "{}\n{}\n\n::\n\n    fn {}({params}) -> {}\n\n",
            f.name,
            "-".repeat(f.name.len()),
            f.name,
            type_name(f.sig.result, module)
        ));
    }
    out
}
