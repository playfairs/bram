use crate::tools;
use std::{fs, path::PathBuf};

pub fn run(mut args: std::vec::IntoIter<String>) -> Result<i32, String> {
    let path = PathBuf::from(args.next().ok_or("missing source file")?);
    let mode = args.next();
    if args.next().is_some() || !matches!(mode.as_deref(), None | Some("--write" | "--check")) {
        return Err("usage: bram fmt FILE [--write|--check]".into());
    }
    let src = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let formatted = tools::format_source(&src)?;
    match mode.as_deref() {
        Some("--write") => fs::write(path, formatted).map_err(|e| e.to_string())?,
        Some("--check") if formatted != src => return Err("file needs formatting".into()),
        Some("--check") => {}
        _ => print!("{formatted}"),
    }
    Ok(0)
}
