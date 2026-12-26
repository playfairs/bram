use super::{
    ast::{Decl, Expr, Stmt},
    types::Types,
};
use atom_air::{Exit, Function, Inst, Op, Shape, Signature, Type, Value};
use std::collections::HashMap;

pub(super) struct Draft {
    pub(super) code: Vec<Inst>,
    pub(super) exit: Option<Exit>,
}

pub(super) struct Lower<'a> {
    pub(super) f: Function,
    pub(super) blocks: Vec<Draft>,
    pub(super) current: usize,
    scopes: Vec<HashMap<String, (usize, bool)>>,
    sigs: &'a HashMap<String, Signature>,
    prefix: String,
    imports: Vec<String>,
    loops: Vec<(usize, usize)>,
    types: &'a mut Types,
}

impl<'a> Lower<'a> {
    pub(super) fn new(
        d: &Decl,
        sigs: &'a HashMap<String, Signature>,
        prefix: &str,
        imports: &[String],
        types: &'a mut Types,
    ) -> Result<Self, String> {
        let mut scope = HashMap::new();
        for (i, (name, ty)) in d.params.iter().enumerate() {
            if *ty == Type::Void || scope.insert(name.clone(), (i, false)).is_some() {
                return Err(format!("invalid parameter {name}"));
            }
        }
        Ok(Self {
            f: Function {
                name: format!("{prefix}{}", d.name),
                sig: Signature {
                    params: d.params.iter().map(|p| p.1).collect(),
                    result: d.result,
                },
                locals: d.params.iter().map(|p| p.1).collect(),
                values: Vec::new(),
                blocks: Vec::new(),
            },
            blocks: vec![Draft {
                code: Vec::new(),
                exit: None,
            }],
            current: 0,
            scopes: vec![scope],
            sigs,
            prefix: prefix.into(),
            imports: imports.to_vec(),
            loops: Vec::new(),
            types,
        })
    }
    fn value(&mut self, ty: Type) -> usize {
        let id = self.f.values.len();
        self.f.values.push(ty);
        id
    }
    fn emit(&mut self, inst: Inst) {
        self.blocks[self.current].code.push(inst);
    }
    pub(super) fn end(&mut self, exit: Exit) {
        self.blocks[self.current].exit = Some(exit);
    }
    fn block(&mut self) -> usize {
        let n = self.blocks.len();
        self.blocks.push(Draft {
            code: Vec::new(),
            exit: None,
        });
        n
    }
    fn local(&self, name: &str) -> Result<(usize, bool), String> {
        self.scopes
            .iter()
            .rev()
            .find_map(|s| s.get(name).copied())
            .ok_or_else(|| format!("unknown local '{name}'"))
    }
    fn expr(&mut self, e: &Expr) -> Result<(usize, Type), String> {
        match e {
            Expr::Lit(v) => {
                let ty = v.ty();
                let id = self.value(ty);
                self.emit(Inst::Const(id, v.clone()));
                Ok((id, ty))
            }
            Expr::Array(items) => {
                if items.is_empty() || items.len() > 4096 {
                    return Err("array length must be between 1 and 4096".into());
                }
                let mut ids = Vec::new();
                let mut element = None;
                for item in items {
                    let (id, ty) = self.expr(item)?;
                    if ty == Type::Void || element.is_some_and(|t| t != ty) {
                        return Err("array elements must have the same value type".into());
                    }
                    element = Some(ty);
                    ids.push(id);
                }
                let ty = self.types.array(element.unwrap(), ids.len());
                let dest = self.value(ty);
                self.emit(Inst::Pack(dest, ids));
                Ok((dest, ty))
            }
            Expr::Struct(name, fields) => {
                let ty = *self.types.names.get(name).ok_or("unknown struct")?;
                let Type::Aggregate(id) = ty else {
                    return Err("expected struct".into());
                };
                let names = self
                    .types
                    .fields
                    .get(&id)
                    .ok_or("unknown struct fields")?
                    .clone();
                let expected = self.types.shapes[id as usize].fields();
                let mut ids = vec![None; names.len()];
                for (name, expr) in fields {
                    let index = names
                        .iter()
                        .position(|n| n == name)
                        .ok_or_else(|| format!("unknown field '{name}'"))?;
                    if ids[index].is_some() {
                        return Err(format!("duplicate field '{name}'"));
                    }
                    let (v, ty) = self.expr(expr)?;
                    if ty != expected[index] {
                        return Err(format!("wrong type for field '{name}'"));
                    }
                    ids[index] = Some(v);
                }
                let ids = ids
                    .into_iter()
                    .collect::<Option<Vec<_>>>()
                    .ok_or("missing struct field")?;
                let dest = self.value(ty);
                self.emit(Inst::Pack(dest, ids));
                Ok((dest, ty))
            }
            Expr::Field(base, field) => {
                if let Expr::Name(name) = base.as_ref()
                    && let Some(Type::Enum(id)) = self.types.names.get(name).copied()
                {
                    let tag = self.types.variants[id as usize]
                        .iter()
                        .position(|v| v == field)
                        .ok_or_else(|| format!("unknown variant '{field}'"))?;
                    let dest = self.value(Type::Enum(id));
                    self.emit(Inst::Const(dest, Value::Enum(id, tag as i32)));
                    return Ok((dest, Type::Enum(id)));
                }
                let (base, ty) = self.expr(base)?;
                let Type::Aggregate(id) = ty else {
                    return Err("field access requires a struct".into());
                };
                let names = self
                    .types
                    .fields
                    .get(&id)
                    .ok_or("field access requires a struct")?;
                let index = names
                    .iter()
                    .position(|n| n == field)
                    .ok_or_else(|| format!("unknown field '{field}'"))?;
                let ty = self.types.shapes[id as usize].fields()[index];
                let dest = self.value(ty);
                self.emit(Inst::Field(dest, base, index));
                Ok((dest, ty))
            }
            Expr::Index(base, index) => {
                let (base, ty) = self.expr(base)?;
                let Type::Aggregate(id) = ty else {
                    return Err("index requires an array".into());
                };
                let Shape::Array(ty, _) = self.types.shapes[id as usize] else {
                    return Err("index requires an array".into());
                };
                let (index, it) = self.expr(index)?;
                if it != Type::I32 {
                    return Err("array index must be i32".into());
                }
                let dest = self.value(ty);
                self.emit(Inst::Index(dest, base, index));
                Ok((dest, ty))
            }
            Expr::Name(name) => {
                let (l, _) = self.local(name)?;
                let ty = self.f.locals[l];
                let id = self.value(ty);
                self.emit(Inst::Load(id, l));
                Ok((id, ty))
            }
            Expr::Bin(op @ (Op::And | Op::Or), a, b) => {
                let (left, ty) = self.expr(a)?;
                if ty != Type::Bool {
                    return Err("logical operand must be bool".into());
                }
                let local = self.f.locals.len();
                self.f.locals.push(Type::Bool);
                let (rhs, skip, join) = (self.block(), self.block(), self.block());
                self.end(if *op == Op::And {
                    Exit::Branch(left, rhs, skip)
                } else {
                    Exit::Branch(left, skip, rhs)
                });
                self.current = skip;
                let v = self.value(Type::Bool);
                self.emit(Inst::Const(v, Value::Bool(*op == Op::Or)));
                self.emit(Inst::Store(local, v));
                self.end(Exit::Jump(join));
                self.current = rhs;
                let (v, ty) = self.expr(b)?;
                if ty != Type::Bool {
                    return Err("logical operand must be bool".into());
                }
                self.emit(Inst::Store(local, v));
                self.end(Exit::Jump(join));
                self.current = join;
                let dest = self.value(Type::Bool);
                self.emit(Inst::Load(dest, local));
                Ok((dest, Type::Bool))
            }
            Expr::Bin(op, a, b) => {
                let (a, at) = self.expr(a)?;
                let (b, bt) = self.expr(b)?;
                let ty = op
                    .result(at, bt)
                    .ok_or_else(|| format!("invalid operands for {op:?}: {at:?}, {bt:?}"))?;
                let id = self.value(ty);
                self.emit(Inst::Binary(id, *op, a, b));
                Ok((id, ty))
            }
            Expr::Call(name, args) => {
                let target = if let Some((module, _)) = name.split_once('.') {
                    if !self
                        .imports
                        .iter()
                        .any(|i| i == module || i.strip_prefix("std.") == Some(module))
                    {
                        return Err(format!("module '{module}' is not imported"));
                    }
                    name.clone()
                } else {
                    format!("{}{name}", self.prefix)
                };
                let sig = self
                    .sigs
                    .get(&target)
                    .ok_or_else(|| format!("unknown function '{name}'"))?
                    .clone();
                if args.len() != sig.params.len() {
                    return Err(format!("wrong argument count for '{name}'"));
                }
                let mut ids = Vec::new();
                for (arg, expected) in args.iter().zip(sig.params) {
                    let (id, ty) = self.expr(arg)?;
                    if ty != expected {
                        return Err(format!("wrong argument type for '{name}'"));
                    }
                    ids.push(id);
                }
                let dest = if sig.result == Type::Void {
                    None
                } else {
                    Some(self.value(sig.result))
                };
                self.emit(Inst::Call(dest, target, ids));
                Ok((dest.unwrap_or(usize::MAX), sig.result))
            }
        }
    }
    pub(super) fn body(&mut self, stmts: &[Stmt]) -> Result<(), String> {
        self.scopes.push(HashMap::new());
        for stmt in stmts {
            if self.blocks[self.current].exit.is_some() {
                return Err("unreachable statement".into());
            }
            match stmt {
                Stmt::Let(name, annotation, mutable, expr) => {
                    let (v, ty) = self.expr(expr)?;
                    if ty == Type::Void || annotation.is_some_and(|a| a != ty) {
                        return Err(format!("invalid type for '{name}'"));
                    }
                    let l = self.f.locals.len();
                    if self
                        .scopes
                        .last_mut()
                        .unwrap()
                        .insert(name.clone(), (l, *mutable))
                        .is_some()
                    {
                        return Err(format!("duplicate local '{name}'"));
                    }
                    self.f.locals.push(ty);
                    self.emit(Inst::Store(l, v));
                }
                Stmt::Set(name, expr) => {
                    let (l, mutable) = self.local(name)?;
                    if !mutable {
                        return Err(format!("cannot assign to immutable '{name}'"));
                    }
                    let (v, ty) = self.expr(expr)?;
                    if self.f.locals[l] != ty {
                        return Err(format!("type mismatch for '{name}'"));
                    }
                    self.emit(Inst::Store(l, v));
                }
                Stmt::Ret(expr) => {
                    let (v, ty) = match expr {
                        Some(e) => {
                            let (v, ty) = self.expr(e)?;
                            if ty == Type::Void {
                                return Err("cannot return a void expression".into());
                            }
                            (Some(v), ty)
                        }
                        None => (None, Type::Void),
                    };
                    if ty != self.f.sig.result {
                        return Err("return type mismatch".into());
                    }
                    self.end(Exit::Return(v));
                }
                Stmt::Expr(e) => {
                    self.expr(e)?;
                }
                Stmt::If(cond, yes, no) => {
                    let (v, ty) = self.expr(cond)?;
                    if ty != Type::Bool {
                        return Err("condition must be bool".into());
                    }
                    let (a, b) = (self.block(), self.block());
                    self.end(Exit::Branch(v, a, b));
                    self.current = a;
                    self.body(yes)?;
                    let a_end = self.current;
                    let a_open = self.blocks[a_end].exit.is_none();
                    self.current = b;
                    self.body(no)?;
                    let b_end = self.current;
                    let b_open = self.blocks[b_end].exit.is_none();
                    if a_open || b_open {
                        let join = self.block();
                        if a_open {
                            self.blocks[a_end].exit = Some(Exit::Jump(join));
                        }
                        if b_open {
                            self.blocks[b_end].exit = Some(Exit::Jump(join));
                        }
                        self.current = join;
                    }
                }
                Stmt::Block(body) => self.body(body)?,
                Stmt::Break | Stmt::Continue => {
                    let (test, done) = self
                        .loops
                        .last()
                        .copied()
                        .ok_or("loop control outside loop")?;
                    self.end(Exit::Jump(if matches!(stmt, Stmt::Break) {
                        done
                    } else {
                        test
                    }));
                }
                Stmt::While(cond, body) => {
                    let (test, loop_body, done) = (self.block(), self.block(), self.block());
                    self.end(Exit::Jump(test));
                    self.current = test;
                    let (v, ty) = self.expr(cond)?;
                    if ty != Type::Bool {
                        return Err("condition must be bool".into());
                    }
                    self.end(Exit::Branch(v, loop_body, done));
                    self.current = loop_body;
                    self.loops.push((test, done));
                    self.body(body)?;
                    self.loops.pop();
                    if self.blocks[self.current].exit.is_none() {
                        self.end(Exit::Jump(test));
                    }
                    self.current = done;
                }
            }
        }
        self.scopes.pop();
        Ok(())
    }
}
