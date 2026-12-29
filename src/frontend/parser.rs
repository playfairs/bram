use super::{
    ast::{Decl, Expr, Stmt},
    lexer::{Token, integer},
    types::Types,
};
use atom_air::{Op, Shape, Type, Value};

pub(super) struct Parser<'a> {
    pub(super) tokens: Vec<Token>,
    pub(super) pos: usize,
    pub(super) types: &'a mut Types,
}

impl Parser<'_> {
    fn peek(&self) -> &str {
        &self.tokens[self.pos].text
    }
    fn error(&self, msg: &str) -> String {
        let t = &self.tokens[self.pos];
        format!("{}:{}: {msg}", t.line, t.col)
    }
    fn eat(&mut self, s: &str) -> bool {
        if self.peek() == s {
            self.pos += 1;
            true
        } else {
            false
        }
    }
    fn need(&mut self, s: &str) -> Result<(), String> {
        if self.eat(s) {
            Ok(())
        } else {
            Err(self.error(&format!("expected '{s}'")))
        }
    }
    fn name(&mut self) -> Result<String, String> {
        if self
            .peek()
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        {
            let s = self.peek().to_owned();
            self.pos += 1;
            Ok(s)
        } else {
            Err(self.error("expected identifier"))
        }
    }
    fn ty(&mut self) -> Result<Type, String> {
        if self.eat("[") {
            let ty = self.ty()?;
            if ty == Type::Void {
                return Err(self.error("array element cannot be void"));
            }
            self.need(";")?;
            let len = self
                .peek()
                .parse::<usize>()
                .map_err(|_| self.error("expected array length"))?;
            if !(1..=4096).contains(&len) {
                return Err(self.error("array length must be between 1 and 4096"));
            }
            self.pos += 1;
            self.need("]")?;
            return Ok(self.types.array(ty, len));
        }
        let ty = match self.peek() {
            "i32" => Type::I32,
            "bool" => Type::Bool,
            "str" | "string" => Type::Str,
            "void" => Type::Void,
            name => *self
                .types
                .names
                .get(name)
                .ok_or_else(|| self.error("unsupported type"))?,
        };
        self.pos += 1;
        Ok(ty)
    }

    fn block(&mut self) -> Result<Vec<Stmt>, String> {
        self.need("{")?;
        let mut body = Vec::new();
        while !self.eat("}") {
            if self.peek().is_empty() {
                return Err(self.error("unterminated block"));
            }
            body.push(self.stmt()?);
        }
        Ok(body)
    }
    fn stmt(&mut self) -> Result<Stmt, String> {
        if self.peek() == "{" {
            Ok(Stmt::Block(self.block()?))
        } else if self.eat("let") {
            let mutable = self.eat("mut");
            let name = self.name()?;
            let ty = if self.eat(":") {
                Some(self.ty()?)
            } else {
                None
            };
            self.need("=")?;
            let value = self.expr(0)?;
            self.need(";")?;
            Ok(Stmt::Let(name, ty, mutable, value))
        } else if self.eat("return") {
            let value = if self.peek() == ";" {
                None
            } else {
                Some(self.expr(0)?)
            };
            self.need(";")?;
            Ok(Stmt::Ret(value))
        } else if self.eat("if") {
            let cond = self.expr(0)?;
            let yes = self.block()?;
            let no = if self.eat("else") {
                self.block()?
            } else {
                Vec::new()
            };
            Ok(Stmt::If(cond, yes, no))
        } else if self.eat("while") {
            let cond = self.expr(0)?;
            Ok(Stmt::While(cond, self.block()?))
        } else if self.eat("loop") {
            Ok(Stmt::While(Expr::Lit(Value::Bool(true)), self.block()?))
        } else if self.eat("break") {
            self.need(";")?;
            Ok(Stmt::Break)
        } else if self.eat("continue") {
            self.need(";")?;
            Ok(Stmt::Continue)
        } else {
            let expr = self.expr(0)?;
            if matches!(self.peek(), "=" | "+=" | "-=" | "*=" | "/=") {
                let op = self.peek().to_owned();
                self.pos += 1;
                let name = match expr {
                    Expr::Name(n) => n,
                    _ => return Err(self.error("expected local name")),
                };
                let mut value = self.expr(0)?;
                if op != "=" {
                    value = Expr::Bin(
                        match op.as_str() {
                            "+=" => Op::Add,
                            "-=" => Op::Sub,
                            "*=" => Op::Mul,
                            _ => Op::Div,
                        },
                        Box::new(Expr::Name(name.clone())),
                        Box::new(value),
                    );
                }
                self.need(";")?;
                Ok(Stmt::Set(name, value))
            } else {
                self.need(";")?;
                Ok(Stmt::Expr(expr))
            }
        }
    }
    fn expr(&mut self, min: u8) -> Result<Expr, String> {
        let mut lhs = if self.eat("(") {
            let e = self.expr(0)?;
            self.need(")")?;
            e
        } else if self.eat("!") {
            Expr::Bin(
                Op::Eq,
                Box::new(self.expr(7)?),
                Box::new(Expr::Lit(Value::Bool(false))),
            )
        } else if self.eat("-") {
            Expr::Bin(
                Op::Sub,
                Box::new(Expr::Lit(Value::Int(0))),
                Box::new(self.expr(7)?),
            )
        } else if self.peek().starts_with('"') {
            let s = self.peek()[1..].to_owned();
            self.pos += 1;
            Expr::Lit(Value::Str(s))
        } else if self.peek() == "true" || self.peek() == "false" {
            let b = self.peek() == "true";
            self.pos += 1;
            Expr::Lit(Value::Bool(b))
        } else if let Some(n) = integer(self.peek()) {
            let n = n.map_err(|_| self.error("integer literal out of range"))?;
            self.pos += 1;
            Expr::Lit(Value::Int(n))
        } else if self.eat("[") {
            let mut items = Vec::new();
            if !self.eat("]") {
                loop {
                    items.push(self.expr(0)?);
                    if self.eat("]") {
                        break;
                    }
                    self.need(",")?;
                    if self.eat("]") {
                        break;
                    }
                }
            }
            Expr::Array(items)
        } else {
            let name = self.name()?;
            if matches!(self.types.names.get(&name), Some(Type::Aggregate(_))) && self.eat("{") {
                let mut fields = Vec::new();
                if !self.eat("}") {
                    loop {
                        let field = self.name()?;
                        self.need(":")?;
                        fields.push((field, self.expr(0)?));
                        if self.eat("}") {
                            break;
                        }
                        self.need(",")?;
                        if self.eat("}") {
                            break;
                        }
                    }
                }
                Expr::Struct(name, fields)
            } else {
                Expr::Name(name)
            }
        };
        loop {
            if self.eat(".") {
                lhs = Expr::Field(Box::new(lhs), self.name()?);
                continue;
            }
            if self.eat("[") {
                let index = self.expr(0)?;
                self.need("]")?;
                lhs = Expr::Index(Box::new(lhs), Box::new(index));
                continue;
            }
            if self.eat("(") {
                let name = match lhs {
                    Expr::Name(n) => n,
                    Expr::Field(base, field) => match *base {
                        Expr::Name(n) => format!("{n}.{field}"),
                        _ => return Err(self.error("expected function name")),
                    },
                    _ => return Err(self.error("expected function name")),
                };
                let mut args = Vec::new();
                if !self.eat(")") {
                    loop {
                        args.push(self.expr(0)?);
                        if self.eat(")") {
                            break;
                        }
                        self.need(",")?;
                    }
                }
                lhs = Expr::Call(name, args);
                continue;
            }
            let (prec, op) = match self.peek() {
                "||" => (1, Op::Or),
                "&&" => (2, Op::And),
                "==" => (3, Op::Eq),
                "!=" => (3, Op::Ne),
                "<" => (4, Op::Lt),
                "<=" => (4, Op::Le),
                ">" => (4, Op::Gt),
                ">=" => (4, Op::Ge),
                "+" => (5, Op::Add),
                "-" => (5, Op::Sub),
                "*" => (6, Op::Mul),
                "/" => (6, Op::Div),
                "%" => (6, Op::Rem),
                _ => break,
            };
            if prec < min {
                break;
            }
            self.pos += 1;
            let rhs = self.expr(prec + 1)?;
            lhs = Expr::Bin(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }
    pub(super) fn parse(&mut self) -> Result<(Vec<String>, Vec<Decl>), String> {
        let (mut imports, mut funcs) = (Vec::new(), Vec::new());
        while !self.peek().is_empty() {
            if self.eat("import") {
                let mut name = self.name()?;
                if self.eat(".") {
                    name.push('.');
                    name.push_str(&self.name()?);
                }
                self.need(";")?;
                imports.push(name);
                continue;
            }
            self.eat("pub");
            if self.eat("struct") {
                let name = self.name()?;
                let Some(Type::Aggregate(id)) = self.types.names.get(&name).copied() else {
                    return Err(self.error("unknown struct"));
                };
                self.need("{")?;
                let mut names = Vec::new();
                let mut fields = Vec::new();
                while !self.eat("}") {
                    let field = self.name()?;
                    if names.contains(&field) {
                        return Err(self.error("duplicate field"));
                    }
                    names.push(field);
                    self.need(":")?;
                    let ty = self.ty()?;
                    if ty == Type::Void {
                        return Err(self.error("field cannot be void"));
                    }
                    fields.push(ty);
                    if self.eat("}") {
                        break;
                    }
                    self.need(",")?;
                }
                if fields.is_empty() {
                    return Err(self.error("empty struct"));
                }
                self.types.shapes[id as usize] = Shape::Struct(fields);
                self.types.fields.insert(id, names);
                continue;
            }
            if self.eat("enum") {
                let name = self.name()?;
                let Some(Type::Enum(id)) = self.types.names.get(&name).copied() else {
                    return Err(self.error("unknown enum"));
                };
                self.need("{")?;
                let mut variants = Vec::new();
                while !self.eat("}") {
                    let variant = self.name()?;
                    if variants.contains(&variant) {
                        return Err(self.error("duplicate variant"));
                    }
                    variants.push(variant);
                    if self.eat("}") {
                        break;
                    }
                    self.need(",")?;
                }
                if variants.is_empty() {
                    return Err(self.error("empty enum"));
                }
                self.types.variants[id as usize] = variants;
                continue;
            }
            self.need("fn")?;
            let location = self.tokens[self.pos].clone();
            let name = self.name()?;
            self.need("(")?;
            let mut params = Vec::new();
            if !self.eat(")") {
                loop {
                    let n = self.name()?;
                    self.need(":")?;
                    params.push((n, self.ty()?));
                    if self.eat(")") {
                        break;
                    }
                    self.need(",")?;
                }
            }
            self.need("->")?;
            let result = self.ty()?;
            let body = if self.eat(";") {
                None
            } else {
                Some(self.block()?)
            };
            funcs.push(Decl {
                name,
                line: location.line,
                col: location.col,
                params,
                result,
                body,
            });
        }
        Ok((imports, funcs))
    }
}
