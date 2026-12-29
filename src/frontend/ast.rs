use atom_air::{Op, Type, Value};

#[derive(Clone)]
pub(super) enum Expr {
    Lit(Value),
    Name(String),
    Call(String, Vec<Expr>),
    Bin(Op, Box<Expr>, Box<Expr>),
    Array(Vec<Expr>),
    Struct(String, Vec<(String, Expr)>),
    Field(Box<Expr>, String),
    Index(Box<Expr>, Box<Expr>),
}

pub(super) enum Stmt {
    Let(String, Option<Type>, bool, Expr),
    Set(String, Expr),
    Ret(Option<Expr>),
    If(Expr, Vec<Stmt>, Vec<Stmt>),
    While(Expr, Vec<Stmt>),
    Break,
    Continue,
    Block(Vec<Stmt>),
    Expr(Expr),
}

pub(super) struct Decl {
    pub(super) name: String,
    pub(super) line: usize,
    pub(super) col: usize,
    pub(super) params: Vec<(String, Type)>,
    pub(super) result: Type,
    pub(super) body: Option<Vec<Stmt>>,
}
