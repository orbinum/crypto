//! `code_only`: `line` with the contents of its string and character literals replaced by
//! spaces, so that a `//` inside `"https://…"` or a `'"'` is not read as code. Quotes are
//! kept; raw strings are treated as plain strings, enough for one-line literals.

pub fn code_only(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut out = String::with_capacity(line.len());
    let mut i = 0;
    let mut in_string = false;
    while i < chars.len() {
        let c = chars[i];
        if in_string {
            if c == '\\' && i + 1 < chars.len() {
                out.push_str("  ");
                i += 2;
                continue;
            }
            if c == '"' {
                in_string = false;
                out.push('"');
            } else {
                out.push(' ');
            }
            i += 1;
            continue;
        }
        if c == '"' {
            in_string = true;
            out.push('"');
            i += 1;
            continue;
        }
        if c == '\'' {
            let close = if chars.get(i + 1) == Some(&'\\') {
                i + 3
            } else {
                i + 2
            };
            if chars.get(close) == Some(&'\'') {
                out.push('\'');
                out.extend(std::iter::repeat_n(' ', close - i - 1));
                out.push('\'');
                i = close + 1;
                continue;
            }
        }
        out.push(c);
        i += 1;
    }
    out
}
