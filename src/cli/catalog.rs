pub(super) struct Command {
    pub name: &'static str,
    pub aliases: &'static [&'static str],
    pub usage: &'static str,
    pub description: &'static str,
    pub options: &'static [&'static str],
}

pub(super) const COMMANDS: &[Command] = &[
    Command {
        name: "shell",
        aliases: &["sh"],
        usage: "bram shell [COMMAND...]",
        description: "Run a host shell command or start an interactive shell",
        options: &[],
    },
    Command {
        name: "build",
        aliases: &["compile"],
        usage: "bram build FILE [OPTIONS]",
        description: "Compile a native executable",
        options: &["-o", "--output", "-O", "--target"],
    },
    Command {
        name: "run",
        aliases: &[],
        usage: "bram run FILE [OPTIONS] [-- ARG...]",
        description: "Run a program using bytecode",
        options: &["-O"],
    },
    Command {
        name: "check",
        aliases: &[],
        usage: "bram check FILE",
        description: "Check a program for errors",
        options: &["-O"],
    },
    Command {
        name: "test",
        aliases: &[],
        usage: "bram test [FILE]",
        description: "Run Atom tests",
        options: &["-O"],
    },
    Command {
        name: "fmt",
        aliases: &[],
        usage: "bram fmt [FILE] [--write|--check]",
        description: "Format an Atom source file",
        options: &["--write", "--check"],
    },
    Command {
        name: "doc",
        aliases: &[],
        usage: "bram doc [FILE] [-o PATH]",
        description: "Generate API documentation",
        options: &["-o", "--output"],
    },
    Command {
        name: "inspect",
        aliases: &["emit-air"],
        usage: "bram inspect FILE [--raw] [-O]",
        description: "Display AIR",
        options: &["--raw", "-O"],
    },
    Command {
        name: "emit-bytecode",
        aliases: &[],
        usage: "bram emit-bytecode FILE [-O]",
        description: "Display bytecode",
        options: &["-O"],
    },
    Command {
        name: "clean",
        aliases: &[],
        usage: "bram clean FILE [-o PATH]",
        description: "Remove a recorded build artifact",
        options: &["-o", "--output"],
    },
    Command {
        name: "targets",
        aliases: &[],
        usage: "bram targets",
        description: "List compilation targets",
        options: &[],
    },
    Command {
        name: "version",
        aliases: &[],
        usage: "bram version",
        description: "Print the Bram version",
        options: &[],
    },
    Command {
        name: "completions",
        aliases: &[],
        usage: "bram completions SHELL",
        description: "Print a shell completion script",
        options: &[],
    },
    Command {
        name: "help",
        aliases: &[],
        usage: "bram help [COMMAND]",
        description: "Show command help",
        options: &[],
    },
];

pub(super) fn find(name: &str) -> Option<&'static Command> {
    COMMANDS
        .iter()
        .find(|command| command.name == name || command.aliases.contains(&name))
}

pub(super) fn option_description(option: &str) -> &'static str {
    match option {
        "-o" | "--output" => "Set the output path",
        "-O" => "Enable optimization",
        "--target" => "Select a compilation target",
        "--raw" => "Display the Rust debug representation",
        "--write" => "Write the formatted file",
        "--check" => "Check formatting",
        "-h" | "--help" => "Show command help",
        _ => "",
    }
}

fn distance(left: &str, right: &str) -> usize {
    let right: Vec<char> = right.chars().collect();
    let mut row: Vec<usize> = (0..=right.len()).collect();
    for (i, a) in left.chars().enumerate() {
        let mut previous = row[0];
        row[0] = i + 1;
        for (j, b) in right.iter().enumerate() {
            let old = row[j + 1];
            row[j + 1] = (row[j] + 1)
                .min(old + 1)
                .min(previous + usize::from(a != *b));
            previous = old;
        }
    }
    row[right.len()]
}

pub(super) fn suggestion<'a>(
    input: &str,
    candidates: impl IntoIterator<Item = &'a str>,
) -> Option<&'a str> {
    let mut candidates: Vec<_> = candidates
        .into_iter()
        .map(|name| {
            let score = if name.starts_with(input) {
                0
            } else {
                distance(input, name)
            };
            (score, name.len(), name)
        })
        .filter(|(score, _, _)| *score <= 3)
        .collect();
    candidates.sort_unstable();
    candidates.first().map(|(_, _, name)| *name)
}

pub(super) fn unknown_command(name: &str) -> String {
    let names = COMMANDS
        .iter()
        .flat_map(|command| std::iter::once(command.name).chain(command.aliases.iter().copied()));
    match suggestion(name, names) {
        Some(guess) => format!("unknown command '{name}'\n  Did you mean 'bram {guess}'?"),
        None => format!("unknown command '{name}'\n  Run 'bram help' to list commands"),
    }
}

pub(super) fn unknown_option(command: &str, option: &str) -> String {
    let options = find(command)
        .into_iter()
        .flat_map(|command| command.options.iter().copied())
        .chain(["--help"]);
    match suggestion(option, options) {
        Some(guess) => format!("unknown option '{option}'\n  Did you mean '{guess}'?"),
        None => format!("unknown option '{option}'\n  Run 'bram help {command}' for usage"),
    }
}
