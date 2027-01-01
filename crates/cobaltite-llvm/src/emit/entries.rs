//! [MF] CALL of an entry point which an ENTRY statement sets (HRLHLHPDF902 of Visual COBOL 11.0), as
//! the interpreter's `call_entry` does it. The function of the program, `@p<i>`, starts at the
//! entry point `k` when it gets `-2 - k` as `%declarative`, through the block `entering`; the
//! runtime checks that the program was called before (HRPGRHPROG03), with
//! `cobaltite_runtime::programs`, which the interpreter goes by too.

use cobaltite_ir::{BlockId, Convention, Program, Returning};

use super::{CallArguments, Gen};

/// What `%declarative` is for a call of entry point `k`.
pub(super) fn entering_value(k: usize) -> i32 {
    -2 - k as i32
}

impl Gen<'_> {
    /// A CALL of entry point `k` of program `id`; `is_literal`: its name is known when it is compiled. The
    /// arguments are those of the USING of the ENTRY.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn call_entry(&mut self, id: usize, k: usize, is_literal: bool, arguments: &[cobaltite_ir::Argument], returning: Option<&Returning>, convention: Convention, then: &str) {
        // [MF] The call convention 1024: an ENTRY with RETURNING is refused.
        let with_first = match self.returning_first(id, false, is_literal, convention, arguments, returning) {
            Ok(all) => all,
            Err(text) => return self.fail(&text),
        };
        let (arguments, returning) = match &with_first {
            Some(all) => (all.arguments.as_slice(), all.returning(returning)),
            None => (arguments, returning),
        };
        self.line(format!("call void @cbl_entered(ptr %ctx, i32 {id}, i32 {k})"));
        self.entry_called = Some(k);
        self.calls_literal = is_literal;
        self.call_found_to(id, true, true, CallArguments::Arguments(arguments), returning, then);
    }

    /// [MF] The points UCA066 and UCA067, if two of the `arguments` for one parameter are two storages, as the interpreter's
    /// `asks_for_storages`. If a level accepts the point, whose warning compiled programs cannot give, a CALL by a literal
    /// (`is_literal`) with two storages which are known to differ is not compiled. False if the CALL ends the run in any case:
    /// then the code after this is not reached.
    pub(super) fn asks_for_storages(&mut self, ask: &cobaltite_ir::Ask, arguments: &[cobaltite_ir::Argument], called: &str, is_literal: bool, is_function: bool) -> bool {
        let text = match &ask.decision {
            Err(text) => text.clone(),
            Ok(notice) => {
                let what = match is_function {
                    true => format!(
                        "a reference to the function {called} which gives one parameter two storages: {} is accepted, which compiled programs do not \
                         follow yet, as they cannot give its warning",
                        notice.code
                    ),
                    false => format!(
                        "a CALL of {called} which gives one parameter two storages: {} is accepted, which compiled programs do not follow yet, as they \
                         cannot give its warning",
                        notice.code
                    ),
                };
                if ask.is_known && is_literal {
                    self.refuse(&what);
                }
                format!("not supported in a compiled program yet: {what}")
            }
        };
        if ask.is_known || ask.second.is_none() {
            self.fail(&text);
            return false;
        }
        let second = ask.second.expect("known or Some");
        // Null for a parameter of this program which was omitted.
        let [first, second] = [ask.first, second].map(|i| match arguments[i].passing {
            cobaltite_ir::Passing::Omitted => "null".to_string(),
            _ => self.argument(&arguments[i]).0,
        });
        let (same, other) = (self.label(), self.label());
        let is_same = self.value();
        self.line(format!("{is_same} = icmp eq ptr {first}, {second}"));
        self.line(format!("br i1 {is_same}, label %{same}, label %{other}"));
        self.start(&other);
        self.fail(&text);
        self.start(&same);
        true
    }

    /// Before what a CALL of a name which no program has does next: the entry point which the name
    /// in `name` stands for, if there is one, which is found when the CALL is executed. Goes on in
    /// a new block if there is none.
    pub(super) fn call_entry_named(&mut self, name: &str, len: &str, arguments: &[cobaltite_ir::Argument], returning: Option<&Returning>, convention: Convention, then: BlockId) {
        let all = cobaltite_runtime::programs::entry_points(self.programs);
        if all.is_empty() {
            return;
        }
        let program = self.alloca("i32");
        let k = self.call("i32", "cbl_find_entry", &format!("ptr %ctx, i32 {}, ptr {name}, i64 {len}, i1 true, ptr {program}", self.program));
        let id = self.value();
        self.line(format!("{id} = load i32, ptr {program}"));
        // The program and the entry point in one number.
        let both = self.value();
        let count = self.programs.iter().map(|p| p.entries.len()).max().unwrap_or(0) as i64;
        self.line(format!("{both} = mul i32 {id}, {count}"));
        let which = self.value();
        self.line(format!("{which} = add i32 {both}, {k}"));
        let labels: Vec<String> = all.iter().map(|_| self.label()).collect();
        let cases: String = all.iter().zip(&labels).map(|((i, k), l)| format!(" i32 {}, label %{l}", *i as i64 * count + *k as i64)).collect();
        let (missing, found) = (self.label(), self.label());
        let is_none = self.value();
        self.line(format!("{is_none} = icmp slt i32 {k}, 0"));
        self.line(format!("br i1 {is_none}, label %{missing}, label %{found}"));
        self.start(&found);
        self.line(format!("switch i32 {which}, label %{missing} [{cases} ]"));
        for ((i, k), label) in all.into_iter().zip(labels) {
            self.start(&label);
            self.call_entry(i, k, false, arguments, returning, convention, &format!("b{then}"));
        }
        self.start(&missing);
    }

    /// The block `entering`, which goes to the entry point which the call is for, or else to
    /// `first`; none if the program has no entry points.
    pub(super) fn entering(&mut self, p: &Program, first: &str) -> Option<String> {
        if p.entries.is_empty() {
            return None;
        }
        self.start("entering");
        let cases: String = p.entries.iter().enumerate().map(|(k, e)| format!(" i32 {}, label %b{}", entering_value(k), e.start)).collect();
        self.line(format!("switch i32 %declarative, label %{first} [{cases} ]"));
        Some("entering".to_string())
    }
}
