#[derive(Clone, Debug, PartialEq)]
pub(super) struct Token {
    pub(super) text: String,
    pub(super) line: usize,
    pub(super) col: usize,
}

pub(super) fn lex(src: &str) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = src.chars().collect();
    let (mut i, mut line, mut col) = (0, 1, 1);
    let mut out = Vec::new();
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            if c == '\n' {
                line += 1;
                col = 1;
            } else {
                col += 1;
            }
            i += 1;
            continue;
        }
        if c == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        let (start, l, k) = (i, line, col);
        if c == '"' {
            i += 1;
            let mut value = String::new();
            while i < chars.len() && chars[i] != '"' {
                if chars[i] == '\n' {
                    return Err(format!("{l}:{k}: unterminated string"));
                }
                if chars[i] == '\\' {
                    i += 1;
                    value.push(match chars.get(i) {
                        Some('n') => '\n',
                        Some('t') => '\t',
                        Some('r') => '\r',
                        Some('"') => '"',
                        Some('\\') => '\\',
                        _ => return Err(format!("{l}:{k}: invalid escape")),
                    });
                } else {
                    value.push(chars[i]);
                }
                i += 1;
            }
            if i == chars.len() {
                return Err(format!("{l}:{k}: unterminated string"));
            }
            i += 1;
            out.push(Token {
                text: format!("\"{value}"),
                line: l,
                col: k,
            });
        } else {
            if c.is_ascii_alphanumeric() || c == '_' {
                i += 1;
                while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                    i += 1;
                }
            } else {
                i += 1;
                if i < chars.len()
                    && matches!(
                        (c, chars[i]),
                        ('-', '>')
                            | ('=', '=')
                            | ('!', '=')
                            | ('<', '=')
                            | ('>', '=')
                            | ('+', '=')
                            | ('-', '=')
                            | ('&', '&')
                            | ('|', '|')
                            | ('*', '=')
                            | ('/', '=')
                    )
                {
                    i += 1;
                }
            }
            out.push(Token {
                text: chars[start..i].iter().collect(),
                line: l,
                col: k,
            });
        }
        col += i - start;
    }
    out.push(Token {
        text: String::new(),
        line,
        col,
    });
    Ok(out)
}

pub(super) fn integer(text: &str) -> Option<Result<i32, std::num::ParseIntError>> {
    if let Some(n) = text.strip_prefix("0x") {
        Some(i32::from_str_radix(n, 16))
    } else if let Some(n) = text.strip_prefix("0b") {
        Some(i32::from_str_radix(n, 2))
    } else if text.starts_with(|c: char| c.is_ascii_digit()) {
        Some(text.parse())
    } else {
        None
    }
}
