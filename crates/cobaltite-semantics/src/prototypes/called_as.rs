//! [MF] CALL of a program prototype (`PROGRAM-ID. X IS PROTOTYPE.`, HRLHLHPDFX02) or of a contained program by its header:
//! format 2 of CALL (HRLHLHPDF804), `CALL [name AS] {program-prototype-name | NESTED}`.
//!
//! - The name is in a program-specifier of the Repository paragraph, and stands for the program or a containing one which has it, or
//!   for a program prototype or a program before this one in the source (HRLHLHPDF206). The external repository is not read.
//! - NESTED is for a contained or a common program, whose own header counts.
//! - A phrase counts for all the arguments in it. Without one an argument is BY VALUE as the parameter is, else BY REFERENCE
//!   if it can be changed, else BY CONTENT.
//! - The numbers of arguments and parameters can differ (HRLHLHPDF620S001, HRLHLHPDF804): arguments without a parameter are ignored,
//!   and a program which refers to a parameter without an argument ends where it does.
//! - What else does not conform to the header is an error of the syntax or the conformance rules (HRLHLHPDF620S002 to S008), at
//!   every level. BY CONTENT the argument is moved, or computed, into what is described as the parameter (HRLHLHDPF602; for NESTED
//!   lhpdf602 of Server Express 4.0 SP2, as HRLHLHDPF602 leaves it out).

use super::*;

/// What tells how the program is called.
pub(super) enum As {
    /// The program prototype or program of this name.
    Named(Rc<Tree>),
    /// The contained or common program which the literal names.
    Nested,
}

/// An argument, with the phrase of its group.
struct InPhrase {
    node: Rc<Tree>,
    phrase: Option<Passing>,
}

/// Whether a CALL of the program can be of this format: one with AS or NESTED, or one of a name of the Repository paragraph.
pub(super) fn is_used(model: &Model, id: ProgramId) -> bool {
    let mut calls = Vec::new();
    calls_of(&model.programs[id].node, &mut calls);
    let by_name = |call: &Rc<Tree>| call.child_named("programName").is_some_and(|n| n.has_child("identifier"));
    calls.iter().any(|c| c.has_child("programPrototypeName") || has_nested(c)) || calls.iter().any(by_name) && !specifiers(model, id).is_empty()
}

fn has_nested(call: &Rc<Tree>) -> bool {
    call.child_tokens().iter().any(|t| t.text().trim().eq_ignore_ascii_case("NESTED"))
}

/// The names in the program-specifiers of the program and of those which contain it, with the literal after AS.
fn specifiers(model: &Model, id: ProgramId) -> Vec<(String, Option<String>)> {
    fn collect(p: &Program, node: &Rc<Tree>, out: &mut Vec<(String, Option<String>)>) {
        for c in node.children().iter().filter(|c| c.is_node() && !is_unit(c)) {
            match c.child_named("programName").filter(|_| c.is_node_named("programSpecifier")) {
                Some(name) => out.push((name_of(&name), c.child_named("literal").and_then(|l| calls::letters_in(p, &text_of(&l))).map(|name| super::system_name(p, name)))),
                None => collect(p, c, out),
            }
        }
    }
    let mut out = Vec::new();
    for i in std::iter::successors(Some(id), |&i| model.programs[i].parent) {
        collect(&model.programs[i], &model.programs[i].node, &mut out);
    }
    out
}

/// The contained program which a CALL of the literal `name` in the program `id` reaches: one directly contained in it, or a common one around
/// it. The letters of its name never count (HRLHLHPDFX02).
pub(super) fn contained(model: &Model, id: ProgramId, name: &str) -> Option<ProgramId> {
    let programs = &model.programs;
    let around: Vec<ProgramId> = std::iter::successors(Some(id), |&i| programs[i].parent).collect();
    let has_name = |i: ProgramId| called(&programs[i]).eq_ignore_ascii_case(name);
    let in_one = |outer: ProgramId| (0..programs.len()).filter(move |&i| programs[i].parent == Some(outer) && !programs[i].is_object);
    let own = in_one(id).find(|&i| has_name(i));
    let common = || around.iter().skip(1).find_map(|&outer| in_one(outer).find(|&i| has_name(i) && calls::is_common(&programs[i]) && (!around.contains(&i) || calls::is_seen_inside(model, &programs[i]))));
    own.or_else(common)
}

/// A group, or an elementary item of category alphanumeric.
fn is_text(item: &DataItem) -> bool {
    match &item.picture {
        _ if item.is_group() => !item.national_group && !item.bit_group,
        Some(p) => p.category == Category::Alphanumeric && item.usage == Usage::Display,
        None => false,
    }
}

/// National or DBCS characters.
fn is_wide(item: &DataItem) -> bool {
    item.national_group || matches!(item.usage, Usage::National | Usage::Display1) || item.picture.as_ref().is_some_and(|p| matches!(p.category, Category::National | Category::NationalEdited | Category::Dbcs))
}

impl Checker<'_> {
    /// How `call` tells the program by its header, if it does.
    pub(super) fn called_as(&self, call: &Rc<Tree>) -> Option<As> {
        if let Some(name) = call.child_named("programPrototypeName") {
            return Some(As::Named(name));
        }
        if has_nested(call) {
            return Some(As::Nested);
        }
        let identifier = call.child_named("programName")?.child_named("identifier")?;
        let (name, target) = calls::named(&self.targets, &identifier)?;
        let Definition::Other(o) = target.definition else { return None };
        (self.model.programs[target.program].others[o].kind == "program").then_some(As::Named(name))
    }

    /// What such a CALL passes, and what is wrong with it, which no level of the policy accepts.
    pub(super) fn compare_as(&self, call: &Rc<Tree>, what: &As) -> (Prototyped, Vec<Finding>) {
        let nothing = |text: String| {
            let prototyped = Prototyped { name: String::new(), program: None, program_in_capitals: None, letters: None, returning_is_first: false, arguments: Vec::new(), returning: None };
            (prototyped, vec![Finding { node: call.clone(), code: None, text }])
        };
        let own = &self.model.programs[self.id];
        if !own.settings.rules.mf_has_call_as() {
            return nothing(
                "not supported: CALL with AS or of a program prototype, which came with Net Express 4.0 and Server Express 4.0 (level 12): the books before do not have this format of CALL (HRLHLHPDF804)".into(),
            );
        }
        let found = match what {
            As::Named(name) => self.definition_named(name),
            As::Nested => self.nested(call),
        };
        let (id, name) = match found {
            Ok(found) => found,
            Err(text) => return nothing(text),
        };
        let s = signature_of_header(self.model, id);
        // Nothing stands before AS.
        let program = match what {
            As::Named(_) if !call.has_child("programPrototypeName") => Some(name.clone()),
            _ => None,
        };
        let program_in_capitals = program.as_ref().and_then(|_| calls::open_capitals(&self.model.programs[id]));
        let mut out = Vec::new();
        if let Some(what) = &s.unknown {
            out.push(Finding { node: call.clone(), code: None, text: format!("not supported: CALL of {name}, as the header of its {} has {what}, which is not followed yet", s.kind) });
        }
        if s.repeated.is_some() {
            out.push(Finding { node: call.clone(), code: None, text: format!("not supported: CALL of {name}, as the header of its {} has REPEATED", s.kind) });
        }
        let (returning_is_first, not_supported) = self.convention(call, &s, &mut out);
        out.extend(not_supported.map(|why| Finding { node: call.clone(), code: None, text: format!("not supported: {why}") }));
        let mut arguments = Vec::new();
        let using = call.child_named("using");
        if let Some(using) = &using {
            if using.children_named("copyStatement").iter().any(|c| !is_copied(c)) {
                let text = format!("not supported: COPY among the arguments of a CALL of {name} by its header, as the copybook was not read");
                out.push(Finding { node: using.clone(), code: None, text });
                return (Prototyped { name, program, program_in_capitals, letters: None, returning_is_first, arguments: Vec::new(), returning: None }, out);
            }
            arguments = self.in_phrases(using, &name, &mut out);
        }
        let mut derived = Vec::new();
        for (i, a) in arguments.iter().enumerate() {
            derived.push(match s.parameters.get(i).filter(|_| s.unknown.is_none()) {
                Some(p) => self.argument_as(a, p, &name, &mut out),
                None => Derived::as_passed(a.phrase.unwrap_or(Passing::Reference)),
            });
        }
        if s.unknown.is_none() {
            self.returning_as(call, &s, &name, &mut out);
        }
        (Prototyped { name, program, program_in_capitals, letters: None, returning_is_first, arguments: derived, returning: None }, out)
    }

    /// The program prototype or program which a program-prototype-name stands for, and the name of the program for the system
    /// (HRLHLHPDF206, HRLHLHPDFX02).
    fn definition_named(&self, node: &Rc<Tree>) -> Result<(ProgramId, String), String> {
        let programs = &self.model.programs;
        let name = name_of(node);
        let Some((_, literal)) = specifiers(self.model, self.id).into_iter().find(|(n, _)| *n == name) else {
            return Err(format!("{name} is used as the name of a program prototype, but no program-specifier of the Repository paragraph has it (HRLHLHPDF804, HRLHLHPDF206)"));
        };
        let around: Vec<ProgramId> = std::iter::successors(Some(self.id), |&i| programs[i].parent).collect();
        // The specifier is ignored then.
        if let Some(&own) = around.iter().find(|&&i| called(&programs[i]) == name) {
            let system = if programs[own].parent.is_none() { outside(&programs[own]) } else { name };
            return Ok((own, system));
        }
        let first = around.last().copied().unwrap_or(self.id);
        let is_it = |&i: &ProgramId| {
            let p = &programs[i];
            p.parent.is_none() && called(p) == name && (p.node.has_child("programPrototype") || p.node.has_child("programDefinition"))
        };
        let (prototypes, definitions): (Vec<ProgramId>, Vec<ProgramId>) = (0..first).filter(is_it).partition(|&i| programs[i].is_prototype());
        let Some(&found) = prototypes.first().or(definitions.first()) else {
            return Err(format!(
                "not supported: CALL of {name}, which no program prototype and no program before this one in the source describes: the external repository, which tells it then (HRLHLHPDF206), is not read"
            ));
        };
        let signature = signature_of_header(self.model, found);
        if prototypes.iter().skip(1).any(|&i| !is_alike(self.model, &signature, &signature_of_header(self.model, i), true)) {
            return Err(format!("not supported: CALL of {name}, which more than one program prototype in this source describes, and not all of them in the same way (HRLHLHPDF206)"));
        }
        let system = outside(&programs[found]);
        match literal {
            Some(l) if l != system && calls::open_capitals(&programs[found]).as_ref() != Some(&l) => Err(format!(
                "not supported: CALL of {name}, whose program-specifier has AS {l}, while the {} in the source is {system} for the system (HRLHLHPDF206, HRLHLHPDFX02)",
                signature.kind
            )),
            _ => Ok((found, system)),
        }
    }

    /// "Literal-1 must be the same as the program-name specified in the Program-ID paragraph of a common program ... or of a
    /// program that is directly contained in the calling program" (HRLHLHPDF804).
    fn nested(&self, call: &Rc<Tree>) -> Result<(ProgramId, String), String> {
        let programs = &self.model.programs;
        if !programs[self.id].node.has_child("programDefinition") {
            return Err("CALL ... AS NESTED can only be in a program (HRLHLHPDF804)".into());
        }
        let literal = call.child_named("programName").filter(|n| !n.has_child("concatenatedLiteral")).and_then(|n| n.child_named("alphanumericLiteral"));
        let Some(name) = literal.and_then(|l| calls::name_in(&programs[self.id], &text_of(&l))) else {
            return Err("CALL ... AS NESTED needs a literal before AS, the name of a contained or common program (HRLHLHPDF804)".into());
        };
        match contained(self.model, self.id, &name) {
            Some(found) => Ok((found, name)),
            None => Err(format!("{name} before AS NESTED is neither a program directly contained in {} nor a common program which it can call (HRLHLHPDF804)", programs[self.id].name)),
        }
    }

    /// The arguments with the phrases which they are in.
    fn in_phrases(&self, using: &Rc<Tree>, name: &str, out: &mut Vec<Finding>) -> Vec<InPhrase> {
        let mut all = Vec::new();
        for group in using.children().iter().filter(|c| c.is_node()) {
            let phrase = match group.name().unwrap_or_default() {
                "byValue" => Some(Passing::Value),
                "byContent" => Some(Passing::Content),
                "byReference" => {
                    let text = text_of(group).to_ascii_uppercase();
                    (text.starts_with("BY ") || text.starts_with("REFERENCE ")).then_some(Passing::Reference)
                }
                _ => continue,
            };
            for a in group.children().iter().filter(|c| c.is_node()) {
                if a.is_node_named("arg") {
                    all.push(InPhrase { node: a.clone(), phrase });
                } else {
                    let text = format!("{} in a CALL of {name} by its header, as this format of CALL does not have it (HRLHLHPDF804)", text_of(a));
                    out.push(Finding { node: a.clone(), code: None, text });
                }
            }
        }
        all
    }

    /// Whether symbols of an edited picture stand for the same in the program and in this one: the currency strings, period and comma
    /// (HRLHLHPDF620S004).
    fn has_same_symbols(&self, program: ProgramId, item: &DataItem) -> bool {
        let (own, other) = (&self.model.programs[self.id].pictures, &self.model.programs[program].pictures);
        let is_edited = item.blank_when_zero || item.picture.as_ref().is_some_and(|p| p.category == Category::NumericEdited);
        let text = item.picture.as_ref().map(|p| p.text.as_str()).unwrap_or_default();
        !is_edited || own.decimal_point_is_comma == other.decimal_point_is_comma && own.currency_string(text) == other.currency_string(text)
    }

    /// How an argument is passed for a parameter of the program `name`.
    fn argument_as(&self, a: &InPhrase, p: &Parameter, name: &str, out: &mut Vec<Finding>) -> Derived {
        let (node, to) = (&a.node, &p.described.name);
        let text = text_of(node);
        let finding = |text: String| Finding { node: node.clone(), code: None, text };
        let wrong = |why: &str| finding(format!("{text} cannot be passed for the parameter {to} in a CALL of {name} by its header: {why}"));
        let unknown = |why: &str| finding(format!("not supported: {text} for the parameter {to} in a CALL of {name} by its header, as {why}"));
        let otherwise = Derived::as_passed(a.phrase.unwrap_or(if p.by_value { Passing::Value } else { Passing::Reference }));
        if node.has_child("omitted") {
            out.push(wrong("OMITTED needs a parameter with OPTIONAL (HRLHLHPDF804)"));
            return otherwise;
        }
        if a.phrase.is_some_and(|phrase| (phrase == Passing::Value) != p.by_value) {
            let how = if p.by_value { "the parameter is BY VALUE, and the argument is not" } else { "the argument is BY VALUE, and the parameter is not" };
            out.push(wrong(&format!("{how} (HRLHLHPDF804)")));
            return otherwise;
        }
        let What::Item(program, item) = p.described.what else {
            out.push(unknown("the description of the parameter is not known"));
            return otherwise;
        };
        let (described, parameter) = ((program, item), self.item(program, item));
        let given = self.given(node);
        let not_done = match given {
            _ if first_below(&parameter.node, "anyLengthClause").is_some() => Some("the parameter has ANY LENGTH"),
            _ if calls::varies(&self.model.programs[program], item) => Some("the parameter has OCCURS DEPENDING ON"),
            _ if p.delimited.is_some() => Some("the parameter is DELIMITED"),
            Given::Unknown => Some("what it is described as is not known here"),
            _ => None,
        };
        if let Some(why) = not_done {
            out.push(unknown(why));
            return otherwise;
        }
        if let Given::Address = given {
            out.push(wrong("this format of CALL does not have ADDRESS OF (HRLHLHPDF804)"));
            return otherwise;
        }
        if p.by_value {
            return self.value_as(&given, described, &wrong, &unknown, out);
        }
        // "If the argument meets the requirements of syntax rule 3, BY REFERENCE is assumed", else BY CONTENT (HRLHLHPDF804). A literal
        // BY REFERENCE is processed as one BY CONTENT.
        let passing = match given {
            Given::Item { .. } => a.phrase.unwrap_or(Passing::Reference),
            _ => Passing::Content,
        };
        let as_is = Derived::as_passed(passing);
        let argument = match given {
            Given::Item { program, item, is_part, .. } => Some((program, item, is_part)),
            _ => None,
        };
        let whole = argument.filter(|&(.., is_part)| !is_part).map(|(program, item, _)| (program, self.item(program, item)));
        // The characters which the argument has, if it is a group, an alphanumeric item or a part of one, or an alphanumeric literal.
        let characters = match given {
            Given::Text { least, is_exact } => Some((Some(least), is_exact)),
            Given::Item { program, item, least, is_exact, is_part } => {
                let i = self.item(program, item);
                let fits = if is_part { !is_wide(i) && self.class_given(program, item, &given) == Class::Alphanumeric } else { is_text(i) };
                fits.then_some((least, is_exact))
            }
            _ => None,
        };
        let wanted = parameter.layout.map(|l| l.total());
        if parameter.is_group() || whole.is_some_and(|(_, i)| i.is_group()) {
            let Some((own, is_exact)) = characters.filter(|_| is_text(parameter)) else {
                out.push(wrong("where one of the two is a group, the other has to be a group or an elementary alphanumeric item (HRLHLHPDF620S002)"));
                return as_is;
            };
            match (own, wanted) {
                (Some(own), Some(wanted)) if own >= wanted => {
                    if parameter.justified && own > wanted && passing == Passing::Content {
                        out.push(unknown("the parameter is JUSTIFIED and shorter than the group"));
                    }
                }
                (Some(own), Some(wanted)) if is_exact => out.push(wrong(&format!("it has {own} bytes, fewer than the {wanted} of the parameter (HRLHLHPDF620S002)"))),
                _ => out.push(unknown("it is not known before the run whether it is at least as long as the parameter (HRLHLHPDF620S002)")),
            }
            return as_is;
        }
        let is_same = argument.is_some_and(|(q, i, is_part)| !is_part && self.is_same_with_class((q, i), described)) && self.has_same_symbols(program, parameter);
        // Alphanumeric characters of just the length of an alphanumeric parameter are what a MOVE gives it.
        let is_same_text = whole.is_none() && is_text(parameter) && !parameter.justified && matches!(characters, Some((Some(own), true)) if Some(own) == wanted);
        if is_same || is_same_text {
            return as_is;
        }
        if passing == Passing::Reference {
            // The usages as they are written, so that COMP (4) and COMP (8) show why the two are not the same.
            let usages = match argument {
                Some((q, i, false)) => {
                    let (given_usage, wanted_usage) = (self.model.programs[q].usage_text(i), self.model.programs[program].usage_text(item));
                    let name_of = |item: &DataItem| item.name.clone().unwrap_or_else(|| "FILLER".into());
                    let (given_name, wanted_name) = (name_of(self.item(q, i)), name_of(parameter));
                    format!(": {given_name} is USAGE {given_usage}, {wanted_name} is USAGE {wanted_usage}")
                }
                _ => String::new(),
            };
            out.push(match characters {
                Some((_, false)) if whole.is_none() && is_text(parameter) => unknown("it is not known before the run whether it is as long as the parameter (HRLHLHPDF620S004)"),
                _ => wrong(&format!("BY REFERENCE the two need the same PICTURE, USAGE, SIGN, JUSTIFIED and BLANK clauses, and object references the same class (HRLHLHPDF620S004){usages}")),
            });
            return as_is;
        }
        let is_number = match given {
            Given::Item { .. } => whole.is_some_and(|(_, i)| class_of(i) == Class::Numeric),
            Given::Number { .. } | Given::Zero | Given::Length => true,
            _ => false,
        };
        match class_of(parameter) {
            Class::Pointer | Class::Index => out.push(unknown("BY CONTENT a pointer or an index data item gets it as by SET, which is not done yet (HRLHLHPDF620S005)")),
            _ if parameter.usage == Usage::ObjectReference => out.push(unknown("BY CONTENT an object reference gets it as by SET, which is not done yet (HRLHLHPDF620S005)")),
            _ if is_wide(parameter) || argument.is_some_and(|(q, i, _)| is_wide(self.item(q, i))) || matches!(given, Given::National) => {
                out.push(unknown("one of the two has national or DBCS characters, and they are not described alike"));
            }
            _ if !self.has_same_symbols(program, parameter) => out.push(unknown("the currency sign or DECIMAL-POINT IS COMMA is not that of this program")),
            Class::Numeric if !is_number => out.push(wrong("a numeric parameter gets it as by COMPUTE, which needs a number (HRLHLHPDF620S005)")),
            _ => {
                if class_of(parameter) != Class::Numeric {
                    // The rules of a MOVE statement, which does not check constants of level 78 and LENGTH OF.
                    let is_alphabetic = parameter.picture.as_ref().is_some_and(|p| p.category == Category::Alphabetic);
                    let number = || (is_number && is_alphabetic).then(|| format!("{text} is numeric, so it cannot be moved to {to}, which is alphabetic"));
                    if let Some(why) = crate::types::why_not_moved(self.model, self.id, &self.targets, node, described).or_else(number) {
                        out.push(wrong(&format!("the parameter gets it as by MOVE, and {why} (HRLHLHPDF620S005)")));
                        return as_is;
                    }
                }
                let size = parameter.layout.map_or(0, |l| l.size);
                let (sign, blank_when_zero, justified) = (parameter.sign, parameter.blank_when_zero, parameter.justified);
                let usage_text = self.model.programs[program].usage_text(item);
                let formal = Formal { usage: parameter.usage.clone(), usage_text, picture: parameter.picture.clone(), size, sign, blank_when_zero, justified };
                return Derived { converted: Some(formal), ..as_is };
            }
        }
        as_is
    }

    /// An argument BY VALUE.
    fn value_as(&self, given: &Given, parameter: (ProgramId, ItemId), wrong: &dyn Fn(&str) -> Finding, unknown: &dyn Fn(&str) -> Finding, out: &mut Vec<Finding>) -> Derived {
        let mut derived = Derived::as_passed(Passing::Value);
        match *given {
            Given::Item { program, item, is_part, .. } => {
                let own = self.item(program, item);
                let is_allowed = !is_part && (matches!(class_of(own), Class::Numeric | Class::Pointer) || own.usage == Usage::ObjectReference);
                if !is_allowed {
                    out.push(wrong("an item BY VALUE has to be of class numeric, object or pointer (HRLHLHPDF804)"));
                } else if !self.is_same_with_class((program, item), parameter) {
                    out.push(unknown(
                        "it is not described as the parameter: BY VALUE the rules of COMPUTE and SET count (HRLHLHPDF620S005), while the copy is made without conversion (HRLHLHDPF602)",
                    ));
                }
            }
            Given::Number { .. } | Given::Zero | Given::Length => {
                let is_integer = !matches!(given, Given::Number { is_integer: false });
                match binary_of(self.item(parameter.0, parameter.1)).filter(|b| b.picture.scale == 0 && is_integer) {
                    Some(b) => derived.size = Some(b.size),
                    None => out.push(unknown("a number BY VALUE is passed only as an integer for a binary integer")),
                }
            }
            _ => out.push(wrong("a literal BY VALUE has to be numeric (HRLHLHPDF804)")),
        }
        derived
    }

    /// The item after RETURNING conforms to that of the header (HRLHLHPDF620S006 to S008).
    fn returning_as(&self, call: &Rc<Tree>, s: &Signature, name: &str, out: &mut Vec<Finding>) {
        let mut wrong = |node: &Rc<Tree>, text: String| out.push(Finding { node: node.clone(), code: None, text });
        let (giving, wanted) = match (call.child_named("giving"), &s.returning) {
            (None, None) => return,
            (Some(giving), None) => {
                let text = format!("the CALL of {name} has {}, but the header of its {} has no RETURNING (HRLHLHPDF620S006)", text_of(&giving), s.kind);
                return wrong(&giving, text);
            }
            (None, Some(wanted)) => {
                return wrong(call, format!("the CALL of {name} has no RETURNING, but the header of its {} has {} there (HRLHLHPDF620S006)", s.kind, wanted.name));
            }
            (Some(giving), Some(wanted)) => (giving, wanted),
        };
        let given = self.given(&giving);
        let (What::Item(program, item), false) = (wanted.what, matches!(given, Given::Unknown)) else {
            return wrong(&giving, format!("not supported: {} of a CALL of {name} by its header, as the description of the item is not known here", text_of(&giving)));
        };
        let sending = self.item(program, item);
        let fits = match given {
            Given::Item { program: q, item: i, least, is_exact, is_part: false } => {
                let receiving = self.item(q, i);
                let are_objects = [receiving, sending].iter().all(|i| !i.is_group() && i.usage == Usage::ObjectReference);
                if are_objects {
                    // As a SET with that of the header as the sending item.
                    match classes::can_be_set(self.model, (program, item), (q, i)) {
                        Ok(fits) => fits,
                        Err(why) => return wrong(&giving, format!("not supported: {} of the CALL of {name}, as {why} (HRLHLHPDF620S008, HRLHLHPDFC03)", text_of(&giving))),
                    }
                } else if receiving.is_group() || sending.is_group() {
                    // The maximum length of an item with OCCURS DEPENDING ON.
                    let size = if is_exact { least } else { receiving.layout.map(|l| l.total()) };
                    is_text(receiving) && is_text(sending) && size.is_some() && size == sending.layout.map(|l| l.total())
                } else {
                    self.is_same((q, i), (program, item)) && self.has_same_symbols(program, sending)
                }
            }
            Given::Address => sending.usage == Usage::Pointer,
            _ => false,
        };
        if !fits {
            let text = format!("{} of the CALL of {name} does not conform to {} after RETURNING in the header of its {} (HRLHLHPDF620S007, HRLHLHPDF620S008)", text_of(&giving), wanted.name, s.kind);
            wrong(&giving, text);
        }
    }
}
