use std::{env, fs, path::Path};

fn main() {
    if let Err(error) = run() {
        eprintln!("xtask: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let command = env::args()
        .nth(1)
        .ok_or("expected `version` or `sync-version`")?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("xtask must be inside the project root")?;
    let version = fs::read_to_string(root.join("VERSION"))
        .map_err(|error| format!("could not read VERSION: {error}"))?;
    let version = version.trim();
    if version.is_empty() || version.bytes().any(|byte| byte.is_ascii_whitespace()) {
        return Err("VERSION must contain a non-empty version without whitespace".into());
    }

    match command.as_str() {
        "version" => println!("{version}"),
        "sync-version" => {
            update_file(root.join("Cargo.toml"), |text| {
                replace_section_value(text, "[workspace.package]", "version", version)
            })?;
            for package in ["bram", "xtask"] {
                update_file(root.join("Cargo.lock"), |text| {
                    replace_package_version(text, package, version)
                })?;
            }
            update_file(root.join("nox.build"), |text| {
                replace_unique_assignment(text, "version", version)
            })?;
            println!("Synchronized project metadata to {version}");
        }
        _ => return Err(format!("unknown command `{command}`")),
    }
    Ok(())
}

fn update_file(
    path: impl AsRef<Path>,
    update: impl FnOnce(&str) -> Result<String, String>,
) -> Result<(), String> {
    let path = path.as_ref();
    let original = fs::read_to_string(path)
        .map_err(|error| format!("could not read {}: {error}", path.display()))?;
    let updated = update(&original)?;
    if updated != original {
        fs::write(path, updated)
            .map_err(|error| format!("could not write {}: {error}", path.display()))?;
    }
    Ok(())
}

fn replace_section_value(
    input: &str,
    section: &str,
    key: &str,
    value: &str,
) -> Result<String, String> {
    let mut lines = input.lines().map(str::to_owned).collect::<Vec<_>>();
    let mut in_section = false;
    let mut section_count = 0;
    let mut value_count = 0;
    for line in &mut lines {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_section = trimmed == section;
            if in_section {
                section_count += 1;
            }
        } else if in_section && assignment_key(line) == Some(key) {
            let indent = line.len() - line.trim_start().len();
            *line = format!("{}{} = \"{}\"", &line[..indent], key, value);
            value_count += 1;
        }
    }
    if section_count != 1 || value_count != 1 {
        return Err(format!(
            "expected one `{key}` assignment in {section}, found {value_count}"
        ));
    }
    Ok(join_lines(lines, input.ends_with('\n')))
}

fn replace_unique_assignment(input: &str, key: &str, value: &str) -> Result<String, String> {
    let mut lines = input.lines().map(str::to_owned).collect::<Vec<_>>();
    let mut count = 0;
    for line in &mut lines {
        if assignment_key(line) == Some(key) {
            let indent = line.len() - line.trim_start().len();
            *line = format!("{}{} = \"{}\"", &line[..indent], key, value);
            count += 1;
        }
    }
    if count != 1 {
        return Err(format!("expected one `{key}` assignment, found {count}"));
    }
    Ok(join_lines(lines, input.ends_with('\n')))
}

fn replace_package_version(input: &str, package: &str, version: &str) -> Result<String, String> {
    let mut lines = input.lines().map(str::to_owned).collect::<Vec<_>>();
    let mut found_package = false;
    let mut package_count = 0;
    let mut version_count = 0;
    let mut in_package = false;
    for line in &mut lines {
        if line.trim() == "[[package]]" {
            in_package = false;
        }
        if in_package && line.trim() == format!("name = \"{package}\"") {
            found_package = true;
            package_count += 1;
        } else if found_package && line.trim().starts_with("version = ") {
            let indent = line.len() - line.trim_start().len();
            *line = format!("{}version = \"{}\"", &line[..indent], version);
            version_count += 1;
            found_package = false;
        }
        if line.trim() == "[[package]]" {
            in_package = true;
            found_package = false;
        }
    }
    if package_count != 1 || version_count != 1 {
        return Err(format!(
            "expected one `{package}` package version in Cargo.lock, found {version_count}"
        ));
    }
    Ok(join_lines(lines, input.ends_with('\n')))
}

fn assignment_key(line: &str) -> Option<&str> {
    line.trim().split_once('=').map(|(key, _)| key.trim())
}

fn join_lines(lines: Vec<String>, trailing_newline: bool) -> String {
    let mut output = lines.join("\n");
    if trailing_newline {
        output.push('\n');
    }
    output
}

#[cfg(test)]
mod tests {
    use super::{replace_package_version, replace_section_value, replace_unique_assignment};

    #[test]
    fn updates_only_the_requested_manifest_section() {
        let input = "[package]\nversion = \"1.0.0\"\n\n[workspace.package]\nversion = \"1.0.0\"\n";
        let output =
            replace_section_value(input, "[workspace.package]", "version", "2.0.0").unwrap();
        assert_eq!(
            output,
            "[package]\nversion = \"1.0.0\"\n\n[workspace.package]\nversion = \"2.0.0\"\n"
        );
    }

    #[test]
    fn updates_only_the_named_lockfile_package() {
        let input = "[[package]]\nname = \"bram\"\nversion = \"1.0.0\"\n\n[[package]]\nname = \"xtask\"\nversion = \"1.0.0\"\n";
        let output = replace_package_version(input, "bram", "2.0.0").unwrap();
        assert!(output.contains("name = \"bram\"\nversion = \"2.0.0\""));
        assert!(output.contains("name = \"xtask\"\nversion = \"1.0.0\""));
    }

    #[test]
    fn unique_assignment_requires_one_match() {
        assert!(replace_unique_assignment("version = \"1\"\n", "version", "2").is_ok());
        assert!(
            replace_unique_assignment("version = \"1\"\nversion = \"1\"\n", "version", "2")
                .is_err()
        );
    }
}
