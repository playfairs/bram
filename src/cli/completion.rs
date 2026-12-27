use super::catalog::{self, COMMANDS};
use std::{fs, path::Path};

const SHELLS: &[&str] = &["zsh", "bash", "fish"];

pub(super) fn script(shell: &str) -> Result<&'static str, String> {
    match shell {
        "zsh" => Ok(include_str!("completions/zsh")),
        "bash" => Ok(include_str!("completions/bash")),
        "fish" => Ok(include_str!("completions/fish")),
        _ => Err(format!(
            "unknown shell '{shell}'\n  Supported shells are zsh, bash and fish"
        )),
    }
}

fn paths(prefix: &str, sources_only: bool) -> Vec<(String, &'static str)> {
    let (head, tail) = match prefix.rsplit_once('/') {
        Some((head, tail)) => (&prefix[..head.len() + 1], tail),
        None => ("", prefix),
    };
    let expanded = head.strip_prefix("~/").and_then(|rest| {
        std::env::var_os("HOME").map(|home| std::path::PathBuf::from(home).join(rest))
    });
    let dir = expanded.as_deref().unwrap_or_else(|| {
        if head.is_empty() {
            Path::new(".")
        } else {
            Path::new(head)
        }
    });
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let name = entry.file_name().into_string().ok()?;
            if !name.starts_with(tail)
                || name.contains(['\n', '\r', '\t'])
                || (name.starts_with('.') && !tail.starts_with('.'))
            {
                return None;
            }
            let kind = entry.file_type().ok()?;
            if kind.is_dir() {
                return Some((format!("{head}{name}/"), "Directory"));
            }
            if sources_only
                && !matches!(
                    Path::new(&name).extension().and_then(|ext| ext.to_str()),
                    Some("atom" | "atm")
                )
            {
                return None;
            }
            Some((
                format!("{head}{name}"),
                if sources_only { "Atom source" } else { "Path" },
            ))
        })
        .collect()
}

pub(super) fn candidates(words: &[String]) -> Vec<(String, &'static str)> {
    let (prefix, previous) = words
        .split_last()
        .map(|(last, rest)| (last.as_str(), rest))
        .unwrap_or(("", &[]));
    if previous.is_empty() {
        return COMMANDS
            .iter()
            .flat_map(|command| {
                std::iter::once(command.name)
                    .chain(command.aliases.iter().copied())
                    .map(move |name| (name.to_owned(), command.description))
            })
            .filter(|(name, _)| name.starts_with(prefix))
            .collect();
    }
    let name = previous[0].as_str();
    let args = &previous[1..];
    if name == "help" {
        return COMMANDS
            .iter()
            .filter(|command| command.name.starts_with(prefix))
            .map(|command| (command.name.to_owned(), command.description))
            .collect();
    }
    if name == "completions" {
        return SHELLS
            .iter()
            .filter(|shell| shell.starts_with(prefix))
            .map(|shell| ((*shell).to_owned(), "Shell"))
            .collect();
    }
    if args.iter().any(|arg| arg == "--") {
        return Vec::new();
    }
    let Some(command) = catalog::find(name) else {
        return Vec::new();
    };
    match args.last().map(String::as_str) {
        Some("-o" | "--output") => return paths(prefix, false),
        Some("--target") => {
            return [env!("BRAM_HOST_TARGET")]
                .into_iter()
                .filter(|target| target.starts_with(prefix))
                .map(|target| (target.to_owned(), "Target"))
                .collect();
        }
        _ => {}
    }
    let mut result = Vec::new();
    for option in command.options.iter().copied().chain(["--help"]) {
        if option.starts_with(prefix) && !args.iter().any(|arg| arg == option) {
            result.push((option.to_owned(), catalog::option_description(option)));
        }
    }
    if !prefix.starts_with('-')
        && matches!(
            command.name,
            "build"
                | "run"
                | "check"
                | "test"
                | "fmt"
                | "doc"
                | "inspect"
                | "emit-bytecode"
                | "clean"
        )
    {
        result.extend(paths(prefix, true));
    }
    result
}

pub(super) fn print(words: &[String]) {
    let mut candidates = candidates(words);
    candidates.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    candidates.dedup_by(|a, b| a.0 == b.0);
    for (value, description) in candidates {
        println!("{value}\t{description}");
    }
}
