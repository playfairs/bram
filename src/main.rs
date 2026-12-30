mod backend;
mod cli;
mod frontend;
mod project;
mod tools;
mod vm;

use std::process;

fn main() {
    let name = std::env::args_os()
        .next()
        .and_then(|arg| {
            std::path::Path::new(&arg)
                .file_name()
                .map(|name| name.to_owned())
        })
        .and_then(|name| name.to_str().map(str::to_owned))
        .unwrap_or_default();
    let code = match if name == "atom" {
        cli::atom()
    } else {
        cli::run()
    } {
        Ok(code) => code,
        Err(error) => {
            eprintln!("bram: {error}");
            1
        }
    };
    process::exit(code);
}
