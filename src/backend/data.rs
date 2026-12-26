use atom_air::{Inst, Module, Value};
use cranelift_module::{DataDescription, DataId, Linkage, Module as ClModule};
use cranelift_object::ObjectModule;
use std::collections::HashMap;

pub(super) fn declare(
    obj: &mut ObjectModule,
    module: &Module,
) -> Result<HashMap<String, DataId>, String> {
    let mut strings = HashMap::new();
    for f in &module.functions {
        for block in &f.blocks {
            for inst in &block.code {
                if let Inst::Const(_, Value::Str(s)) = inst
                    && !strings.contains_key(s)
                {
                    let id = obj
                        .declare_data(
                            &format!("atom_str_{}", strings.len()),
                            Linkage::Local,
                            false,
                            false,
                        )
                        .map_err(|e| e.to_string())?;
                    let mut data = DataDescription::new();
                    let mut bytes = (s.len() as u64).to_ne_bytes().to_vec();
                    bytes.extend_from_slice(s.as_bytes());
                    data.define(bytes.into_boxed_slice());
                    data.set_align(8);
                    obj.define_data(id, &data).map_err(|e| e.to_string())?;
                    strings.insert(s.clone(), id);
                }
            }
        }
    }
    Ok(strings)
}
