use crate::{backend, tools};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{self, Command},
    time::{SystemTime, UNIX_EPOCH},
};

static STANDARD: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/libatom_std.a"));
static RUNTIME: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/libatr.a"));

struct Temp(PathBuf);

impl Temp {
    fn new() -> Result<Self, String> {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_nanos();
        let path = env::temp_dir().join(format!("bram-{}-{stamp}", process::id()));
        fs::create_dir(&path).map_err(|e| e.to_string())?;
        Ok(Self(path))
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn build(module: &atom_air::Module, output: &Path, optimize: bool) -> Result<(), String> {
    let tmp = Temp::new()?;
    let object = tmp.0.join("program.o");
    let runtime = tmp.0.join("libatr.a");
    fs::write(&object, backend::emit(module, optimize)?).map_err(|e| e.to_string())?;
    fs::write(&runtime, RUNTIME).map_err(|e| e.to_string())?;
    let standard = tmp.0.join("libatom_std.a");
    fs::write(&standard, STANDARD).map_err(|e| e.to_string())?;
    let mut linker = Command::new(env::var_os("CC").unwrap_or_else(|| "cc".into()));
    linker.arg(&object).arg(&standard).arg(&runtime);
    if cfg!(target_os = "linux") {
        linker.args(["-ldl", "-lpthread", "-lm"]);
    }
    let status = linker
        .arg("-o")
        .arg(output)
        .status()
        .map_err(|e| format!("cannot start linker: {e}"))?;
    if !status.success() {
        return Err(format!("linker failed: {status}"));
    }
    tools::mark(output)?;
    Ok(())
}
