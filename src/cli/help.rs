use super::catalog::{self, COMMANDS};

pub(super) fn show() {
    println!("Bram, The second generation Atomic Compiler.\n");
    println!("Usage: bram <COMMAND> [OPTIONS]\n");
    println!("Commands:");
    for command in COMMANDS {
        let name = if command.aliases.is_empty() {
            command.name.to_owned()
        } else {
            format!("{}, {}", command.name, command.aliases.join(", "))
        };
        println!("  {name:<20} {}", command.description);
    }
    println!(
        "\nOptions:\n  -h, --help           Show help\n  --version            Print the Bram version"
    );
    println!("\nRun 'bram help COMMAND' for command details.");
    println!(
        "\nShell completion:\n  bram completions zsh\n  bram completions bash\n  bram completions fish"
    );
}

pub(super) fn command(name: &str) -> Result<(), String> {
    let command = catalog::find(name).ok_or_else(|| catalog::unknown_command(name))?;
    println!("{}\n", command.description);
    println!("Usage: {}", command.usage);
    if !command.options.is_empty() {
        println!("\nOptions:");
        for option in command.options {
            println!("  {option:<20} {}", catalog::option_description(option));
        }
    }
    println!("  {:<20} Show command help", "-h, --help");
    Ok(())
}
