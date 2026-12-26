use super::{bytecode::Step, imports::imported};
use atom_air::{Inst, Module, Value};

struct Frame {
    function: usize,
    pc: usize,
    locals: Vec<Option<Value>>,
    values: Vec<Option<Value>>,
    dest: Option<usize>,
}

impl Frame {
    fn new(module: &Module, function: usize, args: Vec<Value>, dest: Option<usize>) -> Self {
        let f = &module.functions[function];
        let mut locals = vec![None; f.locals.len()];
        for (i, arg) in args.into_iter().enumerate() {
            locals[i] = Some(arg);
        }
        Self {
            function,
            pc: 0,
            locals,
            values: vec![None; f.values.len()],
            dest,
        }
    }
}

pub(super) fn execute(
    module: &Module,
    code: &[Vec<Step>],
    index: usize,
    args: Vec<Value>,
    program_args: &[String],
) -> Result<Option<Value>, String> {
    let mut stack = vec![Frame::new(module, index, args, None)];
    loop {
        let frame = stack.last_mut().ok_or("empty call stack")?;
        let f = &module.functions[frame.function];
        let step = &code[frame.function][frame.pc];
        frame.pc += 1;
        match step {
            Step::Inst(inst) => match inst {
                Inst::Const(d, v) => frame.values[*d] = Some(v.clone()),
                Inst::Load(d, l) => {
                    frame.values[*d] = Some(frame.locals[*l].clone().ok_or("uninitialized local")?)
                }
                Inst::Store(l, v) => frame.locals[*l] = frame.values[*v].clone(),
                Inst::Binary(d, op, a, b) => {
                    frame.values[*d] = Some(op.eval(
                        frame.values[*a].as_ref().ok_or("undefined value")?,
                        frame.values[*b].as_ref().ok_or("undefined value")?,
                    )?);
                }
                Inst::Pack(d, ids) => {
                    let fields = ids
                        .iter()
                        .map(|i| frame.values[*i].clone().ok_or("undefined value"))
                        .collect::<Result<Vec<_>, _>>()?;
                    frame.values[*d] = Some(Value::Aggregate(f.values[*d], fields));
                }
                Inst::Field(d, base, index) => {
                    let Some(Value::Aggregate(_, fields)) = &frame.values[*base] else {
                        return Err("invalid aggregate".into());
                    };
                    frame.values[*d] = fields.get(*index).cloned();
                }
                Inst::Index(d, base, index) => {
                    let Some(Value::Int(index)) = frame.values[*index] else {
                        return Err("invalid index".into());
                    };
                    let Some(Value::Aggregate(_, fields)) = &frame.values[*base] else {
                        return Err("invalid array".into());
                    };
                    if index < 0 || index as usize >= fields.len() {
                        return Err("index out of bounds".into());
                    }
                    frame.values[*d] = fields.get(index as usize).cloned();
                }
                Inst::Call(d, name, ids) => {
                    let args = ids
                        .iter()
                        .map(|i| frame.values[*i].clone().ok_or("undefined argument"))
                        .collect::<Result<Vec<_>, _>>()?;
                    if let Some(callee) = module.functions.iter().position(|f| f.name == *name) {
                        stack.push(Frame::new(module, callee, args, *d));
                    } else {
                        let result = imported(name, &args, program_args)?;
                        if let Some(d) = d {
                            frame.values[*d] = Some(result);
                        }
                    }
                }
            },
            Step::Return(v) => {
                let result = v.and_then(|v| frame.values[v].clone());
                let dest = frame.dest;
                stack.pop();
                if let Some(caller) = stack.last_mut() {
                    if let Some(d) = dest {
                        caller.values[d] = result;
                    }
                } else {
                    return Ok(result);
                }
            }
            Step::Jump(t) => frame.pc = *t,
            Step::Branch(v, a, b) => {
                frame.pc = match frame.values[*v] {
                    Some(Value::Bool(true)) => *a,
                    Some(Value::Bool(false)) => *b,
                    _ => return Err("invalid branch condition".into()),
                };
            }
        }
    }
}
