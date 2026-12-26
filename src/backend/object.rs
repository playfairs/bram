use super::{abi, data, entry, function, imports};
use atom_air::Module;
use cranelift_codegen::{
    ir,
    settings::{self, Configurable},
};
use cranelift_module::{Linkage, Module as ClModule};
use cranelift_object::{ObjectBuilder, ObjectModule};
use std::collections::HashMap;

pub fn emit(module: &Module, optimize: bool) -> Result<Vec<u8>, String> {
    let mut flags = settings::builder();
    flags
        .set("opt_level", if optimize { "speed" } else { "none" })
        .map_err(|e| e.to_string())?;
    flags.set("is_pic", "true").map_err(|e| e.to_string())?;
    flags
        .set("use_colocated_libcalls", "false")
        .map_err(|e| e.to_string())?;
    let isa = cranelift_native::builder()
        .map_err(|e| e.to_string())?
        .finish(settings::Flags::new(flags))
        .map_err(|e| e.to_string())?;
    let ptr = isa.pointer_type();
    if ptr != ir::types::I64 {
        return Err("native ABI requires a 64-bit host".into());
    }
    let builder = ObjectBuilder::new(isa, "atom", cranelift_module::default_libcall_names())
        .map_err(|e| e.to_string())?;
    let mut obj = ObjectModule::new(builder);
    let mut funcs = HashMap::new();
    for (index, f) in module.functions.iter().enumerate() {
        let sig = abi::signature(&obj, &f.sig, ptr);
        let id = obj
            .declare_function(&format!("__bram_fn_{index}"), Linkage::Local, &sig)
            .map_err(|e| e.to_string())?;
        funcs.insert(f.name.clone(), id);
    }
    let runtime = imports::declare(&mut obj, ptr)?;
    let strings = data::declare(&mut obj, module)?;
    for f in &module.functions {
        function::emit(&mut obj, module, f, ptr, &funcs, &runtime, &strings)?;
    }
    entry::emit(&mut obj, &funcs, &runtime)?;
    obj.finish().emit().map_err(|e| e.to_string())
}
