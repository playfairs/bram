mod backend;
mod cli;
mod frontend;
mod project;
mod tools;
mod vm;

use std::process;

fn main() {
    let code = match cli::run() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("bram: {error}");
            1
        }
    };
    process::exit(code);
}
