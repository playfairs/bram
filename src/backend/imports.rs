use cranelift_codegen::ir;
use cranelift_module::{FuncId, Linkage, Module as ClModule};
use cranelift_object::ObjectModule;
use std::collections::HashMap;

pub(super) fn declare(
    obj: &mut ObjectModule,
    ptr: ir::Type,
) -> Result<HashMap<String, FuncId>, String> {
    let mut runtime = HashMap::new();
    for (name, params, result) in [
        ("atr_init", vec![], ir::types::I32),
        ("atr_value_alloc", vec![ptr], ptr),
        ("atr_value_clear", vec![], ir::types::I32),
        ("atr_index", vec![ir::types::I32, ptr], ptr),
        ("atom_std_equal", vec![ptr, ptr, ptr, ptr], ir::types::I32),
        (
            "atom_std_print",
            vec![ptr, ptr, ir::types::I32],
            ir::types::I32,
        ),
        (
            "atom_std_min",
            vec![ir::types::I32, ir::types::I32],
            ir::types::I32,
        ),
        (
            "atom_std_max",
            vec![ir::types::I32, ir::types::I32],
            ir::types::I32,
        ),
        ("atom_std_abs", vec![ir::types::I32], ir::types::I32),
        ("atom_std_arg_count", vec![], ir::types::I32),
        ("atom_std_arg_get", vec![ir::types::I32], ptr),
        (
            "atom_std_process_run",
            vec![ptr, ptr, ptr, ptr, ptr, ptr],
            ir::types::I32,
        ),
        (
            "atom_std_process_shell",
            vec![ptr, ptr, ptr, ptr],
            ir::types::I32,
        ),
    ] {
        let mut sig = obj.make_signature();
        sig.params.extend(params.into_iter().map(ir::AbiParam::new));
        sig.returns.push(ir::AbiParam::new(result));
        runtime.insert(
            name.to_owned(),
            obj.declare_function(name, Linkage::Import, &sig)
                .map_err(|e| e.to_string())?,
        );
    }
    Ok(runtime)
}
