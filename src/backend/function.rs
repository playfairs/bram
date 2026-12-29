use super::abi::{clty, signature, string_equal};
use atom_air::{Exit, Function, Inst, Module, Op, Type, Value};
use cranelift_codegen::ir::{self, InstBuilder, MemFlags};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext, Variable};
use cranelift_module::{DataId, FuncId, Linkage, Module as ClModule};
use cranelift_object::ObjectModule;
use std::collections::HashMap;

pub(super) fn emit(
    obj: &mut ObjectModule,
    module: &Module,
    f: &Function,
    ptr: ir::Type,
    funcs: &HashMap<String, FuncId>,
    runtime: &HashMap<String, FuncId>,
    strings: &HashMap<String, DataId>,
) -> Result<(), String> {
    let mut ctx = obj.make_context();
    ctx.func.signature = signature(obj, &f.sig, ptr);
    let mut fbctx = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut ctx.func, &mut fbctx);
    let blocks: Vec<_> = f.blocks.iter().map(|_| b.create_block()).collect();
    b.append_block_params_for_function_params(blocks[0]);
    let locals: Vec<_> = f
        .locals
        .iter()
        .enumerate()
        .map(|(i, ty)| {
            let v = Variable::from_u32(i as u32);
            b.declare_var(v, clty(*ty, ptr));
            v
        })
        .collect();
    let mut values = vec![None; f.values.len()];
    for (index, block) in f.blocks.iter().enumerate() {
        b.switch_to_block(blocks[index]);
        if index == 0 {
            let params = b.block_params(blocks[0]).to_vec();
            for (i, v) in params.into_iter().enumerate() {
                b.def_var(locals[i], v);
            }
        }
        for inst in &block.code {
            match inst {
                Inst::Const(d, v) => {
                    values[*d] = Some(match v {
                        Value::Int(n) => b.ins().iconst(ir::types::I32, *n as i64),
                        Value::Bool(n) => b.ins().iconst(ir::types::I32, i64::from(*n)),
                        Value::Enum(_, n) => b.ins().iconst(ir::types::I32, *n as i64),
                        Value::Aggregate(_, _) => {
                            return Err("aggregate constant is invalid".into());
                        }
                        Value::Str(s) => {
                            let id = obj.declare_data_in_func(strings[s], b.func);
                            b.ins().symbol_value(ptr, id)
                        }
                    });
                }
                Inst::Load(d, l) => values[*d] = Some(b.use_var(locals[*l])),
                Inst::Store(l, v) => b.def_var(locals[*l], values[*v].unwrap()),
                Inst::Binary(d, op, a, c) => {
                    let is_string = f.values[*a] == Type::Str;
                    let (a, c) = (values[*a].unwrap(), values[*c].unwrap());
                    use cranelift_codegen::ir::condcodes::IntCC;
                    if is_string && matches!(op, Op::Eq | Op::Ne) {
                        let equal = string_equal(&mut b, obj, runtime["atom_std_equal"], ptr, a, c);
                        values[*d] = Some(if *op == Op::Eq {
                            equal
                        } else {
                            b.ins().bxor_imm(equal, 1)
                        });
                        continue;
                    }
                    values[*d] = Some(match op {
                        Op::Add => b.ins().iadd(a, c),
                        Op::Sub => b.ins().isub(a, c),
                        Op::Mul => b.ins().imul(a, c),
                        Op::Div | Op::Rem => {
                            let name = if *op == Op::Div { "atr_div" } else { "atr_rem" };
                            let mut sig = obj.make_signature();
                            sig.params.extend([
                                ir::AbiParam::new(ir::types::I32),
                                ir::AbiParam::new(ir::types::I32),
                            ]);
                            sig.returns.push(ir::AbiParam::new(ir::types::I32));
                            let id = obj
                                .declare_function(name, Linkage::Import, &sig)
                                .map_err(|e| e.to_string())?;
                            let r = obj.declare_func_in_func(id, b.func);
                            let call = b.ins().call(r, &[a, c]);
                            b.inst_results(call)[0]
                        }
                        Op::And => b.ins().band(a, c),
                        Op::Or => b.ins().bor(a, c),
                        _ => {
                            let cc = match op {
                                Op::Eq => IntCC::Equal,
                                Op::Ne => IntCC::NotEqual,
                                Op::Lt => IntCC::SignedLessThan,
                                Op::Le => IntCC::SignedLessThanOrEqual,
                                Op::Gt => IntCC::SignedGreaterThan,
                                Op::Ge => IntCC::SignedGreaterThanOrEqual,
                                _ => unreachable!(),
                            };
                            let cmp = b.ins().icmp(cc, a, c);
                            b.ins().uextend(ir::types::I32, cmp)
                        }
                    });
                }
                Inst::Pack(d, args) => {
                    let size = b.ins().iconst(ptr, args.len() as i64);
                    let alloc = obj.declare_func_in_func(runtime["atr_value_alloc"], b.func);
                    let call = b.ins().call(alloc, &[size]);
                    let base = b.inst_results(call)[0];
                    for (i, v) in args.iter().enumerate() {
                        b.ins().store(
                            MemFlags::trusted(),
                            values[*v].unwrap(),
                            base,
                            (i * 8) as i32,
                        );
                    }
                    values[*d] = Some(base);
                }
                Inst::Field(d, base, index) => {
                    values[*d] = Some(b.ins().load(
                        clty(f.values[*d], ptr),
                        MemFlags::trusted(),
                        values[*base].unwrap(),
                        (index * 8) as i32,
                    ));
                }
                Inst::Index(d, base, index) => {
                    let Type::Aggregate(id) = f.values[*base] else {
                        return Err("invalid array".into());
                    };
                    let atom_air::Shape::Array(_, len) = module.shapes[id as usize] else {
                        return Err("invalid array".into());
                    };
                    let len = b.ins().iconst(ptr, len as i64);
                    let check = obj.declare_func_in_func(runtime["atr_index"], b.func);
                    let call = b.ins().call(check, &[values[*index].unwrap(), len]);
                    let idx = b.inst_results(call)[0];
                    let offset = b.ins().ishl_imm(idx, 3);
                    let addr = b.ins().iadd(values[*base].unwrap(), offset);
                    values[*d] =
                        Some(
                            b.ins()
                                .load(clty(f.values[*d], ptr), MemFlags::trusted(), addr, 0),
                        );
                }
                Inst::Call(d, name, args) => {
                    let mut args: Vec<_> = args.iter().map(|v| values[*v].unwrap()).collect();
                    if name == "strings.length" {
                        let len = b.ins().load(ptr, MemFlags::trusted(), args[0], 0);
                        values[d.unwrap()] = Some(b.ins().ireduce(ir::types::I32, len));
                        continue;
                    }
                    if name == "strings.equal" {
                        values[d.unwrap()] = Some(string_equal(
                            &mut b,
                            obj,
                            runtime["atom_std_equal"],
                            ptr,
                            args[0],
                            args[1],
                        ));
                        continue;
                    }
                    let id = if let Some(id) = funcs.get(name) {
                        *id
                    } else {
                        let key = match name.as_str() {
                            "io.print" | "io.println" => {
                                let header = args[0];
                                let len = b.ins().load(ptr, MemFlags::trusted(), header, 0);
                                let data = b.ins().iadd_imm(header, 8);
                                let newline = b
                                    .ins()
                                    .iconst(ir::types::I32, i64::from(name == "io.println"));
                                args = vec![data, len, newline];
                                "atom_std_print"
                            }
                            "math.min" => "atom_std_min",
                            "math.max" => "atom_std_max",
                            "math.abs" => "atom_std_abs",
                            "args.count" => "atom_std_arg_count",
                            "args.get" => "atom_std_arg_get",
                            "process.run" => {
                                let executable = args[0];
                                let executable_len =
                                    b.ins().load(ptr, MemFlags::trusted(), executable, 0);
                                let executable_data = b.ins().iadd_imm(executable, 8);
                                let argument = args[1];
                                let argument_len =
                                    b.ins().load(ptr, MemFlags::trusted(), argument, 0);
                                let argument_data = b.ins().iadd_imm(argument, 8);
                                let extra = args[2];
                                let extra_len = b.ins().load(ptr, MemFlags::trusted(), extra, 0);
                                let extra_data = b.ins().iadd_imm(extra, 8);
                                args = vec![
                                    executable_data,
                                    executable_len,
                                    argument_data,
                                    argument_len,
                                    extra_data,
                                    extra_len,
                                ];
                                "atom_std_process_run"
                            }
                            "process.shell" => {
                                let command = args[0];
                                let command_len =
                                    b.ins().load(ptr, MemFlags::trusted(), command, 0);
                                let command_data = b.ins().iadd_imm(command, 8);
                                let argument = args[1];
                                let argument_len =
                                    b.ins().load(ptr, MemFlags::trusted(), argument, 0);
                                let argument_data = b.ins().iadd_imm(argument, 8);
                                args = vec![command_data, command_len, argument_data, argument_len];
                                "atom_std_process_shell"
                            }
                            _ => return Err(format!("unsupported import {name}")),
                        };
                        runtime[key]
                    };
                    let r = obj.declare_func_in_func(id, b.func);
                    let call = b.ins().call(r, &args);
                    if let Some(d) = d {
                        values[*d] = Some(b.inst_results(call)[0]);
                    }
                }
            }
        }
        match block.exit {
            Exit::Return(Some(v)) => {
                b.ins().return_(&[values[v].unwrap()]);
            }
            Exit::Return(None) => {
                b.ins().return_(&[]);
            }
            Exit::Jump(t) => {
                b.ins().jump(blocks[t], &[]);
            }
            Exit::Branch(v, a, c) => {
                b.ins()
                    .brif(values[v].unwrap(), blocks[a], &[], blocks[c], &[]);
            }
        }
    }
    b.seal_all_blocks();
    b.finalize();
    obj.define_function(funcs[&f.name], &mut ctx)
        .map_err(|e| e.to_string())?;
    Ok(())
}
