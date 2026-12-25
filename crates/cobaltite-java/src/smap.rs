//! The lines of COBOL in the class files of the Java translation, for debuggers and coverage: a
//! SourceDebugExtension of JSR-45, which maps the lines of the COBOL to the lines of the generated
//! Java ([`Class::table`], as `COBOL_LINES` has them). JaCoCo does not read it; `cobaltite coverage
//! jacoco` maps its report back to the COBOL with it (docs/execution/coverage.md, "Java").

use std::path::Path;

use crate::Class;

/// The id of the vendor section with the places of the statements.
pub const VENDOR: &str = "cobaltite";

/// The SMAP of a class: in the stratum `COBOL`, for each entry of `table` ("<line of Java>
/// <file>:<line>:<column>", or `-` for none) its line of COBOL, the input of JSR-45, with the lines
/// of Java from the entry to the line before the next one, the output:
/// `InputStartLine#LineFileID:OutputStartLine,OutputLineIncrement`. A vendor section `cobaltite`
/// has the entries themselves, with their columns, which [`places`] reads.
pub fn text(java_file: &str, table: &str) -> String {
    let entries: Vec<(i64, &str)> = table
        .lines()
        .filter_map(|l| {
            let (at, place) = l.split_once(' ')?;
            Some((at.trim().parse::<i64>().ok()?, place.trim()))
        })
        .collect();
    let mut files: Vec<&str> = Vec::new();
    // (line of COBOL, file id, line of Java, how many lines of Java)
    let mut lines: Vec<(i64, usize, i64, i64)> = Vec::new();
    for (i, &(start, place)) in entries.iter().enumerate() {
        let Some(next) = entries.get(i + 1) else { break };
        let count = next.0 - start;
        if count <= 0 || place == "-" {
            continue;
        }
        let Some((file, line, _)) = parsed(place) else { continue };
        let fid = match files.iter().position(|f| *f == file) {
            Some(i) => i,
            None => {
                files.push(file);
                files.len() - 1
            }
        };
        lines.push((line, fid, start, count));
    }
    let mut out = format!("SMAP\n{java_file}\nCOBOL\n*S COBOL\n*F\n");
    for (i, f) in files.iter().enumerate() {
        out.push_str(&format!("+ {} {f}\n", i + 1));
    }
    out.push_str("*L\n");
    for (line, fid, start, count) in lines {
        out.push_str(&format!("{line}#{}:{start},{count}\n", fid + 1));
    }
    out.push_str(&format!("*V\n{VENDOR}\n"));
    for (start, place) in &entries {
        out.push_str(&format!("{start} {place}\n"));
    }
    out.push_str("*E\n");
    out
}

/// `file:line:column` of an entry.
fn parsed(place: &str) -> Option<(&str, i64, i64)> {
    let mut parts = place.rsplitn(3, ':');
    let column = parts.next()?.parse().ok()?;
    let line = parts.next()?.parse().ok()?;
    Some((parts.next()?, line, column))
}

/// The name of the Java file of an SMAP, and the places of its vendor section `cobaltite`: for each
/// line of Java which begins an entry, `file:line:column` of its statement, or `-` for none. A
/// line of Java has the place of the last entry at or before it.
pub fn places(smap: &str) -> Option<(String, Vec<(u32, String)>)> {
    let mut lines = smap.lines();
    (lines.next()? == "SMAP").then_some(())?;
    let java = lines.next()?.to_string();
    let mut out = Vec::new();
    let mut inside = false;
    let mut vendor = false;
    for l in lines {
        if l.starts_with('*') {
            inside = l == "*V";
            vendor = false;
            continue;
        }
        if inside && !vendor {
            vendor = l == VENDOR;
            inside = vendor;
            continue;
        }
        if vendor {
            let (at, place) = l.split_once(' ')?;
            out.push((at.parse().ok()?, place.to_string()));
        }
    }
    Some((java, out))
}

fn u2(b: &[u8], at: usize) -> u16 {
    u16::from_be_bytes([b[at], b[at + 1]])
}

/// Where the parts of a class file are.
struct Layout {
    /// `constant_pool_count`.
    cp_count: usize,
    /// The end of the constant pool.
    cp_end: usize,
    /// The Utf8 constants: their index and their bytes.
    utf8: Vec<(usize, std::ops::Range<usize>)>,
    /// `attributes_count` of the class, before its attributes.
    class_attributes: usize,
}

fn layout(class: &[u8]) -> Option<Layout> {
    if class.len() < 10 || class[..4] != [0xCA, 0xFE, 0xBA, 0xBE] {
        return None;
    }
    let cp_count = u2(class, 8) as usize;
    let mut utf8 = Vec::new();
    let mut at = 10;
    let mut n = 1;
    while n < cp_count {
        let tag = *class.get(at)?;
        at += 1;
        if at + 2 > class.len() {
            return None;
        }
        if tag == 1 {
            let len = u2(class, at) as usize;
            utf8.push((n, at + 2..at + 2 + len));
        }
        at += match tag {
            1 => 2 + u2(class, at) as usize,
            3 | 4 | 9 | 10 | 11 | 12 | 17 | 18 => 4,
            5 | 6 => 8,
            7 | 8 | 16 | 19 | 20 => 2,
            15 => 3,
            _ => return None,
        };
        n += if tag == 5 || tag == 6 { 2 } else { 1 };
    }
    let cp_end = at;
    // Fields and methods: each 6 bytes, then its attributes.
    let attributes_after = |mut at: usize, count: usize| -> Option<usize> {
        for _ in 0..count {
            at += 6;
            if at + 2 > class.len() {
                return None;
            }
            let attrs = u2(class, at) as usize;
            at += 2;
            for _ in 0..attrs {
                let len = class.get(at + 2..at + 6)?;
                at += 6 + u32::from_be_bytes([len[0], len[1], len[2], len[3]]) as usize;
            }
        }
        (at + 2 <= class.len()).then_some(at)
    };
    let mut p = cp_end + 6;
    if p + 2 > class.len() {
        return None;
    }
    p += 2 + 2 * u2(class, p) as usize;
    if p + 2 > class.len() {
        return None;
    }
    let fields = u2(class, p) as usize;
    let p = attributes_after(p + 2, fields)?;
    let methods = u2(class, p) as usize;
    let class_attributes = attributes_after(p + 2, methods)?;
    Some(Layout { cp_count, cp_end, utf8, class_attributes })
}

/// The name of the attribute.
const NAME: &[u8] = b"SourceDebugExtension";

/// Adds the SourceDebugExtension attribute `smap` to the bytes of a class file: a Utf8 constant for its
/// name, and the attribute at the end, where the attributes of the class are. The class file keeps
/// every other byte as it was.
pub fn add(class: &[u8], smap: &str) -> Vec<u8> {
    let Some(Layout { cp_count, cp_end, class_attributes, .. }) = layout(class) else { return class.to_vec() };
    let attr_count = u2(class, class_attributes);
    let mut out = Vec::with_capacity(class.len() + NAME.len() + smap.len() + 16);
    out.extend_from_slice(&class[..8]);
    out.extend_from_slice(&(cp_count as u16 + 1).to_be_bytes());
    out.extend_from_slice(&class[10..cp_end]);
    out.push(1);
    out.extend_from_slice(&(NAME.len() as u16).to_be_bytes());
    out.extend_from_slice(NAME);
    out.extend_from_slice(&class[cp_end..class_attributes]);
    out.extend_from_slice(&(attr_count + 1).to_be_bytes());
    out.extend_from_slice(&class[class_attributes + 2..]);
    // The attribute: the name, the length and the text.
    out.extend_from_slice(&(cp_count as u16).to_be_bytes());
    out.extend_from_slice(&(smap.len() as u32).to_be_bytes());
    out.extend_from_slice(smap.as_bytes());
    out
}

/// The SourceDebugExtension of a class file, if it has one.
pub fn read(class: &[u8]) -> Option<String> {
    let l = layout(class)?;
    let mut at = l.class_attributes;
    let count = u2(class, at);
    at += 2;
    for _ in 0..count {
        let head = class.get(at..at + 6)?;
        let name = u16::from_be_bytes([head[0], head[1]]) as usize;
        let len = u32::from_be_bytes([head[2], head[3], head[4], head[5]]) as usize;
        if l.utf8.iter().any(|(i, r)| *i == name && class.get(r.clone()) == Some(NAME)) {
            return String::from_utf8(class.get(at + 6..at + 6 + len)?.to_vec()).ok();
        }
        at += 6 + len;
    }
    None
}

/// Adds the SMAP to each class of `classes` which `javac` left in `folder` as `<name>.class`.
pub fn inject_folder(folder: &Path, classes: &[Class]) -> std::io::Result<usize> {
    let mut done = 0;
    for c in classes.iter().filter(|c| !c.table.is_empty() && c.source.contains("COBOL_LINES")) {
        let path = folder.join(format!("{}.class", c.name));
        let bytes = std::fs::read(&path)?;
        let smap = text(&format!("{}.java", c.name), &c.table);
        std::fs::write(&path, add(&bytes, &smap))?;
        done += 1;
    }
    Ok(done)
}
