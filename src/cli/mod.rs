mod catalog;
mod commands;
mod completion;
mod help;
mod options;

use crate::{frontend, project, tools, vm};
use std::{
    env, fs,
    io::{self, BufRead, Write},
    path::Path,
    process::Command,
};

fn run_shell(arguments: Vec<String>) -> Result<i32, String> {
    if arguments.is_empty() {
        let shell = env::var("SHELL").unwrap_or_else(|_| "/bin/sh".into());
        Command::new(shell).status()
    } else {
        let script = arguments.join(" ");
        Command::new("/bin/sh").arg("-c").arg(script).status()
    }
    .map(|status| status.code().unwrap_or(1))
    .map_err(|error| format!("failed to execute shell: {error}"))
}

fn execute_atom_source(source: &str, args: &[String]) -> Result<i32, String> {
    let module = frontend::compile(&[("atom-shell.atom".into(), source.into())])?;
    vm::run(&module, args)
}

fn atom_snippet(code: &str) -> String {
    let code = code.trim();
    if code.contains("fn main(") {
        return code.to_owned();
    }
    let mut imports = String::new();
    let mut body_lines = Vec::new();
    for segment in code.split(';') {
        let segment = segment.trim();
        if segment.is_empty() {
            continue;
        }
        if segment.starts_with("import ") {
            imports.push_str(segment);
            imports.push_str(";\n");
        } else {
            body_lines.push(format!("{segment};"));
        }
    }
    if imports.is_empty() {
        if code.contains("io.") {
            imports.push_str("import std.io;");
        }
        if code.contains("args.") {
            imports.push_str("import std.args;");
        }
        if code.contains("process.") {
            imports.push_str("import std.process;");
        }
    }
    let body_code = body_lines.join("\n");
    let terminates = body_code.contains("return ") || body_code.contains("return;");
    let body = if terminates || body_code.is_empty() {
        if body_code.is_empty() && !imports.is_empty() {
            "return 0;".to_owned()
        } else {
            body_code
        }
    } else {
        format!("{body_code}\nreturn 0;")
    };
    format!("{imports}\nfn main() -> i32 {{\n{body}\n}}")
}

fn looks_like_atom(code: &str) -> bool {
    code.contains("import ")
        || code.contains("fn ")
        || code.contains("let ")
        || code.contains("struct ")
        || code.contains("enum ")
        || code.contains("if ")
        || code.contains("while ")
        || code.contains("loop ")
        || code.contains("return ")
        || code.contains("io.")
        || code.contains("math.")
        || code.contains("strings.")
        || code.contains("process.")
        || code.contains("args.")
        || code.contains('{')
        || code.contains('}')
        || code.contains(';')
}

pub fn atom() -> Result<i32, String> {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("-c") => {
            let code = args.get(1).ok_or("atom -c requires source code")?;
            if looks_like_atom(code) {
                execute_atom_source(&atom_snippet(code), &[])
            } else {
                run_shell(vec![code.clone()])
            }
        }
        Some("-h" | "--help") => {
            println!("Atom interactive shell\n\nUsage:");
            println!("  atom                         Start the Atom shell");
            println!("  atom -c CODE                 Execute one Atom snippet");
            println!("  atom FILE.atom [ARG...]      Run an Atom source file");
            Ok(0)
        }
        Some(_) if args[0].starts_with('-') => Err(format!("unknown atom option '{}'", args[0])),
        Some(file) => {
            let paths = vec![Path::new(file).to_path_buf()];
            let sources = project::load(&paths)?;
            let module = frontend::compile(&sources)?;
            vm::run(&module, &args[1..])
        }
        None => {
            let stdin = io::stdin();
            let mut stdout = io::stdout();
            let mut input = stdin.lock();
            println!("Atom {}", env!("BRAM_VERSION"));
            print_prompt();
            stdout.flush().ok();
            let mut line = String::new();
            while input
                .read_line(&mut line)
                .map_err(|error| error.to_string())?
                != 0
            {
                let code = line.trim();
                if matches!(code, ".exit" | "exit") {
                    break;
                }
                if !code.is_empty() {
                    if looks_like_atom(code) {
                        match execute_atom_source(&atom_snippet(code), &[]) {
                            Ok(code) if code == 0 => {}
                            Ok(code) => eprintln!("Atom exited with status {code}"),
                            Err(error) => eprintln!("atom: {error}"),
                        }
                    } else if let Err(error) = run_shell(vec![code.to_owned()]) {
                        eprintln!("atom: {error}");
                    }
                }
                line.clear();
                print_prompt();
                stdout.flush().ok();
            }
            Ok(0)
        }
    }
}

fn print_prompt() {
    print!(">>> ");
}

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
    if matches!(command.as_str(), "shell" | "sh") {
        return run_shell(args.collect());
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
