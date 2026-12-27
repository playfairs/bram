use super::docs::type_name;
use atom_air::{Exit, Function, Inst, Module, Op, Shape, Signature, Value};

fn signature(sig: &Signature, module: &Module) -> String {
    let params = sig
        .params
        .iter()
        .map(|ty| type_name(*ty, module))
        .collect::<Vec<_>>()
        .join(", ");
    format!("({params}) -> {}", type_name(sig.result, module))
}

fn value(value: &Value) -> String {
    match value {
        Value::Int(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Str(s) => format!("{s:?}"),
        Value::Enum(id, tag) => format!("enum{id}({tag})"),
        Value::Aggregate(_, _) => "aggregate".into(),
    }
}

fn operator(op: Op) -> &'static str {
    match op {
        Op::Add => "+",
        Op::Sub => "-",
        Op::Mul => "*",
        Op::Div => "/",
        Op::Rem => "%",
        Op::Eq => "==",
        Op::Ne => "!=",
        Op::Lt => "<",
        Op::Le => "<=",
        Op::Gt => ">",
        Op::Ge => ">=",
        Op::And => "&&",
        Op::Or => "||",
    }
}

fn values(ids: &[usize]) -> String {
    ids.iter()
        .map(|id| format!("v{id}"))
        .collect::<Vec<_>>()
        .join(", ")
}

pub(crate) fn instruction(inst: &Inst, function: &Function, module: &Module) -> String {
    let dest = |id: usize| format!("v{id}: {}", type_name(function.values[id], module));
    match inst {
        Inst::Const(d, v) => format!("{} = const {}", dest(*d), value(v)),
        Inst::Load(d, l) => format!("{} = load l{l}", dest(*d)),
        Inst::Store(l, v) => format!("store l{l}, v{v}"),
        Inst::Binary(d, op, a, b) => format!("{} = v{a} {} v{b}", dest(*d), operator(*op)),
        Inst::Call(d, name, args) => {
            let call = format!("call {name}({})", values(args));
            match d {
                Some(d) => format!("{} = {call}", dest(*d)),
                None => call,
            }
        }
        Inst::Pack(d, args) => format!("{} = pack ({})", dest(*d), values(args)),
        Inst::Field(d, base, field) => format!("{} = field v{base}, {field}", dest(*d)),
        Inst::Index(d, base, index) => format!("{} = index v{base}, v{index}", dest(*d)),
    }
}

fn exit(exit: &Exit) -> String {
    match exit {
        Exit::Return(Some(v)) => format!("return v{v}"),
        Exit::Return(None) => "return".into(),
        Exit::Jump(block) => format!("jump b{block}"),
        Exit::Branch(v, yes, no) => format!("branch v{v}, b{yes}, b{no}"),
    }
}

pub fn format_air(module: &Module) -> String {
    let mut out = String::new();
    for (id, shape) in module.shapes.iter().enumerate() {
        let shape = match shape {
            Shape::Struct(fields) => format!(
                "struct {{ {} }}",
                fields
                    .iter()
                    .map(|ty| type_name(*ty, module))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Shape::Array(ty, len) => format!("[{}; {len}]", type_name(*ty, module)),
        };
        out.push_str(&format!("shape{id} = {shape}\n"));
    }
    for (id, count) in module.enums.iter().enumerate() {
        out.push_str(&format!("enum{id} = {count} variants\n"));
    }
    let mut imports: Vec<_> = module.imports.iter().collect();
    imports.sort_unstable_by_key(|(name, _)| *name);
    for (name, sig) in imports {
        out.push_str(&format!("import {name}{}\n", signature(sig, module)));
    }
    for function in &module.functions {
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(&format!(
            "fn {}{}\n",
            function.name,
            signature(&function.sig, module)
        ));
        if !function.locals.is_empty() {
            let locals = function
                .locals
                .iter()
                .enumerate()
                .map(|(id, ty)| format!("l{id}: {}", type_name(*ty, module)))
                .collect::<Vec<_>>()
                .join(", ");
            out.push_str(&format!("  locals {locals}\n"));
        }
        for (id, block) in function.blocks.iter().enumerate() {
            out.push_str(&format!("  b{id}:\n"));
            for inst in &block.code {
                out.push_str(&format!("    {}\n", instruction(inst, function, module)));
            }
            out.push_str(&format!("    {}\n", exit(&block.exit)));
        }
    }
    out
}
