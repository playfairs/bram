use crate::tools;
use std::path::PathBuf;

pub fn run(mut args: std::vec::IntoIter<String>) -> Result<i32, String> {
    let path = PathBuf::from(args.next().ok_or("missing source file")?);
    let output = match args.next().as_deref() {
        None => path.with_extension(if cfg!(windows) { "exe" } else { "" }),
        Some("-o" | "--output") => PathBuf::from(args.next().ok_or("missing output path")?),
        _ => return Err("usage: bram clean FILE [-o PATH]".into()),
    };
    if args.next().is_some() {
        return Err("unexpected argument".into());
    }
    tools::clean(&output)?;
    Ok(0)
}
