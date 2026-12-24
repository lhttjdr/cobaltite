//! The binary unit file of `cobaltite analyze` (docs/ai/graph-export/units.md, "Unit files").
//!
//! A unit is its JSON lines. Each line is cut into tokens: a JSON string value, a number, or the
//! text between them with its keys (`,"line":`). The file holds, for each line, the number of its
//! tokens and then each token as a reference to a string table that is built while the file is
//! read: reference 0 brings a new string (its length and bytes) which takes the next number; any
//! other reference n is the string numbered n. So each id, file name, label and key is written
//! once in a file and then only as a number. All numbers are LEB128 varints. Reading joins the
//! slices of the file: the JSON comes back byte for byte, without parsing it.
//!
//! An edge line as [`cobaltite_graph`] writes it is kept by its parts: label, start id and label,
//! end id and label, the label part of its id, then the tokens of its other properties. Its id
//! (`<start> <label part> <end>`) and its APOC id (the FNV-1a key of the id) are made again when
//! it is read, so the two strings that only one edge has are not in the file.
//!
//! Layout: `CGU1`, the number of lines, the number of vertex lines (they come first), then each
//! line: a number h; h even: h/2 tokens; h odd: an edge, its 6 parts and (h-1)/2 tokens.

use std::collections::HashMap;
use std::io;

const MAGIC: &[u8; 4] = b"CGU1";

fn put_varint(out: &mut Vec<u8>, mut v: u64) {
    while v >= 0x80 {
        out.push((v as u8) | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
}

fn get_varint(data: &[u8], at: &mut usize) -> io::Result<u64> {
    let mut v = 0u64;
    let mut shift = 0;
    loop {
        let Some(&b) = data.get(*at) else {
            return Err(bad("the file ends inside a number"));
        };
        *at += 1;
        v |= u64::from(b & 0x7f) << shift;
        if b & 0x80 == 0 {
            return Ok(v);
        }
        shift += 7;
        if shift > 63 {
            return Err(bad("a number is too long"));
        }
    }
}

fn bad(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, format!("not a unit file of this format: {what}"))
}

/// The tokens of a JSON line: string values and numbers on their own, the rest with the keys.
fn tokens(line: &str) -> Vec<&str> {
    let b = line.as_bytes();
    let mut out = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'"' => {
                let mut j = i + 1;
                while j < b.len() && b[j] != b'"' {
                    j += if b[j] == b'\\' { 2 } else { 1 };
                }
                let end = (j + 1).min(b.len());
                if b.get(end) == Some(&b':') {
                    // A key stays in the text around it.
                    i = end + 1;
                } else {
                    if start < i {
                        out.push(&line[start..i]);
                    }
                    out.push(&line[i..end]);
                    start = end;
                    i = end;
                }
            }
            b'-' | b'0'..=b'9' => {
                let mut j = i + 1;
                while j < b.len() && matches!(b[j], b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-') {
                    j += 1;
                }
                if start < i {
                    out.push(&line[start..i]);
                }
                out.push(&line[i..j]);
                start = j;
                i = j;
            }
            _ => i += 1,
        }
    }
    if start < b.len() {
        out.push(&line[start..]);
    }
    out
}

const EDGE_START: &str = "{\"type\":\"relationship\",\"id\":\"";
const EDGE_LABEL: &str = "\",\"label\":";
const EDGE_FROM: &str = ",\"start\":{\"id\":";
const EDGE_LABELS: &str = ",\"labels\":[";
const EDGE_TO: &str = "]},\"end\":{\"id\":";
const EDGE_PROPERTIES: &str = "]},\"properties\":{\"id\":\"";

/// The end of the JSON string at `at`, after its closing quote.
fn string_end(s: &str, at: usize) -> Option<usize> {
    let b = s.as_bytes();
    if b.get(at) != Some(&b'"') {
        return None;
    }
    let mut j = at + 1;
    while j < b.len() {
        match b[j] {
            b'"' => return Some(j + 1),
            b'\\' => j += 2,
            _ => j += 1,
        }
    }
    None
}

/// The text of an id, from its JSON form without the quotes.
fn unescaped(inner: &str) -> Option<String> {
    if inner.contains('\\') { serde_json::from_str(&format!("\"{inner}\"")).ok() } else { Some(inner.to_string()) }
}

/// The parts of an edge line: label, start id, start label, end id, end label (JSON strings), the
/// label part of the id (as in the JSON string), and the rest of the line after the id.
fn edge_parts(line: &str) -> Option<[&str; 7]> {
    let mut at = EDGE_START.len();
    if !line.starts_with(EDGE_START) {
        return None;
    }
    let local_end = at + line[at..].find('"')?;
    let local = &line[at..local_end];
    at = local_end;
    let take = |s: &str, at: &mut usize| -> Option<()> {
        line[*at..].starts_with(s).then(|| *at += s.len())
    };
    let string = |at: &mut usize| -> Option<(usize, usize)> {
        let end = string_end(line, *at)?;
        let r = (*at, end);
        *at = end;
        Some(r)
    };
    take(EDGE_LABEL, &mut at)?;
    let label = string(&mut at)?;
    take(EDGE_FROM, &mut at)?;
    let from = string(&mut at)?;
    take(EDGE_LABELS, &mut at)?;
    let from_label = string(&mut at)?;
    take(EDGE_TO, &mut at)?;
    let to = string(&mut at)?;
    take(EDGE_LABELS, &mut at)?;
    let to_label = string(&mut at)?;
    take(EDGE_PROPERTIES, &mut at)?;
    let id_end = string_end(line, at - 1)?;
    let id = &line[at..id_end - 1];
    let from_inner = &line[from.0 + 1..from.1 - 1];
    let to_inner = &line[to.0 + 1..to.1 - 1];
    let part = id.strip_prefix(from_inner)?.strip_prefix(' ')?.strip_suffix(to_inner)?.strip_suffix(' ')?;
    if cobaltite_graph::edge_key(&unescaped(id)?) != local {
        return None;
    }
    let s = |r: (usize, usize)| &line[r.0..r.1];
    Some([s(label), s(from), s(from_label), s(to), s(to_label), part, &line[id_end..]])
}

struct Writer<'a> {
    out: Vec<u8>,
    table: HashMap<&'a str, u64>,
}

impl<'a> Writer<'a> {
    fn token(&mut self, t: &'a str) {
        if let Some(&n) = self.table.get(t) {
            put_varint(&mut self.out, n);
        } else {
            let n = self.table.len() as u64 + 1;
            self.table.insert(t, n);
            put_varint(&mut self.out, 0);
            put_varint(&mut self.out, t.len() as u64);
            self.out.extend_from_slice(t.as_bytes());
        }
    }
}

/// The file of the lines, of which the first `nodes` are vertices.
pub fn encode(lines: &[String], nodes: usize) -> Vec<u8> {
    let mut w = Writer { out: Vec::with_capacity(lines.iter().map(|l| l.len()).sum::<usize>() / 6 + 16), table: HashMap::new() };
    w.out.extend_from_slice(MAGIC);
    put_varint(&mut w.out, lines.len() as u64);
    put_varint(&mut w.out, nodes as u64);
    for line in lines {
        if let Some(parts) = edge_parts(line) {
            let rest = tokens(parts[6]);
            put_varint(&mut w.out, (rest.len() as u64) << 1 | 1);
            for t in parts[..6].iter().copied().chain(rest) {
                w.token(t);
            }
        } else {
            let toks = tokens(line);
            put_varint(&mut w.out, (toks.len() as u64) << 1);
            for t in toks {
                w.token(t);
            }
        }
    }
    w.out
}

/// Puts the APOC id of the edge whose id is `id` (as in its JSON string) into `line`: what
/// [`cobaltite_graph::edge_key`] gives, made here without allocating, as each edge needs it.
fn push_edge_key(line: &mut Vec<u8>, id: &[u8]) -> io::Result<()> {
    let mut h: u64 = 0xcbf29ce484222325;
    let mut hash = |bytes: &[u8]| {
        for b in bytes {
            h ^= u64::from(*b);
            h = h.wrapping_mul(0x100000001b3);
        }
    };
    if id.contains(&b'\\') {
        let text = std::str::from_utf8(id).ok().and_then(unescaped).ok_or_else(|| bad("an edge id is not text"))?;
        hash(text.as_bytes());
    } else {
        hash(id);
    }
    const HEX: &[u8; 16] = b"0123456789abcdef";
    line.push(b'e');
    for k in (0..16).rev() {
        line.push(HEX[((h >> (k * 4)) & 0xf) as usize]);
    }
    Ok(())
}

/// The next token: a new string, which takes the next number, or one of the table.
fn token<'d>(data: &'d [u8], table: &mut Vec<(usize, usize)>, at: &mut usize) -> io::Result<&'d [u8]> {
    let r = get_varint(data, at)? as usize;
    let (s, len) = if r == 0 {
        let len = get_varint(data, at)? as usize;
        if *at + len > data.len() {
            return Err(bad("the file ends inside a string"));
        }
        table.push((*at, len));
        *at += len;
        (*at - len, len)
    } else {
        *table.get(r.wrapping_sub(1)).ok_or_else(|| bad("a string number is out of the table"))?
    };
    Ok(&data[s..s + len])
}

/// Calls `f` with each line of the file (without the line end) and whether it is a vertex.
pub fn decode<'a>(data: &'a [u8], mut f: impl FnMut(&[u8], bool)) -> io::Result<()> {
    if data.get(..4) != Some(MAGIC.as_slice()) {
        return Err(bad("no CGU1 at its start"));
    }
    let mut at = 4;
    let count = get_varint(data, &mut at)?;
    let nodes = get_varint(data, &mut at)?;
    let mut table: Vec<(usize, usize)> = Vec::new();
    let mut line = Vec::new();
    let mut id = Vec::new();
    for k in 0..count {
        line.clear();
        let h = get_varint(data, &mut at)?;
        if h & 1 == 1 {
            let mut p: [&'a [u8]; 6] = [&[]; 6];
            for x in &mut p {
                *x = token(data, &mut table, &mut at)?;
            }
            let [label, from, from_label, to, to_label, part] = p;
            let inner = |q: &'a [u8]| q.get(1..q.len().saturating_sub(1)).unwrap_or_default();
            id.clear();
            id.extend_from_slice(inner(from));
            id.push(b' ');
            id.extend_from_slice(part);
            id.push(b' ');
            id.extend_from_slice(inner(to));
            line.extend_from_slice(EDGE_START.as_bytes());
            push_edge_key(&mut line, &id)?;
            for (glue, v) in [(EDGE_LABEL, label), (EDGE_FROM, from), (EDGE_LABELS, from_label), (EDGE_TO, to), (EDGE_LABELS, to_label)] {
                line.extend_from_slice(glue.as_bytes());
                line.extend_from_slice(v);
            }
            line.extend_from_slice(EDGE_PROPERTIES.as_bytes());
            line.extend_from_slice(&id);
            line.push(b'"');
        }
        for _ in 0..h >> 1 {
            let t = token(data, &mut table, &mut at)?;
            line.extend_from_slice(t);
        }
        f(&line, k < nodes);
    }
    if at != data.len() {
        return Err(bad("bytes after the last line"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An edge line as cobaltite_graph writes it; `from` and `to` are as in JSON strings.
    fn edge(from: &str, label: &str, to: &str, rest: &str) -> String {
        let id = format!("{from} {label} {to}");
        let text: String = serde_json::from_str(&format!("\"{id}\"")).unwrap();
        let name = label.split('[').next().unwrap();
        format!(
            "{{\"type\":\"relationship\",\"id\":\"{}\",\"label\":\"{name}\",\"start\":{{\"id\":\"{from}\",\"labels\":[\"Statement\"]}},\"end\":{{\"id\":\"{to}\",\"labels\":[\"Paragraph\"]}},\"properties\":{{\"id\":\"{id}\"{rest}",
            cobaltite_graph::edge_key(&text)
        )
    }

    #[test]
    fn lines_come_back_byte_for_byte() {
        let lines = vec![
            r#"{"type":"node","id":"paragraph:P//MAIN","labels":["Paragraph"],"properties":{"unit":"src/a.cbl","name":"MAIN","line":12,"column":-8,"x":1.5e3,"t":"a \"q\" \\ b","copy":["c:1"]}}"#.to_string(),
            r#"{"type":"node","id":"paragraph:P//END","labels":["Paragraph"],"properties":{"unit":"src/a.cbl","found":false,"n":null}}"#.to_string(),
            r#"{"type":"relationship","id":"e0123456789abcdef","label":"FLOWS_TO","start":{"id":"paragraph:P//MAIN","labels":["Paragraph"]},"end":{"id":"paragraph:P//END","labels":["Paragraph"]},"properties":{"id":"paragraph:P//MAIN FLOWS_TO paragraph:P//END","unit":"src/a.cbl"}}"#.to_string(),
            edge("statement:P//MAIN#3", "PERFORMS", "paragraph:P//CALC", ",\"unit\":\"src/a.cbl\",\"thru\":\"paragraph:P//END\"}}"),
            edge("data:P/A\\\"B", "PASSES[statement:P//X#1#2]", "data:Q/C", "}}"),
            edge("statement:P//MAIN#3", "FLOWS_TO", "statement:P//MAIN#4", ",\"unit\":\"src/a.cbl\"}}"),
            String::new(),
        ];
        let data = encode(&lines, 2);
        let mut back = Vec::new();
        decode(&data, |l, node| back.push((String::from_utf8(l.to_vec()).unwrap(), node))).unwrap();
        assert_eq!(back.iter().map(|b| b.0.clone()).collect::<Vec<_>>(), lines);
        assert_eq!(back.iter().map(|b| b.1).collect::<Vec<_>>(), [true, true, false, false, false, false, false]);
        // The edges with their own key are kept by their parts.
        assert_eq!(lines.iter().filter(|l| edge_parts(l).is_some()).count(), 3);
        // The repeated ids, labels and keys are numbers: the file is smaller than the text.
        assert!(data.len() < lines.iter().map(|l| l.len()).sum::<usize>());
    }

    #[test]
    fn other_bytes_are_refused() {
        assert!(decode(b"{\"type\":\"node\"}", |_, _| {}).is_err());
        let mut data = encode(&["{\"a\":\"b\"}".to_string()], 1);
        data.truncate(data.len() - 1);
        assert!(decode(&data, |_, _| {}).is_err());
    }
}

