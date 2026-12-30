//! [MF] The two readings of a program name without quotation marks with CASE: the point UCA082, `cobaltite_runtime::letters`, as
//! `letters.rs` of the interpreter has it (design/mf-names-of-programs.md).

use cobaltite_runtime::letters::{self, Goes, Reading, Wanted};
use cobaltite_runtime::programs::By;

use crate::{bytes, Ctx};

impl Ctx {
    /// The reading by which names are looked for: the one settled, else that they are as they are written.
    pub(crate) fn reading(&self) -> Reading {
        self.letters.unwrap_or(Reading::AsWritten)
    }

    fn judged(&self, caller: u32, wanted: &Wanted, has_phrase: bool) -> (Goes, Option<Reading>) {
        let mut settled = self.letters;
        let program = &self.meta.programs[caller as usize];
        let is_open = self.has_open_names || wanted.in_capitals.is_some();
        if !is_open || cobaltite_rules::libraries::is_before_programs(program.library, wanted.name) {
            return (Goes::By(self.reading()), settled);
        }
        let goes = match letters::look(&self.meta.programs, &program.rules, caller as usize, wanted, settled) {
            Err(doubt) => Goes::Point(doubt),
            Ok(look) => {
                let is_entered = |id: usize| self.active[id] > 0 || self.called[id] && !self.renew[id];
                // With a description of the input a name of which it does not tell ends the run in spite of the phrase (`Calls::next`).
                let goes_on = has_phrase && self.described.is_none() || self.answers(caller, wanted.name);
                letters::judge(&look, wanted.by, goes_on, is_entered, &mut settled)
            }
        };
        (goes, settled)
    }

    /// Before a statement looks for the program which it names: settles the reading, or ends the run with the point. Gives whether the
    /// statement does anything.
    pub(crate) fn settles(&mut self, caller: u32, wanted: &Wanted, has_phrase: bool) -> bool {
        let (goes, mut settled) = self.judged(caller, wanted, has_phrase);
        if let Goes::Point(doubt) = goes {
            let program = &self.meta.programs[caller as usize];
            let text = letters::text(&self.meta.programs, &program.rules, caller as usize, wanted, doubt, None);
            if let Err(text) = letters::accepted(doubt, &text, &program.unspecified, &mut settled) {
                self.fail(&text);
            }
        }
        self.letters = settled;
        goes != Goes::Skips
    }

    /// Sets the reading which the CALL settles or takes. Whether it ends the run with the point.
    pub(crate) fn foresees_call(&mut self, caller: u32, wanted: &Wanted, has_phrase: bool) -> bool {
        let (goes, settled) = self.judged(caller, wanted, has_phrase);
        let is_point = matches!(goes, Goes::Point(_));
        self.letters = if is_point { Some(Reading::AsWritten) } else { settled };
        is_point && !letters::is_accepted(&self.meta.programs[caller as usize].unspecified)
    }

    /// Whether something else than a program answers a CALL of this name.
    pub(crate) fn answers(&self, caller: u32, name: &str) -> bool {
        let program = &self.meta.programs[caller as usize];
        let lower = name.to_lowercase();
        let is_extension = self.meta.programs.iter().any(|p| matches!(&p.unit, crate::UnitMeta::Class { name: n, extends: Some(_), .. } if *n == lower));
        let answering = cobaltite_description::given::Answering {
            library: program.library,
            description: self.described.as_ref().map(|d| &d.description),
            has_case: program.rules.program_names.has_case(),
            is_oracle: program.is_oracle,
            is_unit_test: self.unit.is_some(),
            has_mq: self.mq.is_some(),
        };
        is_extension || answering.answers(name)
    }

    /// Whether the program of this name is executing, for the message `method` of an entryCallback: the point where the answer depends on the
    /// reading.
    pub(crate) fn is_name_executing(&mut self, caller: u32, method: &str, name: &str) -> bool {
        let wanted = Wanted { name, in_capitals: None, by: By::Call, is_dynamic: true };
        let ask = |ctx: &Ctx, settled| {
            let programs = &ctx.meta.programs;
            letters::is_executing(programs, &programs[caller as usize].rules, caller as usize, &wanted, settled, |id| ctx.active[id] > 0)
        };
        let answer = match ask(self, self.letters) {
            Ok(answer) => answer,
            Err(doubt) => {
                let program = &self.meta.programs[caller as usize];
                let text = letters::text_of_message(method, &letters::text(&self.meta.programs, &program.rules, caller as usize, &wanted, doubt, None));
                let mut settled = None;
                if let Err(text) = letters::accepted(doubt, &text, &program.unspecified, &mut settled) {
                    self.fail(&text);
                }
                self.letters = settled;
                ask(self, settled).expect("it is settled")
            }
        };
        match answer {
            Some(is) => is,
            None => self.fail(&cobaltite_runtime::programs::several_programs(name)),
        }
    }
}

/// Before a CALL by a literal whose readings do not agree, in program `caller`: whether the name is as it is written (1) or in capitals (2).
/// The run can end here with the point. `which`: its number in [`crate::Meta::letters`].
///
/// # Safety
///
/// `name` has `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cbl_letters(ctx: &mut Ctx, caller: u32, name: *const u8, len: u64, which: u32) -> i32 {
    let library = ctx.meta.programs[caller as usize].library;
    let name = ctx.name_as_in_item(bytes(name, len), library, |_| "the name of the program".to_string());
    let of = ctx.meta.letters[which as usize].clone();
    ctx.settles(caller, &Wanted { name: &name, in_capitals: of.in_capitals.as_ref(), by: By::Call, is_dynamic: of.is_dynamic }, of.has_phrase);
    match ctx.reading() {
        Reading::AsWritten => 1,
        Reading::InCapitals => 2,
    }
}

/// Before the arguments of such a CALL are compared with what answers it: whether its call prototype counts, which has its name by one
/// reading alone. `is_found`: a program or an entry point answers; else a routine or the description of the input can.
///
/// # Safety
///
/// `name` has `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cbl_counts_prototype(ctx: &mut Ctx, caller: u32, name: *const u8, len: u64, which: u32, is_found: bool) {
    let library = ctx.meta.programs[caller as usize].library;
    let name = ctx.name_as_in_item(bytes(name, len), library, |_| "the name of the program".to_string());
    let of = ctx.meta.letters[which as usize].clone();
    let Some((counts, prototype, capitals)) = of.prototype.filter(|_| is_found || ctx.answers(caller, &name)) else { return };
    let mut settled = ctx.letters;
    if let Ok(Some(doubt)) = letters::judge_prototype(counts, settled) {
        let program = &ctx.meta.programs[caller as usize];
        let wanted = Wanted { name: &name, in_capitals: of.in_capitals.as_ref(), by: By::Call, is_dynamic: of.is_dynamic };
        let text = letters::text(&ctx.meta.programs, &program.rules, caller as usize, &wanted, doubt, Some((&prototype, &capitals)));
        if let Err(text) = letters::accepted(doubt, &text, &program.unspecified, &mut settled) {
            ctx.fail(&text);
        }
        ctx.letters = settled;
    }
    if letters::judge_prototype(counts, settled).is_err() {
        ctx.fail(&letters::without_prototype(&name, &prototype, &capitals, counts));
    }
}
