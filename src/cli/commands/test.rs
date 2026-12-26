use crate::tools;
use std::{env, path::Path, process::Command};

pub fn discover() -> Result<i32, String> {
    let files = tools::test_files(Path::new("tests"))?;
    if files.is_empty() {
        return Err("no Atom tests found under tests".into());
    }
    let exe = env::current_exe().map_err(|e| e.to_string())?;
    let mut failed = false;
    for file in files {
        let status = Command::new(&exe)
            .arg("test")
            .arg(&file)
            .status()
            .map_err(|e| e.to_string())?;
        failed |= !status.success();
    }
    Ok(i32::from(failed))
}
