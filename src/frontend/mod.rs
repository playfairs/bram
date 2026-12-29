mod ast;
mod lexer;
mod lower;
mod parser;
mod types;

use atom_air::{Block, Exit, Function, Module, Signature, Type};
use lexer::lex;
use lower::Lower;
use parser::Parser;
use std::collections::HashMap;
use types::Types;

pub fn compile(sources: &[(String, String)]) -> Result<Module, String> {
    let mut decls = Vec::new();
    let mut imports = HashMap::new();
    let mut modules = Vec::new();
    let mut types = Types::default();
    let mut tokens = Vec::new();
    for (path, src) in sources {
        let t = lex(src).map_err(|e| format!("{path}:{e}"))?;
        types.declare(&t).map_err(|e| format!("{path}: {e}"))?;
        tokens.push(t);
    }
    for (index, ((path, _), tokens)) in sources.iter().zip(tokens).enumerate() {
        let stem = std::path::Path::new(path)
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or("invalid module path")?;
        let prefix = if index == 0 {
            String::new()
        } else {
            format!("{stem}.")
        };
        if modules.iter().any(|m| m == stem) {
            return Err(format!("duplicate module '{stem}'"));
        }
        modules.push(stem.to_owned());
        let (uses, funcs) = Parser {
            tokens,
            pos: 0,
            types: &mut types,
        }
        .parse()
        .map_err(|e| format!("{path}:{e}"))?;
        decls.push((path.clone(), prefix, uses, funcs));
    }
    for (path, _, uses, _) in &decls {
        for name in uses {
            match name.as_str() {
                "std.args" => {
                    imports.insert(
                        "args.count".into(),
                        Signature {
                            params: vec![],
                            result: Type::I32,
                        },
                    );
                    imports.insert(
                        "args.get".into(),
                        Signature {
                            params: vec![Type::I32],
                            result: Type::Str,
                        },
                    );
                }
                "std.process" => {
                    imports.insert(
                        "process.run".into(),
                        Signature {
                            params: vec![Type::Str, Type::Str, Type::Str],
                            result: Type::I32,
                        },
                    );
                    imports.insert(
                        "process.shell".into(),
                        Signature {
                            params: vec![Type::Str, Type::Str],
                            result: Type::I32,
                        },
                    );
                }
                "std.io" => {
                    for n in ["io.print", "io.println"] {
                        imports.insert(
                            n.into(),
                            Signature {
                                params: vec![Type::Str],
                                result: Type::I32,
                            },
                        );
                    }
                }
                "std.math" => {
                    for n in ["math.min", "math.max", "math.abs"] {
                        imports.insert(
                            n.into(),
                            Signature {
                                params: vec![Type::I32; if n == "math.abs" { 1 } else { 2 }],
                                result: Type::I32,
                            },
                        );
                    }
                }
                "std.strings" => {
                    imports.insert(
                        "strings.length".into(),
                        Signature {
                            params: vec![Type::Str],
                            result: Type::I32,
                        },
                    );
                    imports.insert(
                        "strings.equal".into(),
                        Signature {
                            params: vec![Type::Str, Type::Str],
                            result: Type::Bool,
                        },
                    );
                }
                _ if modules.iter().skip(1).any(|m| m == name) => {}
                _ => return Err(format!("{path}: unknown import '{name}'")),
            }
        }
    }
    let mut sigs = imports.clone();
    for (path, prefix, _, funcs) in &decls {
        for d in funcs {
            if d.body.is_none() {
                let stem = std::path::Path::new(path)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or(prefix.trim_end_matches('.'));
                imports.insert(
                    format!("{stem}.{}", d.name),
                    Signature {
                        params: d.params.iter().map(|p| p.1).collect(),
                        result: d.result,
                    },
                );
                continue;
            }
            let name = format!("{prefix}{}", d.name);
            if sigs
                .insert(
                    name.clone(),
                    Signature {
                        params: d.params.iter().map(|p| p.1).collect(),
                        result: d.result,
                    },
                )
                .is_some()
            {
                return Err(format!("duplicate function '{name}'"));
            }
        }
    }
    let mut functions = Vec::new();
    for (path, prefix, uses, funcs) in &decls {
        for d in funcs {
            let Some(body) = &d.body else {
                continue;
            };
            let mut lower = || -> Result<Function, String> {
                let mut l = Lower::new(d, &sigs, prefix, uses, &mut types)?;
                l.body(body)?;
                if l.blocks[l.current].exit.is_none() {
                    if d.result != Type::Void {
                        return Err("missing return".into());
                    }
                    l.end(Exit::Return(None));
                }
                l.f.blocks = l
                    .blocks
                    .into_iter()
                    .map(|b| Block {
                        code: b.code,
                        exit: b.exit.unwrap(),
                    })
                    .collect();
                Ok(l.f)
            };
            functions.push(
                lower().map_err(|e| format!("{path}:{}:{}: {}: {e}", d.line, d.col, d.name))?,
            );
        }
    }
    let module = Module {
        functions,
        imports,
        shapes: types.shapes,
        enums: types.variants.iter().map(Vec::len).collect(),
    };
    atom_air::verify(&module)?;
    Ok(module)
}

pub fn dependencies(src: &str) -> Result<Vec<String>, String> {
    let tokens = lex(src)?;
    let mut imports = Vec::new();
    let mut depth = 0usize;
    let mut i = 0;
    while i < tokens.len() {
        match tokens[i].text.as_str() {
            "{" => depth += 1,
            "}" => depth = depth.saturating_sub(1),
            "import" if depth == 0 => {
                let name = tokens.get(i + 1).ok_or("missing import name")?.text.clone();
                if tokens.get(i + 2).is_some_and(|t| t.text == ".") {
                    let part = tokens.get(i + 3).ok_or("missing import name")?.text.clone();
                    if name != "std" {
                        imports.push(format!("{name}.{part}"));
                    }
                } else {
                    imports.push(name);
                }
            }
            _ => {}
        }
        i += 1;
    }
    Ok(imports)
}

#[cfg(test)]
mod tests {
    use super::ast::{Expr, Stmt};
    use super::*;
    use atom_air::Op;

    #[test]
    fn lexes_positions_and_literals() {
        let tokens = lex("let x = 0x2a;\ntrue").unwrap();
        assert_eq!(tokens[3].text, "0x2a");
        assert_eq!((tokens[5].line, tokens[5].col), (2, 1));
        assert_eq!(lexer::integer("0b101").unwrap().unwrap(), 5);
        assert!(lex("\"unfinished").is_err());
    }

    #[test]
    fn parses_function_and_precedence() {
        let tokens = lex("fn main() -> i32 { return 2 + 3 * 4; }").unwrap();
        let (_, funcs) = Parser {
            tokens,
            pos: 0,
            types: &mut Types::default(),
        }
        .parse()
        .unwrap();
        let Some(body) = &funcs[0].body else {
            panic!()
        };
        let Stmt::Ret(Some(Expr::Bin(Op::Add, _, rhs))) = &body[0] else {
            panic!()
        };
        assert!(matches!(rhs.as_ref(), Expr::Bin(Op::Mul, _, _)));
    }

    #[test]
    fn parses_external_declaration() {
        let tokens = lex("pub fn run(executable: str, argument: str) -> i32;").unwrap();
        let (_, funcs) = Parser {
            tokens,
            pos: 0,
            types: &mut Types::default(),
        }
        .parse()
        .unwrap();
        assert_eq!(funcs.len(), 1);
        assert_eq!(funcs[0].name, "run");
        assert!(funcs[0].body.is_none());
    }

    #[test]
    fn compiles_external_declaration_as_import() {
        let module = compile(&[(
            "process.atom".into(),
            "pub fn run(executable: str, argument: str, extra: str) -> i32;".into(),
        )])
        .unwrap();
        let signature = module.imports.get("process.run").unwrap();
        assert_eq!(signature.params, vec![Type::Str, Type::Str, Type::Str]);
        assert_eq!(signature.result, Type::I32);
    }
}
