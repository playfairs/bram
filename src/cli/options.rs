use std::path::PathBuf;

pub(super) struct Options {
    pub(super) paths: Vec<PathBuf>,
    pub(super) output: Option<PathBuf>,
    pub(super) optimize: bool,
    pub(super) program_args: Vec<String>,
}

pub(super) fn parse(
    command: &str,
    mut args: std::vec::IntoIter<String>,
) -> Result<Options, String> {
    let (mut paths, mut output, mut optimize) = (Vec::new(), None, false);
    let mut program_args = Vec::new();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--" if command == "run" => {
                program_args.extend(args);
                break;
            }
            "-o" | "--output" => {
                output = Some(PathBuf::from(args.next().ok_or("missing output path")?))
            }
            "-O" => optimize = true,
            "--target" => {
                let target = args.next().ok_or("missing target")?;
                if target != env!("BRAM_HOST_TARGET") {
                    return Err(format!(
                        "unsupported target '{target}'; host target is {}",
                        env!("BRAM_HOST_TARGET")
                    ));
                }
            }
            _ if arg.starts_with('-') => return Err(format!("unknown option '{arg}'")),
            _ => paths.push(PathBuf::from(arg)),
        }
    }
    if paths.is_empty() {
        return Err("missing source file".into());
    }
    Ok(Options {
        paths,
        output,
        optimize,
        program_args,
    })
}
