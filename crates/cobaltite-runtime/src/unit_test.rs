//! [MF] The unit test routines of the Micro Focus Unit Testing Framework (GUID-D6AC86CD of Visual
//! COBOL 11.0), and what is said when a CALL of one cannot be done, which the interpreter, compiled
//! programs and Java say alike.

/// A unit test routine.
pub struct Routine {
    pub name: &'static str,
    /// Whether a length follows the message, which else ends with a null; `None` for those of
    /// data-driven tests, which are not run.
    pub with_length: Option<bool>,
}

/// MFU_ASSERT_FAIL (GUID-4F11D926), MFUFMSG for names of eight characters (GUID-7412461D),
/// MFU_ASSERT_FAIL_Z (GUID-E42A30E9), MFUFMSGZ (GUID-655B7E7E), and for data-driven tests
/// MFU_GET_FILE (GUID-232346CA) and MFUGETF (GUID-80E9EDC2).
pub const ROUTINES: [Routine; 6] = [
    Routine { name: "MFU_ASSERT_FAIL", with_length: Some(true) },
    Routine { name: "MFUFMSG", with_length: Some(true) },
    Routine { name: "MFU_ASSERT_FAIL_Z", with_length: Some(false) },
    Routine { name: "MFUFMSGZ", with_length: Some(false) },
    Routine { name: "MFU_GET_FILE", with_length: None },
    Routine { name: "MFUGETF", with_length: None },
];

/// The routine which a CALL names, in capitals or not.
pub fn routine(name: &str) -> Option<&'static Routine> {
    ROUTINES.iter().find(|r| r.name.eq_ignore_ascii_case(name.trim_matches([' ', '\0'])))
}

impl Routine {
    /// How many arguments it takes.
    pub fn count(&self) -> usize {
        if self.with_length == Some(true) {
            2
        } else {
            1
        }
    }

    /// For those of data-driven tests, which are not run.
    pub fn not_run(&self) -> String {
        format!("not supported: CALL \"{}\", which loads a file for data-driven tests, which `cobaltite test` does not run", self.name)
    }

    /// Outside a test case which the runner runs.
    pub fn outside(&self) -> String {
        format!("not supported: CALL \"{}\" outside `cobaltite test`, as the pages tell only what it does in a test case which the Micro Focus Unit Testing Framework runs (GUID-D6AC86CD)", self.name)
    }

    pub fn wrong_count(&self, given: usize) -> String {
        let count = self.count();
        format!("CALL \"{}\" needs {count} argument{}, not {given}", self.name, if count == 1 { "" } else { "s" })
    }

    pub fn not_by_reference(&self) -> String {
        format!("CALL \"{}\" takes the message by reference", self.name)
    }

    pub fn not_by_value(&self) -> String {
        format!("CALL \"{}\" takes the length of the message by value", self.name)
    }

    pub fn not_a_length(&self) -> String {
        format!("CALL \"{}\": the length of the message is not a number of 0 or more", self.name)
    }

    pub fn too_long(&self, length: usize, size: usize, what: &str) -> String {
        format!("CALL \"{}\": the length {length} is more than the {size} bytes of {what}", self.name)
    }

    pub fn no_null(&self, what: &str) -> String {
        format!("CALL \"{}\": {what} has no null, which ends the message", self.name)
    }
}
