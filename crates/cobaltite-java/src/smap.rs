//! The lines of COBOL in the class files of the Java translation, for JaCoCo and debuggers: a
//! SourceDebugExtension of JSR-45, which maps the lines of the generated Java back to the lines of
//! the COBOL ([`Class::table`], as `COBOL_LINES` has them). JaCoCo counts the lines of Java itself;
//! with the SMAP its reports name the COBOL files and lines.

use std::path::Path;

use crate::Class;

/// The SMAP of a class: the lines of `table` ("<line of Java> <file>:<line>:<column>", or `-` for
/// none) in the stratum `COBOL`. A line of Java is a line of COBOL from the entry to the line before
/// the next entry; consecutive lines of one file whose COBOL lines follow one another are one range.
pub fn text(java_file: &str, table: &str) -> String {
    let entries: Vec<(i64, &str)> = table
        .lines()
        .filter_map(|l| {
            let (at, place) = l.split_once(' ')?;
            Some((at.trim().parse::<i64>().ok()?, place.trim()))
        })
        .collect();
    let mut files: Vec<&str> = Vec::new();
    // (line of Java, file id, line of COBOL, how many lines)
    let mut ranges: Vec<(i64, usize, i64, i64)> = Vec::new();
    for (i, &(start, place)) in entries.iter().enumerate() {
        let Some(next) = entries.get(i + 1) else { break };
        let count = next.0 - start;
        if count <= 0 || place == "-" {
            continue;
        }
        // file:line:column
        let mut parts = place.rsplitn(3, ':');
        let _column = parts.next();
        let Some(line) = parts.next().and_then(|n| n.parse::<i64>().ok()) else { continue };
        let Some(file) = parts.next() else { continue };
        let fid = match files.iter().position(|f| *f == file) {
            Some(i) => i,
            None => {
                files.push(file);
                files.len() - 1
            }
        };
        // The same file, the next COBOL line, and the next Java line: one range.
        if let Some(last) = ranges.last_mut() {
            if last.1 == fid && last.2 + last.3 == line && last.0 + last.3 == start {
                last.3 += count;
                continue;
            }
        }
        ranges.push((start, fid, line, count));
    }
    let mut out = format!("SMAP\n{java_file}\nCOBOL\n*S COBOL\n*F\n");
    for (i, f) in files.iter().enumerate() {
        out.push_str(&format!("+ {} {f}\n", i + 1));
    }
    out.push_str("*L\n");
    for (start, fid, line, count) in ranges {
        out.push_str(&format!("{start}#{}:{line},{count}\n", fid + 1));
    }
    out.push_str("*E\n");
    out
}

fn u2(b: &[u8], at: usize) -> u16 {
    u16::from_be_bytes([b[at], b[at + 1]])
}

/// Adds the SourceDebugExtension attribute `smap` to the bytes of a class file: a Utf8 constant for its
/// name, and the attribute at the end, where the attributes of the class are. The class file keeps
/// every other byte as it was.
pub fn add(class: &[u8], smap: &str) -> Vec<u8> {
    let Some(first) = class.get(..4).filter(|m| *m == [0xCA, 0xFE, 0xBA, 0xBE]) else { return class.to_vec() };
    let _ = first;
    if class.len() < 10 {
        return class.to_vec();
    }
    let cp_count = u2(class, 8) as usize;
    // The end of the constant pool.
    let mut at = 10;
    let mut n = 1;
    while n < cp_count && at < class.len() {
        let tag = class[at];
        at += 1;
        at += match tag {
            1 => 2 + u2(class, at) as usize,
            3 | 4 | 9 | 10 | 11 | 12 | 17 | 18 => 4,
            5 | 6 => 8,
            7 | 8 | 16 | 19 | 20 => 2,
            15 => 3,
            _ => return class.to_vec(),
        };
        if tag == 5 || tag == 6 {
            n += 1;
        }
        n += 1;
    }
    if at >= class.len() {
        return class.to_vec();
    }
    let cp_end = at;
    // Fields and methods: each 6 bytes, then its attributes.
    let attributes_after = |mut at: usize, count: usize| -> Option<usize> {
        for _ in 0..count {
            if at + 6 > class.len() {
                return None;
            }
            at += 6;
            let attrs = u2(class, at) as usize;
            at += 2;
            for _ in 0..attrs {
                if at + 6 > class.len() {
                    return None;
                }
                let len = u32::from_be_bytes([class[at + 2], class[at + 3], class[at + 4], class[at + 5]]) as usize;
                at += 6 + len;
                if at > class.len() {
                    return None;
                }
            }
        }
        Some(at)
    };
    let mut p = cp_end + 6;
    let interfaces = u2(class, p) as usize;
    p += 2 + 2 * interfaces;
    if p + 2 > class.len() {
        return class.to_vec();
    }
    let fields = u2(class, p) as usize;
    p += 2;
    let Some(mut p) = attributes_after(p, fields) else { return class.to_vec() };
    if p + 2 > class.len() {
        return class.to_vec();
    }
    let methods = u2(class, p) as usize;
    p += 2;
    let Some(class_attributes) = attributes_after(p, methods) else { return class.to_vec() };
    if class_attributes + 2 > class.len() {
        return class.to_vec();
    }
    let attr_count = u2(class, class_attributes);
    // The Utf8 constant for the name of the attribute.
    let name = b"SourceDebugExtension";
    let mut out = Vec::with_capacity(class.len() + name.len() + smap.len() + 16);
    out.extend_from_slice(&class[..8]);
    out.extend_from_slice(&(cp_count as u16 + 1).to_be_bytes());
    out.extend_from_slice(&class[10..cp_end]);
    out.push(1);
    out.extend_from_slice(&(name.len() as u16).to_be_bytes());
    out.extend_from_slice(name);
    out.extend_from_slice(&class[cp_end..class_attributes]);
    out.extend_from_slice(&(attr_count + 1).to_be_bytes());
    out.extend_from_slice(&class[class_attributes + 2..]);
    // The attribute: the name, the length and the text.
    out.extend_from_slice(&(cp_count as u16).to_be_bytes());
    out.extend_from_slice(&(smap.len() as u32).to_be_bytes());
    out.extend_from_slice(smap.as_bytes());
    out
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
