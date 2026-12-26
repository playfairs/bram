use atom_air::{Exit, Function, Inst};

#[derive(Clone, Debug)]
pub(super) enum Step {
    Inst(Inst),
    Return(Option<usize>),
    Jump(usize),
    Branch(usize, usize, usize),
}

pub(super) fn bytecode(f: &Function) -> Vec<Step> {
    let mut offsets = Vec::new();
    let mut offset = 0;
    for block in &f.blocks {
        offsets.push(offset);
        offset += block.code.len() + 1;
    }
    let mut code = Vec::with_capacity(offset);
    for block in &f.blocks {
        code.extend(block.code.iter().cloned().map(Step::Inst));
        code.push(match block.exit {
            Exit::Return(v) => Step::Return(v),
            Exit::Jump(t) => Step::Jump(offsets[t]),
            Exit::Branch(v, a, b) => Step::Branch(v, offsets[a], offsets[b]),
        });
    }
    code
}
