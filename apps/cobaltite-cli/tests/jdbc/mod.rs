//! The jars of the Oracle JDBC driver which the programs translated to Java run with
//! (`tests/oracle.rs`, `tests/oracle_sjis.rs`): from Maven Central, under the Oracle Free Use
//! Terms and Conditions (FUTC), of the release of Oracle Free 23.26.4, which the tests download
//! into the target folder and check by their SHA-1 of Maven Central. Nothing of them goes into the
//! repository.

#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

/// The release of both jars.
pub const OJDBC_VERSION: &str = "23.26.4.0.0";
/// The driver, ojdbc11.
pub const OJDBC_URL: &str = "https://repo1.maven.org/maven2/com/oracle/database/jdbc/ojdbc11/23.26.4.0.0/ojdbc11-23.26.4.0.0.jar";
const OJDBC_SHA1: &str = "109dbf464e05f2f1770ea05df582170f069c2d29";
/// orai18n.jar, which the driver needs for the character sets which its own jar does not have
/// (JDBC Developer's Guide 19, "Globalization Support", GUID-CE02B998, says so of CHAR and VARCHAR
/// in objects and collections); an oracle.sql.CHAR of JA16SJIS without it gives ORA-17056, as
/// `jdbc_keeps_the_bytes_of_the_set_of_the_database` of `tests/oracle.rs` measures.
pub const ORAI18N_URL: &str = "https://repo1.maven.org/maven2/com/oracle/database/nls/orai18n/23.26.4.0.0/orai18n-23.26.4.0.0.jar";
const ORAI18N_SHA1: &str = "d8ffdc22ec9a6d2138f48e49f244c9dfe7988a98";

/// The jar of `url`, downloaded once into the target folder as `name`, with the SHA-1 `sha1`.
fn downloaded(name: &str, url: &str, sha1: &str) -> PathBuf {
    // The tests of one binary run at once.
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let jar = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let sum = |p: &Path| {
        let o = Command::new("sha1sum").arg(p).output().expect("sha1sum is needed");
        String::from_utf8_lossy(&o.stdout).split_whitespace().next().unwrap_or_default().to_string()
    };
    if !jar.exists() || sum(&jar) != sha1 {
        // Each binary of tests with its own part, as two may download at once.
        let part = jar.with_extension(format!("part{}", std::process::id()));
        let got = Command::new("curl").args(["-fsSL", "-o"]).arg(&part).arg(url).status().expect("curl is needed");
        assert!(got.success(), "{url} could not be downloaded");
        assert_eq!(sum(&part), sha1, "{url} is not the jar of Maven Central");
        fs::rename(&part, &jar).unwrap();
    }
    jar
}

/// The jar of [`OJDBC_URL`].
pub fn ojdbc() -> PathBuf {
    downloaded(&format!("ojdbc11-{OJDBC_VERSION}.jar"), OJDBC_URL, OJDBC_SHA1)
}

/// The jar of [`ORAI18N_URL`].
pub fn orai18n() -> PathBuf {
    downloaded(&format!("orai18n-{OJDBC_VERSION}.jar"), ORAI18N_URL, ORAI18N_SHA1)
}

/// The separator of the class path.
pub const SEPARATOR: &str = if cfg!(windows) { ";" } else { ":" };

/// The log of the database (`tests/oracle.rs`, `tests/oracle_sjis.rs`) with each ROWID, which is
/// another one each time the tables are made again, as `ROWID`: a string of JSON of 18 characters of base 64 (SQL Language Reference 23,
/// "ROWID Pseudocolumn"), or of `*` and base 64, as Oracle writes the universal ROWID of a row of an
/// index-organized table (SQL Language Reference 23, "UROWID Data Type").
pub fn without_rowids(log: &str) -> String {
    let mut out = String::with_capacity(log.len());
    let mut chars = log.chars();
    while let Some(c) = chars.next() {
        out.push(c);
        if c != '"' {
            continue;
        }
        let mut word = String::new();
        let mut escaped = false;
        for c in chars.by_ref() {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                break;
            }
            word.push(c);
        }
        let base64 = |s: &str| s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'/');
        let is_rowid = (word.len() == 18 && base64(&word))
            || word.strip_prefix('*').is_some_and(|rest| !rest.is_empty() && base64(rest));
        out.push_str(if is_rowid { "ROWID" } else { &word });
        out.push('"');
    }
    out
}
