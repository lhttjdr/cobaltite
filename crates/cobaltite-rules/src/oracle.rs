//! The options of the precompiler of Pro*COBOL which change what a program does, as the
//! Pro*COBOL Programmer's Guide 10.2 has them in chapter 14 (cited by page).
//!
//! MODE is a macro option: it sets the micro options of Table 14-1, unless they are given at the
//! same level or a higher one. The command line is above a configuration file (14-3).

use serde::{Deserialize, Serialize};

/// MODE (14-22). ISO, ISO14 and ISO13 are the same as ANSI, ANSI14 and ANSI13.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    Oracle,
    Ansi,
    Ansi14,
    Ansi13,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OracleOptions {
    pub mode: Mode,
    /// CLOSE_ON_COMMIT (14-11), or that COMMIT and ROLLBACK may close all cursors without WITH
    /// HOLD: with MODE=ANSI14 and no CLOSE_ON_COMMIT which counts, 3-11 and 3-12 say that they
    /// close them, Table 14-1 that CLOSE_ON_COMMIT is NO.
    pub close_on_commit: bool,
    /// DECLARE_SECTION (14-13): only items in a declare section are host variables.
    pub declare_section: bool,
    /// END_OF_FETCH (14-14): 100 or 1403.
    pub end_of_fetch: i32,
    /// DYNAMIC=ANSI (14-14, 10-9): the descriptors of ANSI dynamic SQL.
    pub dynamic_ansi: bool,
    /// TYPE_CODE=ANSI (14-29, 10-9)
    pub type_code_ansi: bool,
    /// UNSAFE_NULL (14-30)
    pub unsafe_null: bool,
    /// VARCHAR=YES (14-31): a group of two items at level 49 is a VARCHAR.
    pub varchar: bool,
    /// THREADS=YES (14-29, 12-5): a program can have ENABLE THREADS, and each executable
    /// statement must be after a CONTEXT USE of a runtime context of its own.
    pub threads: bool,
}

impl Default for OracleOptions {
    fn default() -> OracleOptions {
        OracleOptions {
            mode: Mode::Oracle,
            close_on_commit: false,
            declare_section: false,
            end_of_fetch: 1403,
            dynamic_ansi: false,
            type_code_ansi: false,
            unsafe_null: false,
            varchar: false,
            threads: false,
        }
    }
}

/// The options which only tell how the precompiler works: for the listing, for messages, or
/// for how fast a program runs. Of those which can be inline (Table 14-2) ORACA=NO is one too.
pub const ONLY_HOW: [&str; 8] = ["ERRORS", "HOLD_CURSOR", "LTYPE", "MAXLITERAL", "MAXOPENCURSORS", "RELEASE_CURSOR", "SQLCHECK", "XREF"];

/// The micro options which [`OracleOptions`] has.
const MICRO: [&str; 7] = ["CLOSE_ON_COMMIT", "DECLARE_SECTION", "END_OF_FETCH", "DYNAMIC", "TYPE_CODE", "UNSAFE_NULL", "VARCHAR"];

/// The page of an option of [`OracleOptions`], which says that it cannot be in the program, with
/// EXEC ORACLE OPTION. `None` for other options.
pub fn not_inline(name: &str) -> Option<&'static str> {
    Some(match name.to_uppercase().as_str() {
        "CLOSE_ON_COMMIT" => "14-11",
        "DECLARE_SECTION" => "14-13",
        "END_OF_FETCH" | "DYNAMIC" => "14-14",
        "MODE" => "14-22",
        "TYPE_CODE" => "14-29",
        "UNSAFE_NULL" => "14-30",
        "VARCHAR" => "14-31",
        "THREADS" => "14-29",
        _ => return None,
    })
}

/// The value which MODE gives a micro option, if it gives it one (Table 14-1).
fn implied(mode: Mode, micro: &str) -> Option<&'static str> {
    Some(match (mode, micro) {
        (Mode::Ansi, "CLOSE_ON_COMMIT") => "YES",
        (Mode::Ansi14 | Mode::Ansi13, "CLOSE_ON_COMMIT") => "NO",
        (Mode::Oracle, "CLOSE_ON_COMMIT") => "NO",
        (Mode::Oracle, "DECLARE_SECTION") => "NO",
        (_, "DECLARE_SECTION") => "YES",
        (Mode::Oracle, "END_OF_FETCH") => "1403",
        (_, "END_OF_FETCH") => "100",
        (Mode::Ansi, "DYNAMIC" | "TYPE_CODE") => "ANSI",
        (Mode::Oracle, "DYNAMIC" | "TYPE_CODE") => "ORACLE",
        _ => return None,
    })
}

fn mode_of(value: &str) -> Option<Mode> {
    Some(match value {
        "ORACLE" => Mode::Oracle,
        "ANSI" | "ISO" => Mode::Ansi,
        "ANSI14" | "ISO14" => Mode::Ansi14,
        "ANSI13" | "ISO13" => Mode::Ansi13,
        _ => return None,
    })
}

impl OracleOptions {
    /// The options at each level, `NAME=VALUE`, the lowest level first: those of the
    /// configuration, then those of the command line. Of the others only those of
    /// [`ONLY_HOW`] and ORACA=NO can be there, and they do nothing.
    pub fn of(levels: &[&[String]]) -> Result<OracleOptions, String> {
        // The last one of each name, with its level.
        let mut given: Vec<(String, String, usize)> = Vec::new();
        for (level, options) in levels.iter().enumerate() {
            for option in options.iter() {
                let Some((name, value)) = option.split_once('=') else {
                    return Err(format!("the option {option:?} of Pro*COBOL needs NAME=VALUE"));
                };
                let (name, value) = (name.trim().to_uppercase(), value.trim().to_uppercase());
                if ONLY_HOW.contains(&name.as_str()) || (name == "ORACA" && value == "NO") {
                    continue;
                }
                if name != "MODE" && name != "THREADS" && !MICRO.contains(&name.as_str()) {
                    return Err(format!("not supported: the option {name}={value} of Pro*COBOL"));
                }
                given.retain(|(n, _, _)| *n != name);
                given.push((name, value, level));
            }
        }
        let get = |name: &str| given.iter().find(|(n, _, _)| n == name);
        let (mode, mode_level) = match get("MODE") {
            Some((_, value, level)) => (mode_of(value).ok_or_else(|| format!("MODE={value} is not one of ORACLE, ANSI, ANSI14, ANSI13, ISO, ISO14, ISO13 (14-22)"))?, Some(*level)),
            None => (Mode::Oracle, None),
        };
        // A micro option counts unless MODE is at a higher level (14-3).
        let value = |micro: &str| -> String {
            let by_mode = implied(mode, micro).filter(|_| mode_level.is_some());
            match (get(micro), by_mode) {
                (Some((_, v, level)), Some(m)) => if Some(*level) >= mode_level { v.clone() } else { m.to_string() },
                (Some((_, v, _)), None) => v.clone(),
                (None, Some(m)) => m.to_string(),
                (None, None) => implied(Mode::Oracle, micro).unwrap_or("NO").to_string(),
            }
        };
        let counts = |micro: &str| get(micro).is_some_and(|(_, _, level)| mode_level.is_none_or(|m| *level >= m));
        let yes_no = |micro: &str| match value(micro).as_str() {
            "YES" => Ok(true),
            "NO" => Ok(false),
            v => Err(format!("{micro}={v} is neither YES nor NO")),
        };
        let one_of = |micro: &str| match value(micro).as_str() {
            "ANSI" => Ok(true),
            "ORACLE" => Ok(false),
            v => Err(format!("{micro}={v} is neither ORACLE nor ANSI")),
        };
        let end_of_fetch = match value("END_OF_FETCH").as_str() {
            "100" => 100,
            "1403" => 1403,
            v => return Err(format!("END_OF_FETCH={v} is neither 100 nor 1403 (14-14)")),
        };
        let out = OracleOptions {
            mode,
            close_on_commit: yes_no("CLOSE_ON_COMMIT")? || (mode == Mode::Ansi14 && !counts("CLOSE_ON_COMMIT")),
            declare_section: yes_no("DECLARE_SECTION")?,
            end_of_fetch,
            dynamic_ansi: one_of("DYNAMIC")?,
            type_code_ansi: one_of("TYPE_CODE")?,
            unsafe_null: yes_no("UNSAFE_NULL")?,
            varchar: yes_no("VARCHAR")?,
            threads: yes_no("THREADS")?,
        };
        if out.unsafe_null && mode != Mode::Oracle {
            return Err("UNSAFE_NULL=YES is allowed only with MODE=ORACLE (14-30)".into());
        }
        if out.type_code_ansi && !out.dynamic_ansi {
            return Err("TYPE_CODE=ANSI is allowed only with DYNAMIC=ANSI (10-9)".into());
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(config: &[&str], line: &[&str]) -> Result<OracleOptions, String> {
        let config: Vec<String> = config.iter().map(|s| s.to_string()).collect();
        let line: Vec<String> = line.iter().map(|s| s.to_string()).collect();
        OracleOptions::of(&[&config, &line])
    }

    #[test]
    fn mode_and_micro_options() {
        assert_eq!(of(&[], &[]), Ok(OracleOptions::default()));
        let ansi = of(&["mode=ansi"], &[]).unwrap();
        assert_eq!((ansi.close_on_commit, ansi.declare_section, ansi.end_of_fetch, ansi.dynamic_ansi, ansi.type_code_ansi), (true, true, 100, true, true));
        // The examples of 14-3.
        assert_eq!(of(&["MODE=ANSI", "END_OF_FETCH=1403"], &[]).unwrap().end_of_fetch, 1403);
        assert_eq!(of(&["END_OF_FETCH=1403"], &["MODE=ANSI"]).unwrap().end_of_fetch, 100);
        assert_eq!(of(&["MODE=ANSI"], &["END_OF_FETCH=1403"]).unwrap().end_of_fetch, 1403);
        let ansi14 = of(&["MODE=ISO14"], &[]).unwrap();
        assert_eq!((ansi14.mode, ansi14.close_on_commit, ansi14.end_of_fetch, ansi14.dynamic_ansi), (Mode::Ansi14, true, 100, false));
        assert!(!of(&["MODE=ANSI14", "CLOSE_ON_COMMIT=NO"], &[]).unwrap().close_on_commit);
        assert!(!of(&["MODE=ANSI"], &["CLOSE_ON_COMMIT=NO"]).unwrap().close_on_commit);
        assert_eq!(of(&["DYNAMIC=ANSI"], &["MODE=ANSI13"]).unwrap().dynamic_ansi, true);
        // THREADS is not a micro option of MODE (14-29).
        assert!(of(&["THREADS=YES"], &[]).unwrap().threads);
        assert!(!of(&["MODE=ANSI"], &[]).unwrap().threads);
        assert!(of(&["THREADS=MAYBE"], &[]).is_err());
    }

    #[test]
    fn wrong_options() {
        assert_eq!(of(&["MODE=ANSI", "UNSAFE_NULL=YES"], &[]), Err("UNSAFE_NULL=YES is allowed only with MODE=ORACLE (14-30)".into()));
        assert_eq!(of(&["TYPE_CODE=ANSI"], &[]), Err("TYPE_CODE=ANSI is allowed only with DYNAMIC=ANSI (10-9)".into()));
        assert_eq!(of(&["VARCHAR=MAYBE"], &[]), Err("VARCHAR=MAYBE is neither YES nor NO".into()));
        assert_eq!(of(&["END_OF_FETCH=0"], &[]), Err("END_OF_FETCH=0 is neither 100 nor 1403 (14-14)".into()));
        assert!(of(&["MAXOPENCURSORS=20", "ORACA=NO"], &[]).is_ok());
        assert!(!of(&[], &[]).unwrap().varchar);
        assert!(!of(&["MODE=ANSI"], &[]).unwrap().varchar);
        assert!(of(&["VARCHAR=YES"], &[]).unwrap().varchar);
        assert!(of(&["VARCHAR=YES"], &["MODE=ANSI"]).unwrap().varchar);
        assert!(of(&["MODE=ANSI"], &["VARCHAR=YES"]).unwrap().varchar);
    }
}
