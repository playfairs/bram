use cranelift_codegen::ir::{self, InstBuilder};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Linkage, Module as ClModule};
use cranelift_object::ObjectModule;
use std::collections::HashMap;

pub(super) fn emit(
    obj: &mut ObjectModule,
    funcs: &HashMap<String, FuncId>,
    runtime: &HashMap<String, FuncId>,
) -> Result<(), String> {
    let mut sig = obj.make_signature();
    sig.returns.push(ir::AbiParam::new(ir::types::I32));
    let entry = obj
        .declare_function("main", Linkage::Export, &sig)
        .map_err(|e| e.to_string())?;
    let mut ctx = obj.make_context();
    ctx.func.signature = sig;
    let mut fbctx = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut ctx.func, &mut fbctx);
    let start = b.create_block();
    let ready = b.create_block();
    let failed = b.create_block();
    b.switch_to_block(start);
    let init = obj.declare_func_in_func(runtime["atr_init"], b.func);
    let call = b.ins().call(init, &[]);
    let status = b.inst_results(call)[0];
    b.ins().brif(status, failed, &[], ready, &[]);
    b.switch_to_block(failed);
    b.ins().return_(&[status]);
    b.switch_to_block(ready);
    let main = obj.declare_func_in_func(*funcs.get("main").ok_or("missing main")?, b.func);
    let call = b.ins().call(main, &[]);
    let result = b.inst_results(call)[0];
    let clear = obj.declare_func_in_func(runtime["atr_value_clear"], b.func);
    b.ins().call(clear, &[]);
    b.ins().return_(&[result]);
    b.seal_all_blocks();
    b.finalize();
    obj.define_function(entry, &mut ctx)
        .map_err(|e| e.to_string())?;
    Ok(())
}
