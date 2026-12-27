mod catalog;
mod commands;
mod completion;
mod help;
mod options;

use crate::{frontend, project, tools, vm};
use std::{env, fs, path::Path};

pub fn run() -> Result<i32, String> {
    let mut args = env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .into_iter();
    let Some(command) = args.next() else {
        help::show();
        return Ok(0);
    };
    if command == "__complete" {
        if args.as_slice().first().is_some_and(|arg| arg == "--") {
            args.next();
        }
        completion::print(args.as_slice());
        return Ok(0);
    }
    if catalog::find(&command).is_some()
        && args
            .clone()
            .take_while(|arg| arg != "--")
            .any(|arg| matches!(arg.as_str(), "-h" | "--help"))
    {
        help::command(&command)?;
        return Ok(0);
    }
    if command == "completions" {
        let shell = args
            .next()
            .ok_or("usage: bram completions <zsh|bash|fish>")?;
        if args.next().is_some() {
            return Err("usage: bram completions <zsh|bash|fish>".into());
        }
        print!("{}", completion::script(&shell)?);
        return Ok(0);
    }
    if command == "help" {
        if let Some(name) = args.next() {
            if matches!(name.as_str(), "-h" | "--help") {
                help::show();
                return Ok(0);
            }
            catalog::find(&name).ok_or_else(|| catalog::unknown_command(&name))?;
            return help::command(&name).map(|()| 0);
        }
    }
    if args.len() == 0 && command == "test" {
        return commands::test::discover();
    }
    if args.len() == 0 && matches!(command.as_str(), "fmt" | "doc") {
        let path = [Path::new("main.atom"), Path::new("src/main.atom")]
            .into_iter()
            .find(|p| p.is_file())
            .ok_or("no main.atom found")?;
        args = vec![
            path.as_os_str()
                .to_os_string()
                .into_string()
                .map_err(|_| "invalid path")?,
        ]
        .into_iter();
    }
    match command.as_str() {
        "version" | "--version" => {
            println!("Bram {}", env!("BRAM_VERSION"));
            return Ok(0);
        }
        "targets" => {
            println!("{} (host)", env!("BRAM_HOST_TARGET"));
            return Ok(0);
        }
        "help" | "--help" | "-h" => {
            help::show();
            return Ok(0);
        }
        "fmt" => return commands::format::run(args),
        "clean" => return commands::clean::run(args),
        "build" | "compile" | "run" | "check" | "inspect" | "emit-air" | "emit-bytecode"
        | "test" | "doc" => {}
        _ => return Err(catalog::unknown_command(&command)),
    }
    let options::Options {
        paths,
        output,
        optimize,
        raw,
        program_args,
    } = options::parse(&command, args)?;
    let sources = project::load(&paths)?;
    let mut module = frontend::compile(&sources)?;
    if optimize {
        atom_air::fold_constants(&mut module);
        atom_air::verify(&module)?;
    }
    if command == "test" {
        return vm::tests(&module);
    }
    if command == "doc" {
        let text = tools::docs(&module);
        if let Some(path) = output {
            fs::write(path, text).map_err(|e| e.to_string())?;
        } else {
            print!("{text}");
        }
        return Ok(0);
    }
    if command == "emit-bytecode" {
        print!("{}", vm::dump(&module));
        return Ok(0);
    }
    if matches!(command.as_str(), "inspect" | "emit-air") {
        if raw {
            println!("{module:#?}");
        } else {
            print!("{}", tools::format_air(&module));
        }
        return Ok(0);
    }
    let main = module
        .functions
        .iter()
        .find(|f| f.name == "main")
        .ok_or("missing main function")?;
    if !main.sig.params.is_empty() || main.sig.result != atom_air::Type::I32 {
        return Err("main must have signature fn main() -> i32".into());
    }
    match command.as_str() {
        "check" => Ok(0),
        "run" => vm::run(&module, &program_args),
        _ => {
            let out = output
                .unwrap_or_else(|| paths[0].with_extension(if cfg!(windows) { "exe" } else { "" }));
            if paths.iter().any(|p| p == &out) {
                return Err("output would overwrite source".into());
            }
            project::build(&module, &out, optimize)?;
            Ok(0)
        }
    }
}
