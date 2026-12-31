//! [MF] Which names of files are no files on disk but devices, printers or processes: for the run, which opens them, and for the remark FIL003,
//! which leaves them out.

/// The names which `device_name_detection` makes devices (HRRTRHRTCF1S), besides COM<n> and LPT<n>.
const DETECTED: &[&str] =
    &[":BB", ":CE", ":CI", ":CO", ":LP", "AUX", "CON", "ERR", "LPT", "LST", "NUL", "PRN", "PUN", "RDR", "STDERR", "STDIN", "STDOUT"];

/// Whether `name`, in any case, is a device by `device_name_detection`: one of HRRTRHRTCF1S, or COM or LPT with a number. A colon at its end is taken
/// off before.
pub fn is_detected(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    let numbered = |prefix: &str| {
        upper.strip_prefix(prefix).is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    };
    DETECTED.contains(&upper.as_str()) || numbered("COM") || numbered("LPT")
}

/// Whether it is the name of a printer which is a file on UNIX (15.2.3 of prdevc, Server Express 4.0 SP2), in letters of any case.
pub fn is_printer_on_unix(name: &[u8]) -> bool {
    [b"LPT1", b"LPT2"].iter().any(|p| name.eq_ignore_ascii_case(*p))
}

/// Whether the path is /dev or below it, however it is written: `.`, `..` and doubled slashes are taken away. A relative path is never.
pub fn is_below_dev(path: &[u8]) -> bool {
    if path.first() != Some(&b'/') {
        return false;
    }
    let mut parts: Vec<&[u8]> = Vec::new();
    for part in path.split(|&b| b == b'/') {
        match part {
            b"" | b"." => {}
            b".." => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    parts.first() == Some(&&b"dev"[..])
}

/// Whether a name, or the value of an environment variable, starts another process (BKFHFHNAMES012).
pub fn starts_process(name: &str) -> bool {
    name.starts_with(['<', '>', '|'])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// HRRTRHRTCF1S; BKFHFHNAMES011 for the colon, which the callers take off.
    #[test]
    fn names_of_devices_hrrtrhrtcf1s() {
        let of = |name: &str| is_detected(name.strip_suffix(':').unwrap_or(name));
        assert!(DETECTED.iter().all(|n| of(n) && of(&n.to_lowercase()) && of(&format!("{n}:"))));
        assert!(["CON:", ":CO:", "COM1", "com12:", "LPT3", "nul"].iter().all(|n| of(n)));
        assert!(["COM", "COMX", "LPT1.txt", "xstdout", "CON::", "", "o.dat"].iter().all(|n| !of(n)));
    }

    #[test]
    fn printers_which_are_files_on_unix() {
        assert!([&b"LPT1"[..], b"lpt2"].iter().all(|n| is_printer_on_unix(n)));
        assert!([&b"LPT3"[..], b"LPT1.txt", b"xLPT1", b""].iter().all(|n| !is_printer_on_unix(n)));
    }

    #[test]
    fn paths_below_dev() {
        assert!(["/dev/stdout", "/dev/./fd/1", "//dev/stdout", "/tmp/../dev/stdout", "/../dev/a", "/dev"].iter().all(|p| is_below_dev(p.as_bytes())));
        assert!(["/device/a", "/tmp/dev/a", "dev/a", "../dev/a", "/dev/../tmp/a", "/", ""].iter().all(|p| !is_below_dev(p.as_bytes())));
    }

    /// BKFHFHNAMES012 to BKFHFHNAMES015.
    #[test]
    fn names_which_start_a_process_bkfhfhnames012() {
        assert!([">cat", "<cat", "|cat", ">"].iter().all(|n| starts_process(n)));
        assert!(["cat>", " >cat", "", "o.dat"].iter().all(|n| !starts_process(n)));
    }
}
