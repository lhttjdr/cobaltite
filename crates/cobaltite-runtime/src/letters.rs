//! [MF] With CASE no page settles whether the name of a separate program without quotation marks in its PROGRAM-ID is as it is written
//! (HRCDRHCDIR1R) or in capitals (HRLHLHCLANU005 of Enterprise Developer 2.1), and with NOCASE and FOLD-CALL-NAME"LOWER" none tells what
//! NOCASE does with the name of a SET ... TO ENTRY, which the directive does not affect (HRCDRHCDIR3F of Visual COBOL 11.0): the point UCA082
//! (design/mf-names-of-programs.md). The interpreter, compiled programs and the translation to Java go by these functions.

use cobaltite_rules::unspecified::{registry, Policy};
use cobaltite_rules::{ProgramNames, RunRules};

use crate::programs::{entries_named, names_for_entries, namesakes, programs_named, By, Named, Way};

/// The two readings of a name without quotation marks. The run settles which one holds, for all programs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Reading {
    AsWritten,
    InCapitals,
}

/// The second name of a program or a prototype whose name is open: the one which it has if its name is in capitals.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct InCapitals {
    pub name: String,
    /// The word in its PROGRAM-ID, which MAPNAME can have changed in the names.
    pub program_id: String,
}

/// What a statement names.
#[derive(Clone, Copy, Debug)]
pub struct Wanted<'a> {
    pub name: &'a str,
    /// The name which the statement itself has if names are in capitals: that of a program prototype in a CALL.
    pub in_capitals: Option<&'a InCapitals>,
    pub by: By,
    pub is_dynamic: bool,
}

impl<'a> Wanted<'a> {
    pub fn name_by(&self, reading: Reading) -> &'a str {
        match (reading, self.in_capitals) {
            (Reading::InCapitals, Some(c)) => &c.name,
            _ => self.name,
        }
    }
}

/// What a name finds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Finding {
    Nothing,
    Program(usize),
    Entry(usize, usize),
    SeveralPrograms,
    SeveralEntries,
}

/// What it finds by each reading.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Look {
    pub written: Finding,
    pub capitals: Finding,
}

impl Look {
    pub fn by(&self, reading: Reading) -> &Finding {
        match reading {
            Reading::AsWritten => &self.written,
            Reading::InCapitals => &self.capitals,
        }
    }

    pub fn agrees(&self) -> bool {
        self.written == self.capitals
    }

    /// The one reading which finds something.
    fn only(&self) -> Option<Reading> {
        match (&self.written, &self.capitals) {
            (Finding::Nothing, Finding::Nothing) => None,
            (_, Finding::Nothing) => Some(Reading::AsWritten),
            (Finding::Nothing, _) => Some(Reading::InCapitals),
            _ => None,
        }
    }

    /// Why the readings do not agree, if they do not.
    pub fn doubt(&self) -> Option<Doubt> {
        match self.only() {
            Some(reading) => Some(Doubt::OnlyOne(reading)),
            None => (!self.agrees()).then_some(Doubt::Different),
        }
    }

    /// What both readings find, or the only one which finds something; `None` for two different things.
    pub fn one(&self) -> Option<&Finding> {
        match self.only() {
            Some(reading) => Some(self.by(reading)),
            None => self.agrees().then_some(&self.written),
        }
    }
}

/// Why a statement is the point UCA082.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doubt {
    /// The readings find different programs or entry points.
    Different,
    /// Only this one finds something, and the run would go on by the other.
    OnlyOne(Reading),
    /// The call prototype has the name of the CALL by this reading alone.
    Prototype(Reading),
    /// The name in a SET ... TO ENTRY with NOCASE and FOLD-CALL-NAME"LOWER".
    NameOfSet,
}

/// Whether a statement goes on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goes {
    /// With what this reading finds.
    By(Reading),
    /// By both readings it does nothing.
    Skips,
    Point(Doubt),
}

/// Whether anything of a run can be open, so that its statements have to ask.
pub fn has_open_names<P: Named>(programs: &[P]) -> bool {
    programs.iter().any(|p| p.name_in_capitals().is_some() || p.names() == ProgramNames::LowerCase)
}

/// What the name finds in the program `current`, whose rules are `rules`, by each reading. `Err`: the two ways to compare the name of a
/// SET ... TO ENTRY do not find the same, in a half which counts (`settled`: only that one does).
pub fn look<P: Named>(programs: &[P], rules: &RunRules, current: usize, wanted: &Wanted, settled: Option<Reading>) -> Result<Look, Doubt> {
    let find = |reading, way| find_by(programs, rules, current, wanted, reading, way);
    let written = Look { written: find(Reading::AsWritten, Way::First), capitals: find(Reading::InCapitals, Way::First) };
    if by_two_ways(rules, wanted.by) {
        let folded = Look { written: find(Reading::AsWritten, Way::Second), capitals: find(Reading::InCapitals, Way::Second) };
        let differs = match settled {
            Some(reading) => written.by(reading) != folded.by(reading),
            None => written != folded,
        };
        if differs {
            return Err(Doubt::NameOfSet);
        }
    }
    Ok(written)
}

/// Whether the name is compared in two ways, see [`ProgramNames::pointed`].
fn by_two_ways(rules: &RunRules, by: By) -> bool {
    matches!(by, By::Entry | By::Address) && rules.program_names == ProgramNames::LowerCase
}

/// All which the name can find: by each reading, and by each way to compare the name of a SET ... TO ENTRY. One, where nothing is open.
pub fn findings<P: Named>(programs: &[P], rules: &RunRules, current: usize, wanted: &Wanted) -> Vec<Finding> {
    let ways: &[Way] = if by_two_ways(rules, wanted.by) { &[Way::First, Way::Second] } else { &[Way::First] };
    let mut out = Vec::new();
    for reading in [Reading::AsWritten, Reading::InCapitals] {
        for &way in ways {
            let finding = find_by(programs, rules, current, wanted, reading, way);
            if !out.contains(&finding) {
                out.push(finding);
            }
        }
    }
    out
}

/// What the name finds by one reading.
pub fn find_by<P: Named>(programs: &[P], rules: &RunRules, current: usize, wanted: &Wanted, reading: Reading, way: Way) -> Finding {
    let name = wanted.name_by(reading);
    match programs_named(programs, rules.program_names, current, wanted.by, name, wanted.is_dynamic, reading, way)[..] {
        [] if wanted.by == By::Cancel => Finding::Nothing,
        [] => match entries_named(programs, names_for_entries(rules), wanted.by, name, wanted.is_dynamic, way)[..] {
            [] => Finding::Nothing,
            [(id, k)] => Finding::Entry(id, k),
            _ => Finding::SeveralEntries,
        },
        [id] => Finding::Program(id),
        _ => Finding::SeveralPrograms,
    }
}

/// Whether the statement goes on, and by which reading. The first line of the table in design/mf-names-of-programs.md, "Whether the statement
/// goes on", which fits. `goes_on`: the run would go on where a CALL finds no program, as it has ON EXCEPTION and there is no
/// description of the input, or as a routine or that description answers the name. `is_entered`: whether the run has entered a program, and not cancelled it since.
pub fn judge(look: &Look, by: By, goes_on: bool, is_entered: impl Fn(usize) -> bool, settled: &mut Option<Reading>) -> Goes {
    if let Some(reading) = *settled {
        return Goes::By(reading);
    }
    if look.agrees() {
        return Goes::By(Reading::AsWritten);
    }
    let Some(only) = look.only() else { return Goes::Point(Doubt::Different) };
    match (by, look.by(only)) {
        (By::Cancel, &Finding::Program(id)) if !is_entered(id) => Goes::Skips,
        // By the other reading the run would end here, so a program which works has this one.
        (By::Call | By::Chain, _) if !goes_on => {
            *settled = Some(only);
            Goes::By(only)
        }
        _ => Goes::Point(Doubt::OnlyOne(only)),
    }
}

/// A CALL whose prototype has its name by the reading `prototype` alone, after [`judge`]: whether it counts. `Err`: the run has settled the
/// other one, by which the CALL would be made without it.
pub fn judge_prototype(prototype: Reading, settled: Option<Reading>) -> Result<Option<Doubt>, ()> {
    match settled {
        Some(reading) if reading == prototype => Ok(None),
        Some(_) => Err(()),
        None => Ok(Some(Doubt::Prototype(prototype))),
    }
}

/// Asks the policy: the reading with which the statement goes on, which this settles, but for the name of a SET ... TO ENTRY.
pub fn accepted(doubt: Doubt, text: &str, policy: &Policy, settled: &mut Option<Reading>) -> Result<(), String> {
    registry().decide("UCA082", policy).noted().map_err(|r| r.with(text))?;
    if doubt != Doubt::NameOfSet {
        *settled = Some(Reading::AsWritten);
    }
    Ok(())
}

/// With what the run ends at the point, unless the policy accepts it.
pub fn refused(text: &str, policy: &Policy) -> Option<String> {
    match registry().decide("UCA082", policy) {
        cobaltite_rules::unspecified::Decision::Refuse(r) => Some(r.with(text)),
        cobaltite_rules::unspecified::Decision::Accept { .. } => None,
    }
}

/// Whether the policy accepts the point, without telling it.
pub fn is_accepted(policy: &Policy) -> bool {
    matches!(registry().decide("UCA082", policy), cobaltite_rules::unspecified::Decision::Accept { .. })
}

const SETTLES: &str = "without quotation marks and with CASE no page settles which it is (HRCDRHCDIR1R, HRLHLHCLANU005)";

fn statement(by: By) -> &'static str {
    match by {
        By::Call => "CALL of",
        By::Cancel => "CANCEL of",
        By::Chain => "CHAIN of",
        By::Entry => "SET ... TO ENTRY",
        By::Address => "ADDRESS OF PROGRAM",
    }
}

/// What the point says of a statement. `prototype`: of [`Doubt::Prototype`], the name of the call prototype and its second one.
pub fn text<P: Named>(programs: &[P], rules: &RunRules, current: usize, wanted: &Wanted, doubt: Doubt, prototype: Option<(&str, &InCapitals)>) -> String {
    text_shown(programs, rules, current, wanted, doubt, prototype, wanted.name)
}

/// The same with another name for the one in the statement: for Java, which has the texts before the run has the name in an item.
pub fn text_shown<P: Named>(programs: &[P], rules: &RunRules, current: usize, wanted: &Wanted, doubt: Doubt, prototype: Option<(&str, &InCapitals)>, name: &str) -> String {
    let x = statement(wanted.by);
    // The first open program which has the name by one of its two names alone: only the name of such a one is in doubt.
    let referenced = rules.program_names.referenced(wanted.name, true, wanted.is_dynamic);
    let is_pointed = |stored: &str, p: &P| match wanted.by {
        By::Entry | By::Address => rules.program_names.pointed(wanted.name, true, wanted.is_dynamic).iter().any(|w| w.is(stored, p.names())),
        _ => stored == referenced,
    };
    let open = programs.iter().filter(|p| p.parent().is_none() && p.is_program());
    let open = open.filter_map(|p| Some((p, p.name_in_capitals()?))).find(|(p, c)| is_pointed(p.name(), p) != is_pointed(&c.name, p));
    let (own, id, capitals, what) = match (doubt, prototype, open, wanted.in_capitals) {
        (Doubt::Prototype(_), Some((own, c)), ..) => (own, &c.program_id, &c.name, "call prototype"),
        (_, _, Some((p, c)), _) => (p.name(), &c.program_id, &c.name, "program"),
        (_, _, None, Some(c)) => (wanted.name, &c.program_id, &c.name, "program prototype"),
        // Without an open name there is no doubt but that of the name in SET.
        _ => return of_set(programs, rules, current, wanted),
    };
    // In capitals it would have the name of another program, where one has that already.
    let has_capitals = |p: &&P| p.parent().is_none() && p.is_program() && p.name() != own && (p.name() == capitals || p.name_in_capitals().is_some_and(|c| c.name == *capitals));
    let is_taken = what == "program" && programs.iter().any(|p| has_capitals(&p));
    let remedy = |id: &str| match is_taken {
        true => format!("PROGRAM-ID \"{id}\" does"),
        false => format!("PROGRAM-ID \"{id}\" or PROGRAM-ID \"{}\" does", id.to_ascii_uppercase()),
    };
    let only = |reading| if reading == Reading::AsWritten { (own, capitals.as_str()) } else { (capitals.as_str(), own) };
    match doubt {
        Doubt::NameOfSet => of_set(programs, rules, current, wanted),
        Doubt::Prototype(reading) => {
            let (is, is_not) = only(reading);
            format!("{x} {name}, whose call prototype {id} counts only if its name is {is} and not {is_not}: {SETTLES}; {}", remedy(id))
        }
        Doubt::OnlyOne(reading) if what == "program" => {
            let (is, is_not) = only(reading);
            format!("{x} {name}, which finds the program {id} only if its name is {is} and not {is_not}: {SETTLES}; {}", remedy(id))
        }
        _ => format!("{x} {name}, which does not find the same if the name of the {what} {id} is {own} and if it is {capitals}: {SETTLES}; {}", remedy(id)),
    }
}

/// [MF] Whether a program of the name which an entryCallback has is executing, which "active" and "finalize" ask (clentr01, clentr05): `Ok` where
/// both readings give the same answer, or the settled one its own; `None` in it where several programs have the name, also where a CALL would go
/// by the names of their files: these messages name no file. `Err`: they differ.
pub fn is_executing<P: Named>(programs: &[P], rules: &RunRules, current: usize, wanted: &Wanted, settled: Option<Reading>, is_active: impl Fn(usize) -> bool) -> Result<Option<bool>, Doubt> {
    let find = |reading| find_by(programs, rules, current, wanted, reading, Way::First);
    let answer = |finding: &Finding| match *finding {
        Finding::Program(id) if namesakes(programs, id).is_empty() => Some(is_active(id)),
        Finding::Program(_) | Finding::SeveralPrograms => None,
        Finding::Nothing | Finding::Entry(..) | Finding::SeveralEntries => Some(false),
    };
    if let Some(reading) = settled {
        return Ok(answer(&find(reading)));
    }
    let look = Look { written: find(Reading::AsWritten), capitals: find(Reading::InCapitals) };
    let (written, capitals) = (answer(&look.written), answer(&look.capitals));
    match look.doubt() {
        Some(doubt) if written != capitals => Err(doubt),
        _ => Ok(written),
    }
}

/// The text of the point for the message `method` of an entryCallback, from that of a CALL.
pub fn text_of_message(method: &str, text: &str) -> String {
    text.replacen("CALL of", &format!("\"{method}\" of an entryCallback for"), 1)
}

/// The same for the name in a SET ... TO ENTRY which is compared in two ways.
fn of_set<P: Named>(programs: &[P], rules: &RunRules, current: usize, wanted: &Wanted) -> String {
    let name = wanted.name;
    let find = |reading, way| find_by(programs, rules, current, wanted, reading, way);
    let stored = [Reading::AsWritten, Reading::InCapitals].into_iter().find_map(|reading| {
        let (first, second) = (find(reading, Way::First), find(reading, Way::Second));
        let of = |finding: &Finding| match *finding {
            Finding::Program(id) => Some(programs[id].name().to_string()),
            Finding::Entry(id, k) => Some(programs[id].entries()[k].to_string()),
            _ => None,
        };
        (first != second).then(|| of(&second).or_else(|| of(&first))).flatten()
    });
    set_text(wanted.by, name, &stored.unwrap_or_else(|| name.to_ascii_lowercase()))
}

/// Its words, for the name in the statement and that of the program or entry point.
pub fn set_text(by: By, name: &str, stored: &str) -> String {
    format!(
        "{} {name} with FOLD-CALL-NAME\"LOWER\" and without CASE, which finds {stored} only if NOCASE puts both names in capitals: the directive does \
         not affect the name in this statement (HRCDRHCDIR3F), and no page tells what NOCASE does then (HRCDRHCDIR1R); the name in small letters settles it",
        statement(by)
    )
}

/// Why a CALL is not made whose prototype does not count by the reading which the run has settled: `prototype` is its name.
pub fn without_prototype(name: &str, prototype: &str, capitals: &InCapitals, counts: Reading) -> String {
    let is = match counts {
        Reading::AsWritten => &capitals.name,
        Reading::InCapitals => prototype,
    };
    format!(
        "not supported: CALL of {name}, whose call prototype {} does not count, as the name of a program without quotation marks is {is} in this run: \
         the CALL is only made with the prototype yet; quotation marks in the PROGRAM-ID of the prototype settle whether it counts",
        capitals.program_id
    )
}

#[cfg(test)]
mod tests {
    use super::Finding::{Nothing, Program, SeveralPrograms};
    use super::*;

    /// The table in design/mf-names-of-programs.md, "Whether the statement goes on", line by line (HRCDRHCDIR1R of Visual COBOL 11.0 against
    /// HRLHLHCLANU005 of Enterprise Developer 2.1; HRLHLHPDF805 for CANCEL).
    #[test]
    fn whether_a_statement_goes_on_hrcdrhcdir1r_hrlhlhclanu005_hrlhlhpdf805() {
        let look = |written: Finding, capitals: Finding| Look { written, capitals };
        let judged = |l: &Look, by, goes_on, entered: &[usize], mut settled: Option<Reading>| (judge(l, by, goes_on, |id| entered.contains(&id), &mut settled), settled);
        let (written, capitals) = (Some(Reading::AsWritten), Some(Reading::InCapitals));
        let (only_written, only_capitals) = (look(Program(1), Nothing), look(Nothing, Program(1)));
        // 1: settled, whatever it finds.
        for by in [By::Call, By::Cancel, By::Entry, By::Address] {
            assert_eq!(judged(&only_written, by, true, &[1], capitals), (Goes::By(Reading::InCapitals), capitals));
            assert_eq!(judged(&look(Program(1), Program(2)), by, false, &[], written), (Goes::By(Reading::AsWritten), written));
        }
        // 2: they agree, and nothing is settled.
        for l in [look(Nothing, Nothing), look(Program(1), Program(1)), look(SeveralPrograms, SeveralPrograms)] {
            assert_eq!(judged(&l, By::Call, false, &[1], None), (Goes::By(Reading::AsWritten), None));
        }
        // 3: two different things.
        for l in [look(Program(1), Program(2)), look(Program(1), SeveralPrograms), look(Program(1), Finding::Entry(1, 0))] {
            assert_eq!(judged(&l, By::Call, false, &[], None), (Goes::Point(Doubt::Different), None));
        }
        // 4 and 5: a CANCEL of a program which was not entered does nothing; of one which was, or of several, it is the point.
        assert_eq!(judged(&only_written, By::Cancel, true, &[], None), (Goes::Skips, None));
        assert_eq!(judged(&only_written, By::Cancel, true, &[1], None), (Goes::Point(Doubt::OnlyOne(Reading::AsWritten)), None));
        assert_eq!(judged(&look(Nothing, SeveralPrograms), By::Cancel, true, &[], None), (Goes::Point(Doubt::OnlyOne(Reading::InCapitals)), None));
        // 6: a CALL without anything else that answers settles the reading.
        assert_eq!(judged(&only_written, By::Call, false, &[], None), (Goes::By(Reading::AsWritten), written));
        assert_eq!(judged(&only_capitals, By::Call, false, &[], None), (Goes::By(Reading::InCapitals), capitals));
        assert_eq!(judged(&look(Nothing, SeveralPrograms), By::Call, false, &[], None), (Goes::By(Reading::InCapitals), capitals));
        // 7: else it is the point.
        assert_eq!(judged(&only_capitals, By::Call, true, &[], None), (Goes::Point(Doubt::OnlyOne(Reading::InCapitals)), None));
        assert_eq!(judged(&only_written, By::Entry, false, &[], None), (Goes::Point(Doubt::OnlyOne(Reading::AsWritten)), None));
    }

    /// A call prototype which has the name of the CALL by one reading counts if the run has settled that one, and is the point before.
    #[test]
    fn whether_a_prototype_counts_hrlhlhdpf602() {
        let counts = Reading::AsWritten;
        assert_eq!(judge_prototype(counts, Some(counts)), Ok(None));
        assert_eq!(judge_prototype(counts, None), Ok(Some(Doubt::Prototype(counts))));
        assert_eq!(judge_prototype(counts, Some(Reading::InCapitals)), Err(()));
    }
}
