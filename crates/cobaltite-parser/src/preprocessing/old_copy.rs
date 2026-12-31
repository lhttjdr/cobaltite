//! [MF] COPY of the standard of 1968: with OLDCOPY, `01 name COPY member` and `77 name COPY member` put the first entry of the
//! member in the place of the whole entry, "except that the data-name preceding the COPY statement replaces the corresponding
//! data-name" (cmh1742952254017 of Visual COBOL 12.0, HRLHLHCOMP02; the example zzo1742953059363). See design/mf-oldcopy.md.

use std::any::Any;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use cobaltite_core::sources::{Source, Unseen};
use cobaltite_core::trees::{library_include, Tree};
use cobaltite_core::{Data, Tag, TokenRef};
use cobaltite_grammars::dialects::{as_directive, Dialect};
use cobaltite_rules::unspecified::{registry, Decision, Policy};

/// What `CopyInclude` puts before and behind the text of a member, where OLDCOPY is in effect.
#[derive(Debug)]
pub(super) enum Mark {
    Start {
        /// The name of the member as it is written.
        name: String,
        /// Where the word COPY is.
        place: String,
        phrases: Phrases,
        /// The first two words of the member as they are in it. `CopyInclude` fills it in while it hands the member on, so it is
        /// there once the stage behind the replacements has seen what became of them.
        begin: Rc<RefCell<Sentence>>,
    },
    End,
}

/// What this COPY statement and those around it have.
#[derive(Debug)]
pub(super) struct Phrases {
    /// REPLACING.
    pub replacing: bool,
    /// The text to replace of each phrase of it, in words.
    pub operands: Vec<Vec<String>>,
    /// PREFIXING, SUFFIXING, JOINING or DISJOINING: the names which are read are then not those of the copybook, and REPLACING cannot
    /// stand beside these phrases (HRLHLHCOMP02).
    pub other_names: bool,
}

impl Phrases {
    /// Whether a phrase of REPLACING is for the level-number with which the member begins and what follows it, as
    /// `==01 OLD== BY == ==`.
    fn take_entry(&self, begin: &Sentence) -> bool {
        let words = [begin.run(0), begin.run(1)];
        begin.level().is_some() && self.operands.iter().any(|o| !o.is_empty() && o.iter().zip(&words).all(|(o, w)| o.eq_ignore_ascii_case(w)))
    }
}

/// The part of the program, as far as COPY in an entry of data differs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Section {
    /// Also the start: a copybook can be read alone.
    #[default]
    Data,
    Report,
    Screen,
    Other,
}

/// The sentence which is being read, in runs: what stands between spaces.
#[derive(Clone, Debug, Default)]
pub(super) struct Sentence {
    /// The tokens of the first three runs.
    runs: [Vec<TokenRef>; 3],
    count: usize,
    is_open: bool,
    /// After a period, which ends the sentence unless a word follows at once, as in 1.77.
    after_period: bool,
    /// How many sentences ended.
    ended: usize,
    /// The text of the open or last run, and of the one before it.
    word: String,
    before: String,
    section: Section,
}

impl Sentence {
    /// Takes the next data. Whether it is a token of the first two runs.
    fn see(&mut self, d: &Data) -> bool {
        let Data::Token(t) = d else { return false };
        if t.has_tag(Tag::SKIPPED) || t.has_tag(Tag::COMMENT) {
            return false;
        }
        if t.has_tag(Tag::END_OF_LINE) {
            self.space();
            return false;
        }
        if !t.has_tag(Tag::PROGRAM_TEXT_AREA) {
            return false;
        }
        match t.text().trim() {
            "" => self.space(),
            "," | ";" => self.close(),
            "." => {
                self.close();
                self.after_period = true;
            }
            _ => {
                self.after_period = false;
                if !self.is_open {
                    self.is_open = true;
                    self.count += 1;
                    self.before = std::mem::take(&mut self.word);
                }
                self.word.push_str(&t.text().to_ascii_uppercase());
                if let Some(run) = self.runs.get_mut(self.count - 1) {
                    run.push(t.clone());
                }
                return self.count <= 2;
            }
        }
        false
    }

    /// Takes the next data of a member. Whether its start was read.
    pub(super) fn begins_with(&mut self, d: &Data) -> bool {
        self.see(d);
        self.has_start()
    }

    fn space(&mut self) {
        self.close();
        if self.after_period {
            self.end();
        }
    }

    /// The run ends.
    fn close(&mut self) {
        if !std::mem::replace(&mut self.is_open, false) {
            return;
        }
        match (self.word.as_str(), self.before.as_str()) {
            ("SECTION", "REPORT") => self.section = Section::Report,
            ("SECTION", "SCREEN") => self.section = Section::Screen,
            ("SECTION", "FILE" | "WORKING-STORAGE" | "LOCAL-STORAGE" | "THREAD-LOCAL-STORAGE" | "OBJECT-STORAGE" | "LINKAGE" | "COMMUNICATION") => self.section = Section::Data,
            ("DIVISION", before) => self.section = if before == "DATA" { Section::Data } else { Section::Other },
            // Its period can be missing.
            ("END-EXEC", _) => self.end(),
            _ => {}
        }
    }

    fn end(&mut self) {
        self.runs.iter_mut().for_each(Vec::clear);
        (self.count, self.after_period) = (0, false);
        self.ended += 1;
    }

    fn run(&self, i: usize) -> String {
        self.runs[i].iter().map(|t| t.text()).collect()
    }

    fn level(&self) -> Option<String> {
        Some(self.run(0)).filter(|r| !r.is_empty() && r.bytes().all(|b| b.is_ascii_digit()))
    }

    /// The second run, if it is a name: not one word which the dialect reserves, as FILLER, PIC and REDEFINES.
    fn name(&self, dialect: &Dialect) -> Option<String> {
        let is_reserved = |t: &TokenRef| dialect.reserves(t.text()) == Some(true) || t.text().eq_ignore_ascii_case("FILLER");
        let is_name = !matches!(&self.runs[1][..], [one] if is_reserved(one));
        Some(self.run(1)).filter(|r| !r.is_empty() && is_name)
    }

    fn has(&self, i: usize, word: &str) -> bool {
        self.run(i).eq_ignore_ascii_case(word)
    }

    /// Whether the start of an entry was read: its first two runs, or as many as there are, or one which is no level.
    fn has_start(&self) -> bool {
        !self.is_open && (self.count >= 2 || self.count == 1 && (self.after_period || self.level().is_none()))
    }

    /// Whether the first word of the sentence behind the one which was open at the start was read.
    fn has_next_word(&self) -> bool {
        self.ended > 0 && (self.count > 1 || self.count == 1 && !self.is_open)
    }
}

const TURNED_OFF: &str = "write $SET NOOLDCOPY before the entry and $SET OLDCOPY behind it";

/// A stage behind the first `Replacing`, as REPLACING is matched on the text of the library, so before the name changes (General
/// Rules for Format 1 of cmh1742952254017). It takes the level-number and the name of the member away.
pub struct OldCopy {
    source: Box<dyn Source>,
    unseen: Unseen,
    dialect: Dialect,
    /// What was read ahead.
    queue: VecDeque<Data>,
    /// The entry which the text is in.
    entry: Sentence,
    refused: Vec<String>,
    /// The file and line of each.
    not_done: Vec<(Option<String>, i32)>,
}

impl OldCopy {
    pub fn new(source: Box<dyn Source>, dialect: Dialect) -> OldCopy {
        OldCopy { source, unseen: Unseen::default(), dialect, queue: VecDeque::new(), entry: Sentence::default(), refused: Vec::new(), not_done: Vec::new() }
    }

    /// The COPY statements in an entry which are not done, at most one text for each: a program with them is not executed.
    pub fn refused(&self) -> &[String] {
        &self.refused
    }

    /// The file and line of each of [`OldCopy::refused`].
    pub fn lines_not_done(&self) -> &[(Option<String>, i32)] {
        &self.not_done
    }

    /// The data at this place behind what was handed on.
    fn ahead(&mut self, i: usize) -> Option<&Data> {
        while self.queue.len() <= i {
            self.queue.push_back(self.source.next()?);
        }
        self.queue.get(i)
    }

    fn nxt1(&mut self) -> Option<Data> {
        loop {
            let d = match self.queue.pop_front() {
                Some(d) => d,
                None => self.source.next()?,
            };
            if d.as_custom::<Mark>().is_some() {
                // The start of a member is taken with its COPY statement, below.
                continue;
            }
            if let Data::Tree(t) = &d {
                let is_copy = t.is_node_named("copyStatement") && t.is_applied();
                if is_copy && self.ahead(0).is_some_and(|next| matches!(next.as_custom::<Mark>(), Some(Mark::Start { .. }))) {
                    let start = self.queue.pop_front().expect("it was looked at");
                    if let Some(m) = start.as_custom::<Mark>() {
                        let before = self.refused.len();
                        self.member(m);
                        if self.refused.len() > before {
                            self.not_done.extend(t.start_position().map(|p| (p.resource_name().map(str::to_string), p.linenumber)));
                        }
                    }
                }
                if let Some(directive) = as_directive(t).filter(|_| self.dialect.follows_directives_in_source()) {
                    self.dialect = self.dialect.with_directives([directive]);
                }
            }
            self.entry.see(&d);
            return Some(d);
        }
    }

    /// The text of a member begins: if it is in an entry, the first two words of the member go.
    fn member(&mut self, mark: &Mark) {
        let Mark::Start { name: member, place, phrases, begin } = mark else { return };
        let Some(level) = self.entry.level().filter(|_| self.entry.section != Section::Other) else { return };

        // The start of the member.
        let mut start = Sentence::default();
        let mut words = Vec::new();
        let mut copied = None;
        let mut i = 0;
        while !start.has_start() {
            let Some(d) = self.ahead(i) else { break };
            if d.as_custom::<Mark>().is_some() {
                start.close();
                break;
            }
            copied = statement_which_copied(d);
            if copied.is_some() {
                break;
            }
            if start.see(d) {
                words.push(i);
            }
            i += 1;
        }
        let is_entry = start.level().is_some() && start.name(&self.dialect).is_some();

        if let Some((why, write, is_point)) = self.refusal(&level, phrases, &begin.borrow(), &start, copied, i) {
            let place = format!("not supported: COPY {member} with OLDCOPY, at {place}: {why}; {write}");
            self.refused.push(match is_point {
                false => place,
                true => match registry().decide("UDI031", &Policy::all(self.dialect.level_of_condition_point("UDI031"))) {
                    Decision::Refuse(r) => r.with(&place),
                    Decision::Accept { notice, .. } => unreachable!("{} has no value to accept", notice.code),
                },
            });
        }
        if is_entry {
            words.iter().rev().for_each(|&i| _ = self.queue.remove(i));
        }
    }

    /// Why the COPY in an entry of this level is refused, what to write, and whether it is a point no page settles (R1 to R11
    /// of design/mf-oldcopy.md). `begin`: the start of the member before its replacements; `start`: the start of the member, up to the place `next`; `copied`: the statement in it by
    /// which another text was copied.
    fn refusal(&mut self, level: &str, phrases: &Phrases, begin: &Sentence, start: &Sentence, copied: Option<String>, next: usize) -> Option<(String, String, bool)> {
        let (entry, dialect) = (&self.entry, self.dialect);
        let name_of_member = start.name(&dialect);
        // What takes the start of the entry of the member away without OLDCOPY: nothing, if the member goes on with the entry.
        let what = match &name_of_member {
            Some(_) => "the level-number and the data-name",
            None if start.has(1, "FILLER") => "the level-number and FILLER",
            None => "the level-number",
        };
        let without = match (start.level(), &name_of_member) {
            (None, _) => TURNED_OFF.to_string(),
            _ if phrases.other_names => format!("{TURNED_OFF}, and take {what} out of the copybook"),
            (Some(level), Some(name)) if !phrases.replacing => format!("{TURNED_OFF}, and REPLACING =={level} {name}== BY == == in the COPY"),
            _ => format!("{TURNED_OFF}, and take {what} of the copybook away with REPLACING"),
        };
        let number = |level: &str| level.trim_start_matches('0').to_string();
        let is_record = |level: &str| matches!(number(level).as_str(), "1" | "77");
        let point = |why: String, write: String| Some((why, write, true));

        // The entry before COPY.
        if !is_record(level) {
            return point(format!("no page tells whether it replaces an entry of level {level} or goes on with it"), without);
        }
        if entry.section == Section::Screen {
            return point("it is in the Screen Section, and the pages tell it of data descriptions".into(), without);
        }
        if entry.section == Section::Report {
            return Some(("a report group, not yet".into(), without, false));
        }
        if entry.count == 1 || entry.count == 2 && entry.has(1, "FILLER") {
            return point(
                format!("the entry of level {level} before it has no data-name"),
                format!("give the entry a data-name, or, if the copybook goes on with the entry, {TURNED_OFF}"),
            );
        }
        let name = entry.name(&dialect);
        if entry.has(2, "REDEFINES") || name.is_none() && entry.has(1, "REDEFINES") {
            return point("the entry before it has REDEFINES, and no page tells whether that stays when the entry is replaced".into(), without);
        }
        let Some(name) = name.filter(|_| entry.count == 2) else {
            return point("the entry before it has more than its level-number and its data-name".into(), without);
        };

        // The start of the member.
        if let Some(statement) = copied {
            return point(format!("the copybook begins with {statement}, not with an entry"), "name the copybook which it copies in the COPY of the entry".into());
        }
        let Some(first) = start.level() else {
            let after = if phrases.replacing { "after REPLACING " } else { "" };
            let why = match start.run(0) {
                word if word.is_empty() => format!("{after}the copybook has no data description entry"),
                word => format!("{after}the copybook begins with {word}, not with a data description entry"),
            };
            let phrase = if phrases.take_entry(begin) { "leave out the phrase which takes the level-number and the data-name away, as OLDCOPY does that; " } else { "" };
            return point(why, format!("{phrase}let the copybook begin with the entry, or, if it goes on with the entry before COPY, {TURNED_OFF}"));
        };
        if !is_record(&first) {
            return point(
                format!("the copybook begins with an entry of level {first}, not 01 or 77"),
                format!("write 01 {name} with a period before COPY, if the entries of the copybook are below it"),
            );
        }
        if number(level) != number(&first) && self.has_items_below(start, next) {
            return point(format!("the entry has level {level}, that of the copybook {first} and items below it"), "give both level 01".into());
        }
        if name_of_member.is_none() {
            return point("the first entry of the copybook has no data-name".into(), without);
        }
        None
    }

    /// Whether the entry behind the first one of the member has a level from 02 to 49, also where it is behind the COPY.
    fn has_items_below(&mut self, start: &Sentence, mut next: usize) -> bool {
        let mut rest = start.clone();
        while !rest.has_next_word() {
            let Some(d) = self.ahead(next) else { break };
            rest.see(d);
            next += 1;
        }
        rest.ended > 0 && rest.level().and_then(|l| l.parse::<u32>().ok()).is_some_and(|l| (2..=49).contains(&l))
    }
}

/// The statement by which other text was copied where it stands: COPY, EXEC SQL INCLUDE, -INC and ++INCLUDE.
fn statement_which_copied(d: &Data) -> Option<String> {
    let Data::Tree(t) = d else { return None };
    let text = |t: &Tree| t.all_text().split_whitespace().collect::<Vec<_>>().join(" ").trim_end_matches('.').to_string();
    if matches!(t.name(), Some("copyStatement" | "execSqlIncludeStatement")) && t.is_applied() {
        return Some(text(t));
    }
    let directive = as_directive(t)?;
    let include = library_include(&directive)?;
    include.copybook().is_some().then(|| text(&include))
}

impl Source for OldCopy {
    fn next(&mut self) -> Option<Data> {
        match self.unseen.pop() {
            Some(d) => Some(d),
            None => self.nxt1(),
        }
    }

    fn unshift(&mut self, data: Data) {
        self.unseen.push(data)
    }

    fn close(&mut self) {
        self.source.close()
    }

    fn inner(&mut self) -> Option<&mut dyn Source> {
        Some(self.source.as_mut())
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
