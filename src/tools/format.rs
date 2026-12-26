pub fn format_source(src: &str) -> Result<String, String> {
    crate::frontend::dependencies(src)?;
    let mut depth = 0usize;
    let mut out = String::new();
    for line in src.lines() {
        let line = line.trim();
        if line.is_empty() {
            if !out.ends_with("\n\n") && !out.is_empty() {
                out.push('\n');
            }
            continue;
        }
        let closing = line.chars().take_while(|c| *c == '}').count();
        let indent = depth
            .checked_sub(closing)
            .ok_or("unmatched closing brace")?;
        out.push_str(&"    ".repeat(indent));
        out.push_str(line);
        out.push('\n');
        let mut chars = line.chars().peekable();
        let mut quoted = false;
        while let Some(c) = chars.next() {
            if quoted {
                if c == '\\' {
                    chars.next();
                } else if c == '"' {
                    quoted = false;
                }
            } else {
                match c {
                    '"' => quoted = true,
                    '/' if chars.peek() == Some(&'/') => break,
                    '{' => depth += 1,
                    '}' => depth = depth.checked_sub(1).ok_or("unmatched closing brace")?,
                    _ => {}
                }
            }
        }
    }
    if depth != 0 {
        return Err("unclosed brace".into());
    }
    Ok(out)
}
