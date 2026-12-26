use std::collections::{HashMap, HashSet};

pub const AIR_VERSION: u32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    I32,
    Bool,
    Str,
    Void,
    Aggregate(u32),
    Enum(u32),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Int(i32),
    Bool(bool),
    Str(String),
    Enum(u32, i32),
    Aggregate(Type, Vec<Value>),
}

impl Value {
    pub fn ty(&self) -> Type {
        match self {
            Self::Int(_) => Type::I32,
            Self::Bool(_) => Type::Bool,
            Self::Str(_) => Type::Str,
            Self::Enum(id, _) => Type::Enum(*id),
            Self::Aggregate(ty, _) => *ty,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
}

impl Op {
    pub fn result(self, left: Type, right: Type) -> Option<Type> {
        if left != right {
            return None;
        }
        match self {
            Self::Add | Self::Sub | Self::Mul | Self::Div | Self::Rem if left == Type::I32 => {
                Some(Type::I32)
            }
            Self::Eq | Self::Ne
                if matches!(left, Type::I32 | Type::Bool | Type::Str | Type::Enum(_)) =>
            {
                Some(Type::Bool)
            }
            Self::Lt | Self::Le | Self::Gt | Self::Ge if left == Type::I32 => Some(Type::Bool),
            Self::And | Self::Or if left == Type::Bool => Some(Type::Bool),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub enum Inst {
    Const(usize, Value),
    Load(usize, usize),
    Store(usize, usize),
    Binary(usize, Op, usize, usize),
    Call(Option<usize>, String, Vec<usize>),
    Pack(usize, Vec<usize>),
    Field(usize, usize, usize),
    Index(usize, usize, usize),
}

#[derive(Clone, Debug)]
pub enum Exit {
    Return(Option<usize>),
    Jump(usize),
    Branch(usize, usize, usize),
}

#[derive(Clone, Debug)]
pub struct Block {
    pub code: Vec<Inst>,
    pub exit: Exit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signature {
    pub params: Vec<Type>,
    pub result: Type,
}

#[derive(Clone, Debug)]
pub struct Function {
    pub name: String,
    pub sig: Signature,
    pub locals: Vec<Type>,
    pub values: Vec<Type>,
    pub blocks: Vec<Block>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shape {
    Struct(Vec<Type>),
    Array(Type, usize),
}

impl Shape {
    pub fn fields(&self) -> Vec<Type> {
        match self {
            Self::Struct(fields) => fields.clone(),
            Self::Array(ty, len) => vec![*ty; *len],
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Module {
    pub functions: Vec<Function>,
    pub imports: HashMap<String, Signature>,
    pub shapes: Vec<Shape>,
    pub enums: Vec<usize>,
}

pub fn verify(module: &Module) -> Result<(), String> {
    let valid_type = |ty: Type| match ty {
        Type::Aggregate(id) => (id as usize) < module.shapes.len(),
        Type::Enum(id) => (id as usize) < module.enums.len(),
        _ => true,
    };
    for shape in &module.shapes {
        let fields = match shape {
            Shape::Struct(fields) if !fields.is_empty() => fields.clone(),
            Shape::Array(ty, len) if (1..=4096).contains(len) => vec![*ty],
            _ => return Err("invalid aggregate shape".into()),
        };
        if fields.iter().any(|t| !valid_type(*t) || *t == Type::Void) {
            return Err("invalid aggregate field type".into());
        }
    }
    fn visit(id: usize, shapes: &[Shape], state: &mut [u8]) -> Result<(), String> {
        match state[id] {
            1 => return Err("recursive value type".into()),
            2 => return Ok(()),
            _ => {}
        }
        state[id] = 1;
        for ty in shapes[id].fields() {
            if let Type::Aggregate(child) = ty {
                visit(child as usize, shapes, state)?;
            }
        }
        state[id] = 2;
        Ok(())
    }
    let mut state = vec![0; module.shapes.len()];
    for id in 0..module.shapes.len() {
        visit(id, &module.shapes, &mut state)?;
    }
    if module.enums.contains(&0) {
        return Err("empty enum".into());
    }
    for (name, sig) in &module.imports {
        if name.is_empty()
            || sig
                .params
                .iter()
                .any(|t| !valid_type(*t) || *t == Type::Void)
            || !valid_type(sig.result)
        {
            return Err(format!("invalid import {name}"));
        }
    }
    let mut signatures = module.imports.clone();
    for f in &module.functions {
        if signatures.insert(f.name.clone(), f.sig.clone()).is_some() {
            return Err(format!("duplicate function {}", f.name));
        }
    }
    for f in &module.functions {
        if f.blocks.is_empty()
            || !f.locals.starts_with(&f.sig.params)
            || f.locals
                .iter()
                .chain(&f.values)
                .chain(&f.sig.params)
                .any(|t| !valid_type(*t) || *t == Type::Void)
            || !valid_type(f.sig.result)
        {
            return Err(format!("invalid function {}", f.name));
        }
        let mut definitions = HashSet::new();
        for b in &f.blocks {
            for i in &b.code {
                let dest = match i {
                    Inst::Const(d, _)
                    | Inst::Load(d, _)
                    | Inst::Binary(d, _, _, _)
                    | Inst::Pack(d, _)
                    | Inst::Field(d, _, _)
                    | Inst::Index(d, _, _) => Some(*d),
                    Inst::Call(d, _, _) => *d,
                    Inst::Store(_, _) => None,
                };
                if let Some(d) = dest
                    && (!definitions.insert(d) || d >= f.values.len())
                {
                    return Err(format!("invalid value {d} in {}", f.name));
                }
            }
        }
        let ty = |v: usize| {
            f.values
                .get(v)
                .copied()
                .ok_or_else(|| format!("invalid value {v}"))
        };
        for b in &f.blocks {
            for i in &b.code {
                let valid = match i {
                    Inst::Const(d, v) => {
                        ty(*d)? == v.ty()
                            && match v {
                                Value::Enum(id, tag) => module
                                    .enums
                                    .get(*id as usize)
                                    .is_some_and(|n| *tag >= 0 && (*tag as usize) < *n),
                                Value::Aggregate(_, _) => false,
                                _ => true,
                            }
                    }
                    Inst::Pack(d, args) => match ty(*d)? {
                        Type::Aggregate(id) => {
                            let fields = module.shapes[id as usize].fields();
                            let args =
                                args.iter().map(|v| ty(*v)).collect::<Result<Vec<_>, _>>()?;
                            fields == args
                        }
                        _ => false,
                    },
                    Inst::Field(d, base, index) => match ty(*base)? {
                        Type::Aggregate(id) => {
                            module.shapes[id as usize].fields().get(*index) == Some(&ty(*d)?)
                        }
                        _ => false,
                    },
                    Inst::Index(d, base, index) => match ty(*base)? {
                        Type::Aggregate(id) => {
                            matches!(module.shapes[id as usize], Shape::Array(t, _) if t == ty(*d)?)
                                && ty(*index)? == Type::I32
                        }
                        _ => false,
                    },
                    Inst::Load(d, l) => f.locals.get(*l) == Some(&ty(*d)?),
                    Inst::Store(l, v) => f.locals.get(*l) == Some(&ty(*v)?),
                    Inst::Binary(d, op, a, c) => op.result(ty(*a)?, ty(*c)?) == Some(ty(*d)?),
                    Inst::Call(d, name, args) => {
                        let sig = signatures
                            .get(name)
                            .ok_or_else(|| format!("unknown function {name}"))?;
                        let types = args.iter().map(|v| ty(*v)).collect::<Result<Vec<_>, _>>()?;
                        types == sig.params
                            && match d {
                                Some(v) => sig.result != Type::Void && ty(*v)? == sig.result,
                                None => sig.result == Type::Void,
                            }
                    }
                };
                if !valid {
                    return Err(format!("invalid instruction in {}", f.name));
                }
            }
            let valid = match b.exit {
                Exit::Return(Some(v)) => ty(v)? == f.sig.result,
                Exit::Return(None) => f.sig.result == Type::Void,
                Exit::Jump(b) => b < f.blocks.len(),
                Exit::Branch(v, a, c) => {
                    ty(v)? == Type::Bool && a < f.blocks.len() && c < f.blocks.len()
                }
            };
            if !valid {
                return Err(format!("invalid terminator in {}", f.name));
            }
        }
        verify_flow(f)?;
    }
    Ok(())
}

fn verify_flow(f: &Function) -> Result<(), String> {
    let n = f.blocks.len();
    let mut preds = vec![Vec::new(); n];
    for (i, block) in f.blocks.iter().enumerate() {
        match block.exit {
            Exit::Jump(t) => preds[t].push(i),
            Exit::Branch(_, a, b) => {
                preds[a].push(i);
                preds[b].push(i);
            }
            Exit::Return(_) => {}
        }
    }
    let mut reached = HashSet::new();
    let mut todo = vec![0];
    while let Some(i) = todo.pop() {
        if !reached.insert(i) {
            continue;
        }
        match f.blocks[i].exit {
            Exit::Jump(t) => todo.push(t),
            Exit::Branch(_, a, b) => {
                todo.push(a);
                todo.push(b);
            }
            Exit::Return(_) => {}
        }
    }
    if reached.len() != n {
        return Err(format!("unreachable block in {}", f.name));
    }
    let all: HashSet<_> = (0..f.values.len() + f.locals.len()).collect();
    let initial: HashSet<_> = (0..f.sig.params.len())
        .map(|i| f.values.len() + i)
        .collect();
    let mut incoming = vec![all.clone(); n];
    let mut outgoing = vec![all; n];
    loop {
        let mut changed = false;
        for i in 0..n {
            let input = if i == 0 {
                initial.clone()
            } else {
                let mut p = preds[i].iter();
                let first = *p.next().ok_or("block without predecessor")?;
                let mut set = outgoing[first].clone();
                for &j in p {
                    set.retain(|v| outgoing[j].contains(v));
                }
                set
            };
            let mut output = input.clone();
            for inst in &f.blocks[i].code {
                match inst {
                    Inst::Const(d, _)
                    | Inst::Load(d, _)
                    | Inst::Binary(d, _, _, _)
                    | Inst::Pack(d, _)
                    | Inst::Field(d, _, _)
                    | Inst::Index(d, _, _) => {
                        output.insert(*d);
                    }
                    Inst::Call(Some(d), _, _) => {
                        output.insert(*d);
                    }
                    Inst::Store(l, _) => {
                        output.insert(f.values.len() + l);
                    }
                    Inst::Call(None, _, _) => {}
                }
            }
            if incoming[i] != input || outgoing[i] != output {
                incoming[i] = input;
                outgoing[i] = output;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    for (i, block) in f.blocks.iter().enumerate() {
        let mut known = incoming[i].clone();
        for inst in &block.code {
            let (uses, def) = match inst {
                Inst::Const(d, _) => (vec![], Some(*d)),
                Inst::Load(d, l) => (vec![f.values.len() + l], Some(*d)),
                Inst::Store(l, v) => (vec![*v], Some(f.values.len() + l)),
                Inst::Binary(d, _, a, b) => (vec![*a, *b], Some(*d)),
                Inst::Call(d, _, args) => (args.clone(), *d),
                Inst::Pack(d, args) => (args.clone(), Some(*d)),
                Inst::Field(d, base, _) => (vec![*base], Some(*d)),
                Inst::Index(d, base, index) => (vec![*base, *index], Some(*d)),
            };
            if uses.iter().any(|v| !known.contains(v)) {
                return Err(format!("value used before definition in {}", f.name));
            }
            if let Some(d) = def {
                known.insert(d);
            }
        }
        let value = match block.exit {
            Exit::Return(v) => v,
            Exit::Branch(v, _, _) => Some(v),
            Exit::Jump(_) => None,
        };
        if value.is_some_and(|v| !known.contains(&v)) {
            return Err(format!("undefined terminator value in {}", f.name));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn module(code: Vec<Inst>, exit: Exit) -> Module {
        Module {
            functions: vec![Function {
                name: "main".into(),
                sig: Signature {
                    params: vec![],
                    result: Type::I32,
                },
                locals: vec![Type::I32],
                values: vec![Type::I32, Type::I32],
                blocks: vec![Block { code, exit }],
            }],
            imports: HashMap::new(),
            ..Module::default()
        }
    }

    #[test]
    fn verifies_typed_values() {
        let m = module(
            vec![
                Inst::Const(0, Value::Int(3)),
                Inst::Store(0, 0),
                Inst::Load(1, 0),
            ],
            Exit::Return(Some(1)),
        );
        assert!(verify(&m).is_ok());
    }

    #[test]
    fn rejects_uninitialized_local() {
        let m = module(vec![Inst::Load(0, 0)], Exit::Return(Some(0)));
        assert!(verify(&m).is_err());
    }

    #[test]
    fn rejects_missing_target() {
        let m = module(vec![], Exit::Jump(3));
        assert!(verify(&m).is_err());
    }

    #[test]
    fn rejects_invalid_type() {
        let m = module(
            vec![Inst::Const(0, Value::Bool(true))],
            Exit::Return(Some(0)),
        );
        assert!(verify(&m).is_err());
    }
}

impl Op {
    pub fn eval(self, left: &Value, right: &Value) -> Result<Value, String> {
        use Op::*;
        match (self, left, right) {
            (op, Value::Int(a), Value::Int(b)) => Ok(match op {
                Add => Value::Int(a.wrapping_add(*b)),
                Sub => Value::Int(a.wrapping_sub(*b)),
                Mul => Value::Int(a.wrapping_mul(*b)),
                Div | Rem if *b == 0 => return Err("division by zero".into()),
                Div => Value::Int(a.wrapping_div(*b)),
                Rem => Value::Int(a.wrapping_rem(*b)),
                Eq => Value::Bool(a == b),
                Ne => Value::Bool(a != b),
                Lt => Value::Bool(a < b),
                Le => Value::Bool(a <= b),
                Gt => Value::Bool(a > b),
                Ge => Value::Bool(a >= b),
                _ => return Err("invalid integer operation".into()),
            }),
            (op, Value::Bool(a), Value::Bool(b)) => Ok(Value::Bool(match op {
                And => *a && *b,
                Or => *a || *b,
                Eq => a == b,
                Ne => a != b,
                _ => return Err("invalid boolean operation".into()),
            })),
            (op, Value::Str(a), Value::Str(b)) => match op {
                Eq => Ok(Value::Bool(a == b)),
                Ne => Ok(Value::Bool(a != b)),
                _ => Err("invalid string operation".into()),
            },
            (op, Value::Enum(a, x), Value::Enum(b, y)) if a == b => match op {
                Eq => Ok(Value::Bool(x == y)),
                Ne => Ok(Value::Bool(x != y)),
                _ => Err("invalid enum operation".into()),
            },
            _ => Err("invalid operands".into()),
        }
    }
}

pub fn fold_constants(module: &mut Module) {
    for function in &mut module.functions {
        for block in &mut function.blocks {
            let mut known = HashMap::new();
            for inst in &mut block.code {
                match inst {
                    Inst::Const(d, value) => {
                        known.insert(*d, value.clone());
                    }
                    Inst::Binary(d, op, a, b) => {
                        let folded = known
                            .get(a)
                            .zip(known.get(b))
                            .and_then(|(a, b)| op.eval(a, b).ok());
                        if let Some(value) = folded {
                            known.insert(*d, value.clone());
                            *inst = Inst::Const(*d, value);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}

#[cfg(test)]
mod shapes_tests {
    use super::*;

    #[test]
    fn rejects_recursive_value_shapes() {
        let module = Module {
            shapes: vec![Shape::Struct(vec![Type::Aggregate(0)])],
            ..Module::default()
        };
        assert!(verify(&module).unwrap_err().contains("recursive"));
    }

    #[test]
    fn rejects_invalid_array_lengths() {
        let module = Module {
            shapes: vec![Shape::Array(Type::I32, 0)],
            ..Module::default()
        };
        assert!(verify(&module).is_err());
    }

    #[test]
    fn folds_string_equality() {
        assert_eq!(
            Op::Eq
                .eval(&Value::Str("é".into()), &Value::Str("é".into()))
                .unwrap(),
            Value::Bool(true)
        );
    }
}

#[cfg(test)]
mod import_tests {
    use super::*;

    #[test]
    fn rejects_invalid_import_signature() {
        let mut module = Module::default();
        module.imports.insert(
            "external".into(),
            Signature {
                params: vec![Type::Void],
                result: Type::I32,
            },
        );
        assert!(verify(&module).unwrap_err().contains("invalid import"));
    }
}
