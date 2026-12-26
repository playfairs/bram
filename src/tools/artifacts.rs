use std::{
    fs,
    path::{Path, PathBuf},
};

fn hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x100000001b3)
    })
}

fn record(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".bram");
    name.into()
}

pub fn mark(path: &Path) -> Result<(), String> {
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    fs::write(record(path), format!("{:016x}\n", hash(&bytes))).map_err(|e| e.to_string())
}

pub fn clean(path: &Path) -> Result<(), String> {
    let marker = record(path);
    let expected = fs::read_to_string(&marker).map_err(|e| format!("missing build record: {e}"))?;
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    if expected.trim() != format!("{:016x}", hash(&bytes)) {
        return Err("artifact has changed since it was built".into());
    }
    fs::remove_file(path).map_err(|e| e.to_string())?;
    fs::remove_file(marker).map_err(|e| e.to_string())
}
