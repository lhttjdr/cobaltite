//! By which letters a CALL finds a separate program or an ENTRY: the one question for check, lint and the data flow ([`crate::calls::link`]) and for the
//! links of the graph (design/mf-names-of-programs.md, "check, lint and graph"). The names are made by [`cobaltite_rules::ProgramNames`], as those of
//! the run, and [`found`] does what `find_by` of `cobaltite_runtime::letters` does.
//!
//! Between files which are both not of Micro Focus the letters are not looked at yet.

/// A name with the letters that count (HRCDRHCDIR1R), by the two readings of a name without quotation marks (UCA082,
/// [`crate::calls::open_capitals`]). Both are the same where nothing is open.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Letters {
    pub as_written: String,
    pub in_capitals: String,
}

impl Letters {
    pub fn new(as_written: String, in_capitals: Option<String>) -> Letters {
        Letters { in_capitals: in_capitals.unwrap_or_else(|| as_written.clone()), as_written }
    }

    fn by(&self, reading: usize) -> &str {
        [&self.as_written, &self.in_capitals][reading]
    }
}

/// Which readings of UCA082 a statement can go by, by the level of the point in its file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Readings {
    /// The point is refused: a program which works has the reading which finds it.
    #[default]
    Either,
    /// It is accepted, but the run would end by the reading as written if that finds nothing: then the other one is settled.
    WrittenFirst,
    /// It is accepted, and the run goes on.
    Written,
}

/// What a statement looks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wanted {
    pub is_micro_focus: bool,
    /// Any of these is enough: more than one for a SET ... TO ENTRY which compares in two ways.
    pub letters: Vec<Letters>,
    /// The name as it is written, by which a program of another dialect finds an ENTRY of Micro Focus (`names_for_entries` of
    /// `cobaltite_runtime::programs`). `None` if its letters are not known.
    pub written: Option<String>,
    pub readings: Readings,
}

/// The name of a separate program or an ENTRY for the system.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stored {
    pub is_micro_focus: bool,
    /// It is an ENTRY and not the program.
    pub is_entry: bool,
    /// The letters count by the rules of its own file.
    pub has_case: bool,
    /// `None` where any letters do: for CICS, for a contained program (HRLHLHPDFX02), and for an ENTRY which the run does not have.
    pub letters: Option<Letters>,
}

/// Which of `stored`, the separate programs and entry points with the name in capitals, a statement finds, by each reading. All of them where
/// `wanted` is `None`: its letters are not known, or it is a command of CICS.
pub fn found(wanted: Option<&Wanted>, stored: &[&Stored]) -> [Vec<usize>; 2] {
    let Some(wanted) = wanted else { return [(0..stored.len()).collect(), (0..stored.len()).collect()] };
    let has_name = |s: &Stored, reading: usize| {
        let Some(own) = s.letters.as_ref().filter(|_| wanted.is_micro_focus || s.is_micro_focus).map(|l| l.by(reading)) else { return true };
        match &wanted.written {
            _ if !s.is_entry || wanted.is_micro_focus => wanted.letters.iter().any(|l| l.by(reading) == own),
            Some(written) => !s.has_case || written == own,
            None => true,
        }
    };
    let by = |reading: usize| -> Vec<usize> {
        let mut out: Vec<usize> = (0..stored.len()).filter(|&i| has_name(stored[i], reading)).collect();
        // [MF] An ENTRY is found only if no program has the name, as in the run: the pages give no order.
        if wanted.is_micro_focus && out.iter().any(|&i| !stored[i].is_entry) {
            out.retain(|&i| !stored[i].is_entry);
        }
        out
    };
    let (written, capitals) = (by(0), by(1));
    match wanted.readings {
        Readings::Either => [written, capitals],
        Readings::WrittenFirst if written.is_empty() => [capitals.clone(), capitals],
        Readings::WrittenFirst | Readings::Written => [written.clone(), written],
    }
}
