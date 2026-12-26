use crate::frontend;
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

pub fn load(paths: &[PathBuf]) -> Result<Vec<(String, String)>, String> {
    let mut sources = Vec::new();
    let mut seen = HashSet::new();
    let root = paths[0].parent().unwrap_or(Path::new(".")).to_path_buf();
    let mut pending = paths.to_vec();
    let mut index = 0;
    while index < pending.len() {
        let path = pending[index].clone();
        index += 1;
        let canonical = fs::canonicalize(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        if !seen.insert(canonical) {
            continue;
        }
        if !matches!(
            path.extension().and_then(|s| s.to_str()),
            Some("atom" | "atm")
        ) {
            return Err(format!("invalid source extension: {}", path.display()));
        }
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        for name in frontend::dependencies(&text).map_err(|e| format!("{}:{e}", path.display()))? {
            if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                return Err(format!("invalid module name '{name}'"));
            }
            let atom = root.join(format!("{name}.atom"));
            let atm = root.join(format!("{name}.atm"));
            if atom.is_file() {
                pending.push(atom);
            } else if atm.is_file() {
                pending.push(atm);
            } else {
                return Err(format!("module '{name}' not found in {}", root.display()));
            }
        }
        sources.push((path.display().to_string(), text));
    }
    Ok(sources)
}
