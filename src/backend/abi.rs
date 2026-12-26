use atom_air::Type;
use cranelift_codegen::ir::{self, InstBuilder, MemFlags};
use cranelift_frontend::FunctionBuilder;
use cranelift_module::Module as ClModule;
use cranelift_object::ObjectModule;

pub(super) fn clty(ty: Type, ptr: ir::Type) -> ir::Type {
    match ty {
        Type::I32 | Type::Bool | Type::Enum(_) => ir::types::I32,
        Type::Str | Type::Aggregate(_) => ptr,
        Type::Void => panic!("void has no value"),
    }
}

pub(super) fn signature(
    m: &ObjectModule,
    sig: &atom_air::Signature,
    ptr: ir::Type,
) -> ir::Signature {
    let mut s = m.make_signature();
    for ty in &sig.params {
        s.params.push(ir::AbiParam::new(clty(*ty, ptr)));
    }
    if sig.result != Type::Void {
        s.returns.push(ir::AbiParam::new(clty(sig.result, ptr)));
    }
    s
}

pub(super) fn string_equal(
    b: &mut FunctionBuilder<'_>,
    obj: &mut ObjectModule,
    id: cranelift_module::FuncId,
    ptr: ir::Type,
    a: ir::Value,
    c: ir::Value,
) -> ir::Value {
    let al = b.ins().load(ptr, MemFlags::trusted(), a, 0);
    let cl = b.ins().load(ptr, MemFlags::trusted(), c, 0);
    let ad = b.ins().iadd_imm(a, 8);
    let cd = b.ins().iadd_imm(c, 8);
    let r = obj.declare_func_in_func(id, b.func);
    let call = b.ins().call(r, &[ad, al, cd, cl]);
    b.inst_results(call)[0]
}
