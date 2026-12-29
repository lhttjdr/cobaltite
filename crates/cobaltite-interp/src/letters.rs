//! [MF] The two readings of a program name without quotation marks with CASE: the point UCA082, `cobaltite_runtime::letters`
//! (design/mf-names-of-programs.md).

use cobaltite_ir::{CallLetters, Operand};
use cobaltite_runtime::letters::{self, Goes, Reading, Wanted};
use cobaltite_runtime::programs::By;
use cobaltite_runtime::Kind;

use crate::{Machine, Problem, Result1};

impl Machine<'_> {
    /// The reading by which names are looked for: the one settled, else that they are as they are written, by which nothing is in doubt then.
    pub(crate) fn reading(&self) -> Reading {
        self.letters.get().unwrap_or(Reading::AsWritten)
    }

    /// The name which a CALL has by that reading.
    pub(crate) fn called_by(&self, name: String, letters: Option<&CallLetters>) -> String {
        match letters.and_then(|l| l.name_in_capitals.as_ref()).filter(|_| self.reading() == Reading::InCapitals) {
            Some(c) => c.name.clone(),
            None => name,
        }
    }

    /// Whether the statement goes on, and the reading which is settled then. Changes nothing.
    fn judged(&self, wanted: &Wanted, has_phrase: bool) -> (Goes, Option<Reading>) {
        let mut settled = self.letters.get();
        let program = &self.programs[self.current.program];
        let is_open = self.has_open_names || wanted.in_capitals.is_some();
        // [GC] Its own routine is before a program of the user.
        if !is_open || cobaltite_rules::libraries::is_before_programs(program.library, wanted.name) {
            return (Goes::By(self.reading()), settled);
        }
        let goes = match letters::look(self.programs, &program.rules, self.current.program, wanted, settled) {
            Err(doubt) => Goes::Point(doubt),
            Ok(look) => {
                // One which is running was not cancelled either.
                let is_entered = |id| self.has_available_entries(id);
                // With a description of the input a name of which it does not tell ends the run in spite of the phrase (`Calls::next`).
                let goes_on = has_phrase && self.described.is_none() || self.answers(wanted.name);
                letters::judge(&look, wanted.by, goes_on, is_entered, &mut settled)
            }
        };
        (goes, settled)
    }

    /// Before a statement looks for the program which it names: settles the reading, or ends the run with the point. Gives whether the
    /// statement does anything.
    pub(crate) fn settles(&self, wanted: &Wanted, has_phrase: bool) -> Result1<bool> {
        let (goes, mut settled) = self.judged(wanted, has_phrase);
        if let Goes::Point(doubt) = goes {
            let rules = &self.programs[self.current.program].rules;
            let text = letters::text(self.programs, rules, self.current.program, wanted, doubt, None);
            letters::accepted(doubt, &text, self.policy(), &mut settled).map_err(Problem::Text)?;
        }
        self.letters.set(settled);
        Ok(goes != Goes::Skips)
    }

    /// The same for a CALL of a name, not through a pointer.
    pub(crate) fn settles_call(&self, program: &Operand, has_phrase: bool, letters: Option<&CallLetters>) -> Result1<()> {
        if !self.names_open(program, letters) {
            return Ok(());
        }
        let name = self.name_of_program(program)?;
        self.settles(&self.wanted(&name, program, letters), has_phrase).map(|_| ())
    }

    /// Before the CALL: sets the reading which it settles or takes. Whether it ends the run with the point, before anything asks for its
    /// arguments, as for a routine, which asks for them itself.
    pub(crate) fn ends_at_letters(&self, program: &Operand, has_phrase: bool, letters: Option<&CallLetters>) -> bool {
        if !self.names_open(program, letters) {
            return false;
        }
        let Ok(name) = self.name_of_program(program) else { return false };
        let (goes, settled) = self.judged(&self.wanted(&name, program, letters), has_phrase);
        let is_point = matches!(goes, Goes::Point(_));
        self.letters.set(if is_point { Some(Reading::AsWritten) } else { settled });
        is_point && !letters::is_accepted(self.policy())
    }

    fn names_open(&self, program: &Operand, letters: Option<&CallLetters>) -> bool {
        let is_pointer = matches!(program, Operand::Item(p) if matches!(&*p.kind, Kind::Pointer(_)));
        !is_pointer && (self.has_open_names || letters.is_some())
    }

    fn wanted<'n>(&self, name: &'n str, program: &Operand, letters: Option<&'n CallLetters>) -> Wanted<'n> {
        Wanted { name, in_capitals: letters.and_then(|l| l.name_in_capitals.as_ref()), by: By::Call, is_dynamic: self.is_dynamic(program) }
    }

    /// Whether something else than a program answers a CALL of this name.
    pub(crate) fn answers(&self, name: &str) -> bool {
        let program = &self.programs[self.current.program];
        let is_extension = self.programs.iter().any(|p| matches!(&p.unit, cobaltite_ir::Unit::Class { name: n, extends: Some(_), .. } if *n == name.to_lowercase()));
        let answering = crate::description::given::Answering {
            library: program.library,
            description: self.described.as_ref().map(|d| &*d.description),
            has_case: program.rules.program_names.has_case(),
            is_oracle: program.oracle.is_some(),
            is_unit_test: self.unit_test,
            has_mq: self.mq.is_some(),
        };
        is_extension || answering.answers(name)
    }

    /// Before the arguments of a CALL are compared with what answers it: whether its call prototype counts, which has its name by one
    /// reading alone. The CALL is only made with it yet.
    pub(crate) fn counts_prototype(&self, program: &Operand, letters: Option<&CallLetters>) -> Result1<()> {
        let Some(prototype) = letters.and_then(|l| l.prototype.as_ref()) else { return Ok(()) };
        let name = self.name_of_program(program)?;
        let wanted = self.wanted(&name, program, letters);
        let mut settled = self.letters.get();
        if let Ok(Some(doubt)) = letters::judge_prototype(prototype.counts, settled) {
            let rules = &self.programs[self.current.program].rules;
            let text = letters::text(self.programs, rules, self.current.program, &wanted, doubt, Some((&prototype.name, &prototype.in_capitals)));
            letters::accepted(doubt, &text, self.policy(), &mut settled).map_err(Problem::Text)?;
            self.letters.set(settled);
        }
        letters::judge_prototype(prototype.counts, settled)
            .map(|_| ())
            .map_err(|()| Problem::Text(letters::without_prototype(&name, &prototype.name, &prototype.in_capitals, prototype.counts)))
    }

    /// Whether the program of this name is executing, for the message `method` of an entryCallback: the point where the answer depends on the
    /// reading.
    pub(crate) fn is_name_executing(&self, method: &str, name: &str) -> Result1<bool> {
        let current = self.current.program;
        let rules = &self.programs[current].rules;
        let wanted = Wanted { name, in_capitals: None, by: By::Call, is_dynamic: true };
        let ask = |settled| letters::is_executing(self.programs, rules, current, &wanted, settled, |id| self.is_active(id));
        let answer = match ask(self.letters.get()) {
            Ok(answer) => answer,
            Err(doubt) => {
                let text = letters::text_of_message(method, &letters::text(self.programs, rules, current, &wanted, doubt, None));
                let mut settled = None;
                letters::accepted(doubt, &text, self.policy(), &mut settled).map_err(Problem::Text)?;
                self.letters.set(settled);
                ask(settled).expect("it is settled")
            }
        };
        answer.ok_or_else(|| Problem::Text(cobaltite_runtime::programs::several_programs(name)))
    }
}
