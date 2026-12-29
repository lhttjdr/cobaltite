//! Programs of the tests which are put together from parts, in free format.

/// The program with its long lines parted at spaces outside literals: a line of free format has at most 256 bytes
/// (HRLHLHINTR01U008). A directive is on one line, and a comment ends with its line, so lines with these stay.
/// No part begins with a sign which makes another line of it in column 1: `*` and `/` a comment, `D ` a debugging line, `$` a directive.
pub fn parted(program: &str) -> String {
    let mut out = String::new();
    for line in program.split_inclusive('\n') {
        if line.trim_start().starts_with('$') || line.contains("*>") {
            out.push_str(line);
            continue;
        }
        let (mut length, mut quote) = (0, None);
        for (at, c) in line.char_indices() {
            quote = match quote {
                None if matches!(c, '"' | '\'') => Some(c),
                Some(q) if q == c => None,
                other => other,
            };
            let after = &line[at + c.len_utf8()..];
            let parts = c == ' ' && quote.is_none() && length > 150 && !after.starts_with(['*', '/', '$', '-']) && !after.to_ascii_uppercase().starts_with("D ");
            out.push(if parts { '\n' } else { c });
            length = if parts { 0 } else { length + c.len_utf8() };
        }
    }
    out
}
