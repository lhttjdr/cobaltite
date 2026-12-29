//! The calls of `calls.txt`, for the test of the Rust runtime and for that of the Java runtime.

pub enum Given {
    /// Not BY VALUE: its bytes.
    Bytes(Vec<u8>),
    Value(i128),
}

pub struct Call {
    pub line: usize,
    pub routine: String,
    pub arguments: Vec<Given>,
    /// "which from count" for each read, and `!` for a call which is refused.
    pub reads: String,
}

pub fn calls() -> Vec<Call> {
    let lines = include_str!("calls.txt").lines().enumerate().filter(|(_, l)| !l.is_empty() && !l.starts_with('#'));
    lines
        .map(|(i, l)| {
            let (call, reads) = l.split_once(" =>").unwrap_or_else(|| panic!("line {}: no reads", i + 1));
            let mut cells = call.split(" | ");
            let routine = cells.next().unwrap().to_string();
            Call { line: i + 1, routine, arguments: cells.map(given).collect(), reads: reads.trim().to_string() }
        })
        .collect()
}

fn given(cell: &str) -> Given {
    if let Some(text) = cell.strip_prefix('\'').and_then(|c| c.strip_suffix('\'')) {
        return Given::Bytes(text.replace("\\0", "\0").into_bytes());
    }
    let (kind, rest) = cell.split_at(1);
    match kind {
        "x" => Given::Bytes((0..rest.len()).step_by(2).map(|i| u8::from_str_radix(&rest[i..i + 2], 16).unwrap()).collect()),
        "h" => Given::Bytes(rest.parse::<u32>().unwrap().to_ne_bytes().to_vec()),
        "#" => Given::Value(rest.parse().unwrap()),
        _ => panic!("no argument: {cell}"),
    }
}
