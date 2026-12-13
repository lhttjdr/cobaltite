//! Long lines are broken where it is easy to read.

const WIDTH: usize = 120;

/// A line, or several if it is too long.
pub(crate) fn wrapped(line: String) -> Vec<String> {
    let indent = line.len() - line.trim_start().len();
    let is_comment = line.trim_start().starts_with(['/', '*']);
    if line.chars().count() <= WIDTH || is_comment {
        return vec![line];
    }
    let breaks = breaks(&line);
    let Some(depth) = breaks.iter().map(|b| b.1).min() else { return vec![line] };
    let mut places: Vec<usize> = breaks.iter().filter(|b| b.1 == depth).map(|b| b.0).collect();
    places.push(line.len());
    // As much as fits into each line.
    let mut out: Vec<String> = Vec::new();
    let mut start = 0;
    let mut end = places[0];
    for &next in &places {
        let room = if start == 0 { WIDTH } else { WIDTH - indent - 8 };
        if line[start..next].chars().count() > room && end > start {
            out.push(piece(&line[start..end], start, indent));
            start = end;
        }
        end = next;
    }
    out.push(piece(&line[start..], start, indent));
    // A piece can still be too long.
    let (first, rest) = (out.remove(0), out);
    if rest.is_empty() {
        return vec![first];
    }
    std::iter::once(first).chain(rest.into_iter().flat_map(wrapped)).collect()
}

fn piece(text: &str, start: usize, indent: usize) -> String {
    if start == 0 { text.trim_end().to_string() } else { format!("{}{}", " ".repeat(indent + 8), text.trim()) }
}

/// Where a line can be broken, and in how many parentheses that is: before
/// operators and arguments, and before calls after the first one.
fn breaks(line: &str) -> Vec<(usize, usize)> {
    let bytes = line.as_bytes();
    let (mut out, mut depth, mut is_text, mut escaped) = (Vec::new(), 0usize, false, false);
    let start = line.len() - line.trim_start().len();
    // It can already start with an operator.
    for (i, &c) in bytes.iter().enumerate().skip(start) {
        if is_text {
            (is_text, escaped) = (escaped || c != b'"', !escaped && c == b'\\');
            continue;
        }
        match c {
            b'"' => is_text = true,
            b'(' => depth += 1,
            b')' => depth = depth.saturating_sub(1),
            b'.' if i > 0 && bytes[i - 1] == b')' => out.push((i, depth)),
            b' ' if bytes[i - 1] == b',' => out.push((i + 1, depth)),
            b' ' if [" + ", " && ", " || "].iter().any(|o| line[i..].starts_with(o)) => out.push((i + 1, depth)),
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_lines() {
        assert_eq!(wrapped("    short();".into()), ["    short();"]);
        let a = "a".repeat(50);
        let line = format!("    if (\"{a} && \\\"\" == {a} && x) {{");
        assert_eq!(wrapped(line), [format!("    if (\"{a} && \\\"\" == {a}"), "            && x) {".into()]);
        // A piece which starts with an operator, and is still too long.
        let line = format!("    n = {a} + f({a}, {a}, {a});");
        assert_eq!(wrapped(line), [
            format!("    n = {a}"),
            format!("            + f({a}, {a},"),
            format!("                    {a});"),
        ]);
    }
}
