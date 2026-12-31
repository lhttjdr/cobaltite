//! Support code for the `cobaltite` command line tool, shared with its tests.

pub mod format;
pub mod ids;
pub mod scan;
pub mod semantic;
pub mod unspecified;

pub mod link {
    //! The libraries of the system which `cobaltite compile` links a program with, besides the
    //! runtime, as names of `-l`. They are to be those which the standard library of Rust needs,
    //! as `--print native-static-libs` of rustc tells for the runtime, and a test checks that.

    /// As rustc tells for Windows. The first nine come from winapi 0.3, which crossterm and
    /// crossterm_winapi take for the screen of `cobaltite-console`: its build script names the
    /// libraries of each header which a feature needs, and those of the headers which that one
    /// needs. `winuser` of crossterm gives `user32`, and with `wingdi` `gdi32`, `msimg32`,
    /// `opengl32` and `winspool`; `winbase` of crossterm_winapi gives `cfgmgr32`, and
    /// `synchapi` `synchronization`. Of these the runtime only calls functions of `user32`, for
    /// the keys which crossterm reads, but the others are named as well. The last ones are those
    /// of the standard library.
    #[cfg(windows)]
    pub const LIBRARIES: &[&str] = &[
        "advapi32", "cfgmgr32", "gdi32", "kernel32", "msimg32", "opengl32", "synchronization", "user32", "winspool", "ntdll", "userenv",
        "ws2_32", "dbghelp",
    ];

    /// As rustc tells for Linux; with a glibc before 2.34, `util`, `rt`, `pthread` and `dl` are
    /// libraries of their own.
    #[cfg(all(unix, not(target_os = "macos")))]
    pub const LIBRARIES: &[&str] = &["gcc_s", "util", "rt", "pthread", "m", "dl", "c"];

    /// As rustc 1.91.1 tells for macOS on arm64. The list was not checked before, and had
    /// `gcc_s`, which the linker of Xcode 26 does not find any more: the SDK has `libgcc_s.1.tbd`
    /// only.
    #[cfg(target_os = "macos")]
    pub const LIBRARIES: &[&str] = &["iconv", "System", "c", "m"];

    /// The frameworks which `cobaltite compile` links a program with, as names of `-framework`.
    /// They are to be those which `--print native-static-libs` of rustc tells for the runtime,
    /// and the same test checks that.
    #[cfg(target_os = "macos")]
    pub const FRAMEWORKS: &[&str] = &["CoreFoundation"];

    /// No other system has frameworks which the runtime needs.
    #[cfg(not(target_os = "macos"))]
    pub const FRAMEWORKS: &[&str] = &[];
}

pub mod report {
    //! Per-file statistics in the format of `tools/golden-parser`.

    use cobaltite_parser::{Message, ParseResults};
    use sha2::{Digest, Sha256};

    /// The columns of a row.
    pub const HEADER: &str = "file\tvalid\ttokens\tland\twater\terrors\twarnings\tdirectives\tfinal\tlines\tcode\tcomments\txml_sha256\tmessages";

    /// Drops the folder part of `file="..."` and `replaced-file="..."`
    /// attributes, so the XML does not depend on where files live.
    pub fn normalize_xml(xml: &str) -> String {
        let mut out = String::with_capacity(xml.len());
        let mut rest = xml;
        while let Some(i) = rest.find("file=\"") {
            let value_start = i + "file=\"".len();
            out.push_str(&rest[..value_start]);
            rest = &rest[value_start..];
            let end = rest.find('"').unwrap_or(rest.len());
            let value = &rest[..end];
            match value.rfind(['/', '\\']) {
                Some(sep) => out.push_str(&value[sep + 1..]),
                None => out.push_str(value),
            }
            rest = &rest[end..];
        }
        out.push_str(rest);
        out
    }

    pub fn sha256_hex(text: &str) -> String {
        Sha256::digest(text.as_bytes()).iter().map(|b| format!("{:02x}", b)).collect()
    }

    /// The SHA-256 of the normalised XML (with positions) of the tree, or
    /// `-` if there is no tree.
    pub fn xml_hash(results: &ParseResults) -> String {
        match &results.tree {
            Some(_) => sha256_hex(&normalize_xml(&results.to_xml(true))),
            None => "-".to_string(),
        }
    }

    fn at(m: &Message) -> String {
        match m.position() {
            Some(p) => format!("{}:{}", p.linenumber, p.position_in_line),
            None => "-".to_string(),
        }
    }

    /// All errors and warnings, as one line.
    pub fn messages(results: &ParseResults) -> String {
        let mut s = String::new();
        for e in &results.errors {
            s.push_str(&format!("E@{} {} | ", at(e), e.text));
        }
        for w in &results.warnings {
            s.push_str(&format!("W@{} {} | ", at(w), w.text));
        }
        s.replace(['\t', '\n', '\r'], " ")
    }

    /// One row of statistics. Needs results with tokens kept; `xml_hash` is
    /// the value for the `xml_sha256` column.
    pub fn row(name: &str, results: &ParseResults, xml_hash: &str) -> String {
        let (land, water) = results.land_and_water();
        let lc = results.line_counts;
        let fp = &results.final_position;
        [
            name.to_string(),
            results.valid.to_string(),
            results.significant_token_count().to_string(),
            land.to_string(),
            water.to_string(),
            results.errors.len().to_string(),
            results.warnings.len().to_string(),
            results.preprocessed_directives.to_string(),
            format!("{}:{}", fp.linenumber, fp.position_in_line),
            lc.map(|c| c.lines).unwrap_or(-1).to_string(),
            lc.map(|c| c.lines_with_code).unwrap_or(-1).to_string(),
            lc.map(|c| c.lines_with_comments).unwrap_or(-1).to_string(),
            xml_hash.to_string(),
            messages(results),
        ]
        .join("\t")
    }

    /// The differences between an expected and an actual row, one string
    /// per differing column. With `check_hash` false the XML hash column is
    /// ignored.
    pub fn compare_rows(expected: &str, actual: &str, check_hash: bool) -> Vec<String> {
        let names: Vec<&str> = HEADER.split('\t').collect();
        let want: Vec<&str> = expected.split('\t').collect();
        let got: Vec<&str> = actual.split('\t').collect();
        let mut diffs = Vec::new();
        for (i, name) in names.iter().enumerate() {
            if *name == "xml_sha256" && !check_hash {
                continue;
            }
            let (w, g) = (want.get(i).copied().unwrap_or(""), got.get(i).copied().unwrap_or(""));
            if w != g {
                diffs.push(format!("{}: expected '{}', got '{}'", name, w.trim(), g.trim()));
            }
        }
        diffs
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn normalizes_file_attributes() {
            assert_eq!(
                normalize_xml(r#"<a file="C:\x\y\A.CBL" replaced-file="/u/B.CPY" from="1"><b file="C.CBL" />"#),
                r#"<a file="A.CBL" replaced-file="B.CPY" from="1"><b file="C.CBL" />"#
            );
            assert_eq!(
                sha256_hex("abc"),
                "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
            );
        }
    }
}

pub mod files {
    //! Finding COBOL files.

    use std::path::{Path, PathBuf};

    use cobaltite_cobol::CobolFiles;

    /// The COBOL files (sources and copybooks, by extension) directly in a
    /// folder, sorted by name. With `recursive`, subfolders are included.
    pub fn cobol_files_in(dir: &Path, recursive: bool) -> std::io::Result<Vec<PathBuf>> {
        let mut out = Vec::new();
        collect(dir, recursive, &mut out)?;
        Ok(out)
    }

    fn collect(dir: &Path, recursive: bool, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
        let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)?.flatten().map(|e| e.path()).collect();
        entries.sort();
        let files = CobolFiles::global();
        for e in &entries {
            if e.is_file() && files.is_cobol_file(e) {
                out.push(e.clone());
            }
        }
        drop(files);
        if recursive {
            for e in entries.iter().filter(|e| e.is_dir()) {
                collect(e, recursive, out)?;
            }
        }
        Ok(())
    }

    /// Other files in a folder which tell the compiler, as those of projects do.
    pub fn telling_files_in(dir: &Path, recursive: bool) -> std::io::Result<Vec<PathBuf>> {
        let mut out = Vec::new();
        let mut todo = vec![dir.to_path_buf()];
        while let Some(dir) = todo.pop() {
            for e in std::fs::read_dir(dir)?.flatten().map(|e| e.path()) {
                let name = e.file_name().unwrap_or_default().to_string_lossy();
                if e.is_dir() {
                    if recursive {
                        todo.push(e);
                    }
                } else if cobaltite_parser::detect::tells_compiler(&name) {
                    out.push(e);
                }
            }
        }
        out.sort();
        Ok(out)
    }

    /// Expands folders among `inputs` into the COBOL files they hold.
    pub fn expand(inputs: &[PathBuf], recursive: bool) -> std::io::Result<Vec<PathBuf>> {
        let mut out = Vec::new();
        for i in inputs {
            if i.is_dir() {
                out.extend(cobol_files_in(i, recursive)?);
            } else {
                out.push(i.clone());
            }
        }
        Ok(out)
    }
}
