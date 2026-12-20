//! Third pass: what each name stands for.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::trees::Tree;

use crate::syntax::*;
use crate::*;
use crate::ids;

/// Special registers and system names, which are not declared.
const BUILT_IN: &[&str] = &[
    "RETURN-CODE", "SORT-RETURN", "SORT-CONTROL", "SORT-CORE-SIZE", "SORT-FILE-SIZE", "SORT-MESSAGE",
    "SORT-MODE-SIZE", "TALLY", "WHEN-COMPILED", "SHIFT-IN", "SHIFT-OUT", "LINAGE-COUNTER", "PAGE-COUNTER",
    "LINE-COUNTER", "DEBUG-ITEM", "DEBUG-LINE", "DEBUG-NAME", "DEBUG-SUB-1", "DEBUG-SUB-2", "DEBUG-SUB-3",
    "DEBUG-CONTENTS", "XML-CODE", "XML-EVENT", "XML-TEXT", "XML-NTEXT", "XML-INFORMATION", "XML-NAMESPACE",
    "XML-NAMESPACE-PREFIX", "XML-NNAMESPACE", "XML-NNAMESPACE-PREFIX", "JSON-CODE", "JSON-STATUS",
    "JNIENVPTR", "DATE", "TIME", "DAY", "DAY-OF-WEEK", "CURRENT-DATE", "TIME-OF-DAY",
    // Devices and channels.
    "SYSIN", "SYSIPT", "SYSOUT", "SYSLIST", "SYSLST", "SYSPUNCH", "SYSPCH", "SYSERR", "CONSOLE", "CSP",
    "C01", "C02", "C03", "C04", "C05", "C06", "C07", "C08", "C09", "C10", "C11", "C12", "S01", "S02", "S03",
    "S04", "S05", "FORMFEED", "PRINTER", "TAB", "COMMAND-LINE", "ARGUMENT-NUMBER", "ARGUMENT-VALUE",
    "ENVIRONMENT-NAME", "ENVIRONMENT-VALUE",
];

/// Those which can be qualified, by a file or a report.
const COUNTERS: &[&str] = &["LINAGE-COUNTER", "PAGE-COUNTER", "LINE-COUNTER"];

/// Where a name can be one of [`cobaltite_rules::Provided`] which would have to be
/// declared elsewhere.
#[derive(Clone, Copy, PartialEq)]
enum Provided {
    Device,
    CallConvention,
    Alphabet,
}

pub(crate) fn references(model: &mut Model, options: &Options) {
    // Contained programs can use them as well.
    let cics = model.programs.iter().any(|p| p.parent.is_none() && cics::is_used(&p.node));
    let dli = model.programs.iter().any(|p| p.parent.is_none() && dli::is_used(&p.node));
    let hirdb = options.hirdb && model.programs.iter().any(|p| p.parent.is_none() && hirdb::is_used(&p.node));
    if hirdb {
        let is_short = options.rules.storage.address == Some(4);
        model.sqlca = if is_short { crate::AddedSqlca::ThirtyTwo } else { crate::AddedSqlca::SixtyFour };
    }
    // Pro*COBOL with DECLARE_SECTION=YES: the items of each program which can be host variables.
    let declared: Option<Vec<HashSet<ItemId>>> =
        (options.pro_cobol && options.oracle.declare_section).then(|| model.programs.iter().map(crate::pro_cobol::in_declare_section).collect());
    for id in 0..model.programs.len() {
        let unit = model.programs[id].node.clone();
        let items = &model.programs[id].items;
        let written = items.iter().enumerate().filter(|(_, x)| x.copy_of.is_none());
        let entries = written.map(|(i, x)| (Rc::as_ptr(&x.node), i)).collect();
        let (references, issues, reported) = (Vec::new(), Vec::new(), HashSet::new());
        let mut r = Resolver { model, id, rules: &model.programs[id].settings.rules, cics, dli, hirdb, pro_cobol: options.pro_cobol, declared: declared.as_deref(), in_host_name: false, entries, in_type: None, provided: None, locals: HashSet::new(), visible: HashSet::new(), references, issues, reported };
        r.walk(&unit, Place::default());
        let (references, issues) = (r.references, r.issues);
        let p = &mut model.programs[id];
        for old in &mut p.references {
            if let Outcome::Resolved(t @ Target { program: usize::MAX, .. }) = &mut old.outcome {
                t.program = id;
            }
        }
        p.references.extend(references);
        p.issues.extend(issues);
    }
}

/// Where we are in the program.
#[derive(Clone, Copy, Default)]
struct Place {
    /// The section, in the procedure division.
    section: Option<usize>,
    /// The item whose description we are in.
    item: Option<ItemId>,
    /// In the data or the procedure division, or a SELECT statement.
    active: bool,
}

struct Resolver<'a> {
    model: &'a Model,
    id: ProgramId,
    rules: &'a Rules,
    /// Whether the file is for CICS.
    cics: bool,
    /// Whether a program has EXEC DLI, so that it has the DL/I interface block.
    dli: bool,
    /// Whether the file is for the preprocessor of HiRDB.
    hirdb: bool,
    /// Whether the SQL is for Pro*COBOL.
    pro_cobol: bool,
    /// Pro*COBOL with DECLARE_SECTION=YES: by program, the items in a Declare Section, which are
    /// the only ones it takes as host variables.
    declared: Option<&'a [HashSet<ItemId>]>,
    /// At a host variable of an SQL statement.
    in_host_name: bool,
    /// The items by their node.
    entries: HashMap<*const Tree, ItemId>,
    /// The TYPEDEF whose description we are in.
    in_type: Option<ItemId>,
    /// What the name we are at could be, beside those which are declared.
    provided: Option<Provided>,
    /// The parameters and the returned item of the parameterized section we are in, which its
    /// header declares (GUID-5F718DAC of Visual COBOL 9.0). Their types are not known here.
    locals: HashSet<String>,
    /// The items of these which the current blocks declare: their records, see [`BlockLocal`].
    visible: HashSet<ItemId>,
    references: Vec<Reference>,
    issues: Vec<Issue>,
    /// Undefined names are reported once.
    reported: HashSet<(String, bool)>,
}

impl Resolver<'_> {
    fn program(&self) -> &Program {
        &self.model.programs[self.id]
    }

    fn walk(&mut self, node: &Rc<Tree>, place: Place) {
        let is = |n: &str| node.is_node_named(n);
        for c in node.children() {
            let mut place = place;
            match c.name().unwrap_or_default() {
                _ if is_unit(&c) => continue,
                "dataDivision" | "procedureDivision" | "selectStatement" | "ioControlParagraph" | "crtStatusIs"
                | "cursorIs" | "accessor" => place.active = true,
                _ if !place.active => {}

                // Definitions, clauses handled when building the model, and
                // what does not have names we could resolve.
                "selectClause" | "levelNumber" | "entryName" | "redefinesClause"
                | "renamesClause" | "indexedBy" | "pictureClause" | "usageClause" | "typeNameTypeClause"
                | "sameAsClause" | "constantEntry" | "communicationDescriptionEntry" | "sectionName"
                | "paragraphName" | "functionName" | "copyStatement" | "replaceStatement" | "directive"
                | "execTextDataStatement" | "cicsValue" | "unknown" | "water" => continue,

                "execSQLStatement" | "execCICSStatement" | "execHTMLStatement" => {
                    for n in embedded::names(&c, self.pro_cobol) {
                        // Pro*COBOL puts the action of WHENEVER at each SQL statement in its scope,
                        // also in the program units after it, so its paragraph is one of the program
                        // of that statement (G 8-15, 8-17): cobaltite_ir looks for it there. Without
                        // such a statement it is not used, and not an error (12.2, 8-14).
                        let elsewhere = self.pro_cobol
                            && c.is_node_named("execSQLStatement")
                            && !self.program().procedures.iter().any(|p| p.name == name_of(&n.node));
                        if n.is_procedure {
                            if !elsewhere {
                                self.procedure(&n.node, None, place);
                            }
                        } else {
                            let name = n.name.unwrap_or_else(|| name_of(&n.node));
                            // Text in HTML can look like a variable.
                            if !c.is_node_named("execHTMLStatement") || !self.candidates(&name, &[]).is_empty() {
                                self.in_host_name = c.is_node_named("execSQLStatement");
                                self.named(name, &n.node, &n.qualifiers, None);
                                self.in_host_name = false;
                            }
                        }
                    }
                    continue;
                }
                // DL/I has names of data in two parentheses, as it takes one
                // in a single pair for the name of the segment or PSB.
                "value" if is("segment") || (is("option") && node.child_named("optionName").is_some_and(|n| name_of(&n) == "PSB")) => {
                    if !has_own_text(&c) {
                        continue;
                    }
                }
                // The name is only for the operating system.
                "assignToClause" if c.child_tokens().iter().any(|t| t.text().eq_ignore_ascii_case("EXTERNAL")) => continue,
                "dataName" if is("recordKeyDefinition") || is("diskClause") => {
                    let next = node.children().into_iter().skip(c.child_index() as usize + 1).find(|n| !n.is_token());
                    let qualifier = next.filter(|n| n.is_node_named("qualifier"));
                    self.data(&c, &qualifier.map(|q| q.children_named("dataName").to_vec()).unwrap_or_default(), None);
                    continue;
                }
                "qualifier" if is("recordKeyDefinition") || is("diskClause") => continue,
                "octalLiteral" => {
                    self.octal_literal(&c);
                    continue;
                }
                "mnemonicName" => {
                    self.provided = Some(if is("callStatement") { Provided::CallConvention } else { Provided::Device });
                    self.walk(&c, place);
                    self.provided = None;
                    continue;
                }
                "fileName" if is("fdFileDescriptionEntry") || is("sdFileDescriptionEntry") => continue,
                "reportName" if is("reportDescriptionEntry") => continue,
                "dataName" if is("reportGroupDescriptionEntry") => continue,
                "screenName" if is("screenDescriptionEntry") || is("windowDescriptionEntry") => continue,

                "section" | "declarativeSection" => {
                    place.section = self.program().procedures.iter().position(|p| Rc::ptr_eq(&p.node, &c));
                    let header = c.child_named("sectionParameters");
                    let own = header.iter().flat_map(|h| all_below(h, "dataName")).map(|n| name_of(&n)).collect();
                    let p = &self.model.programs[self.id];
                    let header_items = p.locals.iter().filter(|l| l.block.is_some() && l.block == place.section);
                    let header_items = header_items.filter(|l| !matches!(l.role, LocalRole::Declared { .. })).map(|l| l.item).collect();
                    let outer = std::mem::replace(&mut self.locals, own);
                    let outer_visible = std::mem::replace(&mut self.visible, header_items);
                    self.walk(&c, place);
                    (self.locals, self.visible) = (outer, outer_visible);
                    continue;
                }
                // What it declares; the types are not looked at.
                "sectionParameters" => continue,
                // [MF] A paragraph is a block, which ends what DECLARE declares in it
                // (GUID-E7356F19 of Enterprise Developer 9.0).
                "paragraph" => {
                    let outer = (self.locals.clone(), self.visible.clone());
                    self.walk(&c, place);
                    (self.locals, self.visible) = outer;
                    continue;
                }
                // The names it declares are known from here on in the block.
                "declareStatement" => {
                    self.locals.extend(c.children_named("dataName").iter().map(|d| name_of(d)));
                    let p = &self.model.programs[self.id];
                    let declared = p.locals.iter().filter(|l| matches!(&l.role, LocalRole::Declared { statement, .. } if Rc::ptr_eq(statement, &c)));
                    self.visible.extend(declared.map(|l| l.item).collect::<Vec<_>>());
                    self.walk(&c, place);
                    continue;
                }
                "dataDescriptionEntry" => {
                    place.item = self.entries.get(&Rc::as_ptr(&c)).copied();
                    let p = self.program();
                    self.in_type = place.item.map(|i| p.record_of(i)).filter(|&r| p.items[r].is_type());
                    self.walk(&c, place);
                    self.in_type = None;
                    continue;
                }
                "procedureName" => {
                    if let Some(name) = c.child_named("name") {
                        self.procedure(&name, c.child_named("sectionName"), place);
                    }
                    continue;
                }
                // Can be a procedure as well.
                "identifier" if is("debugDeclarative") && self.is_plain_unknown(&c) => {
                    self.procedure(&c, None, place);
                    continue;
                }
                "identifier" if is("debugDeclarative") && self.paragraph_in(&c).is_some() => {
                    let (name, section) = self.paragraph_in(&c).expect("it was found");
                    self.procedure(&name, Some(section), place);
                    continue;
                }
                "qualifiedDataName" => {
                    if let Some(name) = c.child_named("dataName") {
                        let qualifiers: Vec<Rc<Tree>> =
                            c.child_named("qualifier").map(|q| crate::syntax::qualifier_names(&q)).unwrap_or_default();
                        if self.dereferences(&c, &qualifiers) {
                            self.data(&qualifiers[0], &qualifiers[1..], None);
                        } else {
                            self.data(&name, &qualifiers, if is("keyIs") { place.item } else { None });
                        }
                    }
                    for s in c.children_named("subscript") {
                        self.walk(&s, place);
                    }
                    continue;
                }
                "managedExpression" if self.high_low(&c, place) => continue,
                // [MF] DATA AT pointer, pointer AS typedef :: name, pointer :: DATA: refused, the
                // pointer is resolved; what is at its address is no item of the program.
                "pointerDereference" => {
                    self.refuse_dereference(&c);
                    if let Some(pointer) = c.child_named("dataName") {
                        self.data(&pointer, &[], None);
                    }
                    continue;
                }
                "alphabetName" => {
                    self.provided = Some(Provided::Alphabet);
                    self.data(&c, &[], None);
                    self.provided = None;
                    continue;
                }
                "dataName" | "indexName" | "cdName" | "reportName" | "screenName" | "fileName" | "integerConstant" | "alphanumericConstant" => {
                    self.data(&c, &[], None);
                    continue;
                }
                // ALL name
                "symbolicCharacter" if is("figurativeConstant") => {
                    self.data(&c, &[], None);
                    let found = self.references.last().filter(|r| Rc::ptr_eq(&r.node, &c)).map(|r| &r.outcome);
                    if let Some(&Outcome::Resolved(Target { definition: Definition::Item(_), .. })) = found {
                        let text = format!("{} is a data item, not a symbolic character, so ALL cannot repeat it", name_of(&c));
                        self.issues.push(Issue { id: ids::NAMES_ALL_OF_ITEM, certainty: Certainty::Sure, text, node: c.clone() });
                    }
                    continue;
                }
                // It can also be a name of the operating system.
                // If it is not known whether it can be an item, it can.
                "name" if is("assignToClause") => {
                    if self.model.programs[self.id].rules_of_assigned(&c).assign_to_items != Some(false) && !self.candidates(&name_of(&c), &[]).is_empty() {
                        self.data(&c, &[], None);
                    }
                    continue;
                }
                // SET ... TO name
                "name" if is("to") && node.parent().is_some_and(|p| p.is_node_named("setStatement")) => {
                    self.data(&c, &[], None);
                    continue;
                }
                "name" if is("classType") => {
                    self.data(&c, &[], None);
                    continue;
                }
                _ => {}
            }
            self.walk(&c, place);
        }
    }

    /// `%377`, with `-fhp-octal-literals` of cobc 3.2.
    fn octal_literal(&mut self, node: &Rc<Tree>) {
        let text = text_of(node);
        let told = match (self.rules.hp_octal_literals, octal_literal(&text)) {
            (Some(true), Some(_)) => return,
            (Some(true), None) => (Certainty::Sure, format!("{text} is no octal literal, which has up to 22 digits from 0 to 7")),
            (Some(false), _) => (Certainty::Sure, format!("{text} is an octal literal of HP COBOL, which needs -fhp-octal-literals")),
            (None, _) => (Certainty::Unsure, format!("not supported: the octal literal {text}, as the rules do not tell whether there are such literals")),
        };
        self.issues.push(Issue { id: ids::LITERALS_OCTAL, certainty: told.0, text: told.1, node: node.clone() });
    }

    /// [MF] `P1::X`, the X at the address in the pointer P1, which the release notes of 10.0 name
    /// with `DATA ... AT` ("improvements have been made in the ability to dereference pointers"):
    /// refused, see `refuse_dereference`. A
    /// name before `::` which is a pointer is this, not a qualifier (format 5 of
    /// HRLHLHCLANU045F001 of 9.0), as a pointer has no items; nor is one which is an object, whose
    /// members managed COBOL names so. That format came with 9.0 and is reported before level 22.
    fn dereferences(&mut self, node: &Rc<Tree>, qualifiers: &[Rc<Tree>]) -> bool {
        let colons = node.child_named("qualifier").is_some_and(|q| q.child_tokens().iter().any(|t| t.text() == ":"));
        let Some(first) = qualifiers.first().filter(|_| colons) else { return false };
        let wanted: Vec<String> = qualifiers[1..].iter().map(|q| name_of(q)).collect();
        let usage = |t: &Target| self.item_of(*t).map(|i| self.model.programs[t.program].items[i].usage.clone());
        let usages: Vec<Option<Usage>> = self.candidates(&name_of(first), &wanted).iter().map(usage).collect();
        let pointer = usages.iter().any(|u| matches!(u, Some(Usage::Pointer)));
        // An object before `::` has members, which managed COBOL accesses so (memberAccess).
        if usages.iter().any(|u| matches!(u, Some(Usage::ObjectReference))) {
            return true;
        }
        // [Fujitsu] `::` is only the in-line method invocation, of an object, a class or an enum
        // (12.3.4.2, p. 572 of NetCOBOL V12.2): never a qualification, so it is not read as one.
        if !pointer && self.rules.syntax.as_deref().is_some_and(|s| s.split(':').next() == Some("FUJITSU")) {
            let text = format!(
                "not supported: {}, an in-line method invocation (12.3.4.2, p. 572 of NetCOBOL V12.2), as what is before :: is no object reference",
                text_of(node)
            );
            self.issues.push(Issue { id: ids::QUALIFICATION_METHOD, certainty: Certainty::Sure, text, node: node.clone() });
            return true;
        }
        if !pointer && self.rules.level_of_micro_focus().is_some_and(|l| l < 22) {
            let text = format!("{}: qualification with :: came with 9.0, level 22 (Cumulative Changes 10.0, p. 22)", text_of(node));
            self.issues.push(Issue { id: ids::QUALIFICATION_LEVEL, certainty: Certainty::Sure, text, node: node.clone() });
        }
        if pointer {
            self.refuse_dereference(node);
        }
        pointer
    }

    /// [MF] Qualification format 5 with subscripts, `DN3(1)::DN4(2)` (see [`high_low_names`]): the
    /// last name, qualified by the others, if the first is an item which is no object and no pointer
    /// and the last is an item in it; otherwise it is the access of a member of managed COBOL, and
    /// not this. The subscripts of a name need an OCCURS on it or on an item it is in (General Rules
    /// for Format 5), and are given from the highest name down, as `x0(2)::x1(2)` is `x1(2, 2)`.
    /// This came with 10.0, level 23: format 5 of 9.0 has no subscripts (GUID-CC7AE3C9), and `::`
    /// itself came with 9.0, level 22. It is boxed ROCKET only, so FLAG reports it for every dialect
    /// but MF.
    fn high_low(&mut self, node: &Rc<Tree>, place: Place) -> bool {
        let Some(names) = high_low_names(node) else { return false };
        let texts: Vec<String> = names.iter().map(|(n, _)| name_of(n)).collect();
        let (last, above) = texts.split_last().expect("there are two names at least");
        let wanted: Vec<String> = above.iter().rev().cloned().collect();
        let usage = |t: &Target| self.item_of(*t).map(|i| self.model.programs[t.program].items[i].usage.clone());
        let first: Vec<Option<Usage>> = self.candidates(&texts[0], &[]).iter().map(usage).collect();
        let is_data = !first.is_empty() && first.iter().all(|u| u.is_some() && !matches!(u, Some(Usage::ObjectReference | Usage::Pointer)));
        if !is_data || self.candidates(last, &wanted).is_empty() {
            return false;
        }
        let text = text_of(node);
        let level = self.rules.level_of_micro_focus();
        if level.is_some_and(|l| l < 23) {
            let text = format!(
                "{text}: qualification with :: and subscripts came with 10.0, level 23 (Qualification, MINrWe_o30Xc_kMAiR6GUg of Visual COBOL 10.0; format 5 of 9.0, GUID-CC7AE3C9, has no subscripts)"
            );
            self.issues.push(Issue { id: ids::QUALIFICATION_LEVEL, certainty: Certainty::Sure, text, node: node.clone() });
        }
        let (flag, flag_as) = (self.program().settings.flag.clone(), self.program().settings.flag_as);
        if let Some(flag) = flag.filter(|f| f != "MF" && matches!(flag_as, Some('S' | 'E'))) {
            let severity = flag_as.unwrap_or('S');
            let text = format!(
                "{text}: Micro Focus with FLAG\"{flag}\" and FLAGAS\"{severity}\" does not take this qualification with :: and subscripts, as {flag} does not have it (format 5, boxed ROCKET, of Uniqueness of Reference, rdKjEpNx2UUJISRjn3bDAA of Visual COBOL 12.0)."
            );
            self.issues.push(Issue { id: ids::QUALIFICATION_FLAG, certainty: Certainty::Sure, text, node: node.clone() });
        }
        let qualifiers: Vec<Rc<Tree>> = names[..names.len() - 1].iter().rev().map(|(n, _)| n.clone()).collect();
        let (name_node, _) = names.last().expect("there are two names at least");
        self.data(name_node, &qualifiers, None);
        let found = self.references.last().filter(|r| Rc::ptr_eq(&r.node, name_node)).map(|r| &r.outcome);
        if let Some(&Outcome::Resolved(Target { program, definition: Definition::Item(item) })) = found {
            self.high_low_occurs(&names, &texts, program, item);
        }
        for (_, subscripts) in &names {
            for s in subscripts {
                self.walk(s, place);
            }
        }
        true
    }

    /// The subscripts given up to each name of [`Self::high_low`] are at most as many as the
    /// OCCURS on the item of that name and on those it is in.
    fn high_low_occurs(&mut self, names: &[(Rc<Tree>, Vec<Rc<Tree>>)], texts: &[String], program: ProgramId, item: ItemId) {
        let model = self.model;
        let items = &model.programs[program].items;
        let path: Vec<ItemId> = std::iter::successors(Some(item), |&i| items[i].parent).collect();
        let tables = |i: ItemId| std::iter::successors(Some(i), |&j| items[j].parent).filter(|&j| items[j].occurs.is_some()).count();
        let mut given = 0;
        let mut rest = path.as_slice();
        // From the highest name down: each is the highest item of its name on the way to the last.
        for ((node, subscripts), text) in names.iter().zip(texts) {
            given += subscripts.len();
            let Some(at) = rest.iter().rposition(|&i| items[i].name.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(text))) else { return };
            let own = rest[at];
            rest = &rest[..at];
            if !subscripts.is_empty() && given > tables(own) {
                let text = format!(
                    "{text} has {given} subscripts up to it, but {} OCCURS on it and on the items it is in (General Rules for Format 5 of Qualification, MINrWe_o30Xc_kMAiR6GUg of Visual COBOL 10.0)",
                    tables(own)
                );
                self.issues.push(Issue { id: ids::QUALIFICATION_SUBSCRIPTS, certainty: Certainty::Sure, text, node: node.clone() });
                return;
            }
        }
    }

    /// [MF] Pointer Dereferencing (6fVuN8Enwj7ZJXsKAYELdw of the English pages of Visual COBOL
    /// 12.0, WoWFAJ7zUmUivFsBpzWUHQ of 11.0, GUID-EFD3A9F2 of 10.0): read and parsed, not executed,
    /// as the storage at the address, of the typedef, is not yet made.
    fn refuse_dereference(&mut self, node: &Rc<Tree>) {
        let text = format!(
            "not supported: {}, the dereferencing of a pointer (Pointer Dereferencing, 6fVuN8Enwj7ZJXsKAYELdw of Visual COBOL 12.0, GUID-EFD3A9F2 of 10.0), which is parsed but not yet executed",
            text_of(node)
        );
        self.issues.push(Issue { id: ids::UNSUPPORTED_DEREFERENCE, certainty: Certainty::Sure, text, node: node.clone() });
    }

    // -- data names ----------------------------------------------------------

    /// `key_of`: the table, for names in its KEY phrase.
    fn data(&mut self, node: &Rc<Tree>, qualifiers: &[Rc<Tree>], key_of: Option<ItemId>) {
        self.named(name_of(node), node, qualifiers, key_of);
    }

    fn named(&mut self, name: String, node: &Rc<Tree>, qualifiers: &[Rc<Tree>], key_of: Option<ItemId>) {
        if !is_word(&name) {
            return; // A literal.
        }
        let wanted: Vec<String> = qualifiers.iter().map(|q| name_of(q)).collect();
        // Those without a type have no item.
        let is_item = |t: &Target| self.item_of(*t).is_some_and(|i| self.program().items[self.program().record_of(i)].section == Section::Block);
        if wanted.is_empty() && self.locals.contains(&name) && !self.candidates(&name, &[]).iter().any(is_item) {
            self.add(name, wanted, node, Outcome::BuiltIn, false);
            return;
        }
        // [MF] A section which gives back a value can be used as a function
        // (GUID-5F718DAC and GUID-7241BE36 of Enterprise Developer 9.0).
        if wanted.is_empty() && self.candidates(&name, &[]).is_empty() {
            if let Some(i) = self.returning_section(&name) {
                let target = Target { program: self.id, definition: Definition::Procedure(i) };
                self.add(name, wanted, node, Outcome::Resolved(target), true);
                return;
            }
        }
        // The function, even if an item has the name, as cobc 3.2 does with -fintrinsics.
        let is_function = wanted.is_empty() && self.rules.provided.is_intrinsic_without_function(&name);
        let mut found = if is_function { Vec::new() } else { self.host_candidates(&name, &wanted) };
        if let (true, Some(table)) = (found.len() > 1, key_of) {
            let own: Vec<Target> = found.iter().copied().filter(|t| self.is_in_table(*t, table)).collect();
            if own.len() == 1 {
                found = own;
            }
        }
        if found.len() > 1 && self.model.programs[self.id].settings.completes_qualifiers {
            // All names of the containing items given, which for an item of level
            // 01 is none: that one is meant, even if others have the same names
            // among theirs. "QUALIFY" in the Programming Guide of IBM.
            let exact: Vec<Target> = found.iter().copied().filter(|t| self.chain(*t).len() == wanted.len()).collect();
            if exact.len() == 1 {
                found = exact;
            }
        }
        if found.len() > 1 {
            // Each directive replaces the one before.
            if let Some(last) = self.last_directive(&found, node) {
                found = vec![last];
            }
        }
        let of_cics = self.cics
            && cics::description(&name).is_some()
            && match wanted.as_slice() {
                [] => true,
                [block] => block == "DFHEIBLK" && name.starts_with("EIB"),
                _ => false,
            };
        let of_hirdb = self.hirdb
            && hirdb::description(&name).is_some()
            && wanted.iter().all(|q| hirdb::description(q) == Some(""));
        let of_dli = self.dli && wanted.is_empty() && dli::description(&name).is_some();
        let built_in = of_cics
            || of_dli
            || of_hirdb
            || is_function
            || (wanted.is_empty() && functions::is_intrinsic(&name) && self.all_intrinsic())
            || self.is_provided(&name, &wanted)
            || (wanted.is_empty() && matches!(name.as_str(), "LIN" | "COL") && self.program().settings.ms)
            // Micro Focus: NIL, which the Checker inserts ("OO Programming with Object COBOL", 11.7).
            || (wanted.is_empty() && name == "NIL" && self.rules.run.objects == Some(cobaltite_rules::Objects::MicroFocus))
            || if wanted.is_empty() { BUILT_IN.contains(&name.as_str()) } else { COUNTERS.contains(&name.as_str()) };
        // Micro Focus: the type itself is not a data item. A name of the type in its own
        // description stands for the copy where the type is used (HRLHLHPDF40Q), see `count_of`.
        if self.rules.micro_focus_types == Some(true) {
            if let [one] = found.as_slice() {
                if self.item_of(*one).is_some_and(|i| self.model.programs[one.program].items[i].is_type()) {
                    let full = std::iter::once(&name).chain(&wanted).map(|s| s.as_str()).collect::<Vec<_>>().join(" OF ");
                    self.issues.push(Issue { id: ids::NAMES_TYPE_AS_ITEM, certainty: Certainty::Sure, text: format!("{full} is a type, which is not a data item"), node: node.clone() });
                }
            }
        }
        let outcome = match found.as_slice() {
            [one] => {
                self.qualifiers(qualifiers, *one);
                Outcome::Resolved(*one)
            }
            [] if built_in => {
                for q in qualifiers {
                    self.data(q, &[], None);
                }
                Outcome::BuiltIn
            }
            [] if self.is_property(&wanted) => {
                self.alone(qualifiers);
                Outcome::BuiltIn
            }
            [] => {
                self.alone(qualifiers);
                Outcome::Undefined
            }
            _ => {
                self.alone(qualifiers);
                Outcome::Ambiguous(found)
            }
        };
        self.add(name, wanted, node, outcome, false);
    }

    /// The source text of the value of a constant which holds here.
    fn constant_value(&self, name: &str) -> Option<String> {
        let mut program = Some(self.id);
        let mut own = true;
        while let Some(id) = program {
            let p = &self.model.programs[id];
            if let Some(c) = p.constants.iter().rfind(|c| c.name == name && (own || c.global)) {
                return Some(c.value.clone());
            }
            own = false;
            program = p.parent;
        }
        None
    }

    fn is_provided(&self, name: &str, qualifiers: &[String]) -> bool {
        let provided = &self.rules.provided;
        let here = match self.provided {
            Some(Provided::Device) => provided.devices.as_slice(),
            Some(Provided::CallConvention) => &provided.call_conventions,
            Some(Provided::Alphabet) => &provided.alphabets,
            None => &[],
        };
        match qualifiers {
            [] => here.iter().chain(&provided.registers).any(|n| n == name),
            [file] => {
                let is_file = |t: &Target| matches!(t.definition, Definition::File(_));
                provided.file_registers.iter().any(|n| n == name) && self.candidates(file, &[]).iter().any(is_file)
            }
            _ => false,
        }
    }

    /// If all are constants of directives, the one which holds at `node`.
    fn last_directive(&self, found: &[Target], node: &Rc<Tree>) -> Option<Target> {
        let constant = |t: &Target| match t.definition {
            Definition::Constant(i) => Some(&self.model.programs[t.program].constants[i]).filter(|c| c.by_directive),
            _ => None,
        };
        let here = node.start_position()?;
        let is_before = |t: &&Target| {
            constant(t).and_then(|c| c.node.start_position()).is_some_and(|p| {
                p.resource_name() != here.resource_name() || p.position_in_file < here.position_in_file
            })
        };
        if found.iter().any(|t| constant(t).is_none()) {
            return None;
        }
        found.iter().rfind(is_before).or(found.last()).copied()
    }

    /// FUNCTION ALL INTRINSIC is in the repository, also that of a containing
    /// program.
    fn all_intrinsic(&self) -> bool {
        let mut program = Some(self.id);
        while let Some(id) = program {
            if self.model.programs[id].all_intrinsic {
                return true;
            }
            program = self.model.programs[id].parent;
        }
        false
    }

    /// `PROPERTY OF OBJECT`
    fn is_property(&self, qualifiers: &[String]) -> bool {
        let [object] = qualifiers else { return false };
        if object == "SELF" || object == "SUPER" {
            return true;
        }
        match self.candidates(object, &[]).as_slice() {
            [Target { program, definition: Definition::Item(i) }] => {
                self.model.programs[*program].items[*i].usage == Usage::ObjectReference
            }
            [Target { program, definition: Definition::Other(i) }] => self.model.programs[*program].others[*i].kind == "class",
            _ => false,
        }
    }

    /// Qualifiers which can be told although what they qualify cannot.
    fn alone(&mut self, qualifiers: &[Rc<Tree>]) {
        for (i, q) in qualifiers.iter().enumerate() {
            let outer: Vec<String> = qualifiers[i + 1..].iter().map(|q| name_of(q)).collect();
            if let [one] = self.candidates(&name_of(q), &outer).as_slice() {
                let outcome = Outcome::Resolved(*one);
                self.references.push(Reference { name: name_of(q), qualifiers: outer, node: q.clone(), outcome });
            }
        }
    }

    /// The candidates for a name, which for a host variable of Pro*COBOL with DECLARE_SECTION=YES
    /// are only the items in a Declare Section: "Pro*COBOL will not recognize host variables unless
    /// they are declared inside a Declare Section", so an item of the same name outside one neither
    /// makes the name ambiguous nor hides a global one of a containing program (Pro*COBOL
    /// Programmer's Guide 10.2, 2-17 and 2-18; 12.2, 2-19 and 2-20). Without any, the name is
    /// resolved as in COBOL, and refused as not in a Declare Section by
    /// `pro_cobol::check_declare_sections`.
    fn host_candidates(&self, name: &str, qualifiers: &[String]) -> Vec<Target> {
        if let Some(declared) = self.declared.filter(|_| self.in_host_name) {
            let is_declared = |t: &Target| self.item_of(*t).is_some_and(|i| declared[t.program].contains(&i));
            let found = self.candidates_where(name, qualifiers, &is_declared);
            if !found.is_empty() {
                return found;
            }
        }
        self.candidates(name, qualifiers)
    }

    /// Definitions with this name and these qualifiers; from the innermost
    /// program which has any.
    fn candidates(&self, name: &str, qualifiers: &[String]) -> Vec<Target> {
        self.candidates_where(name, qualifiers, &|_| true)
    }

    /// Those of [`Self::candidates`] which are `kept`.
    fn candidates_where(&self, name: &str, qualifiers: &[String], kept: &dyn Fn(&Target) -> bool) -> Vec<Target> {
        let mut program = Some(self.id);
        while let Some(id) = program {
            let p = &self.model.programs[id];
            let found: Vec<Target> = p
                .names
                .get(name)
                .into_iter()
                .flatten()
                .map(|&definition| Target { program: id, definition })
                .filter(|t| id == self.id || p.is_global(t.definition))
                .filter(|t| qualifies(&self.chain(*t), qualifiers))
                .filter(|t| kept(t))
                .collect();
            // [MF] What a block declares is only known in it, and goes before others there.
            let record = |t: &Target| self.item_of(*t).map(|i| p.record_of(i)).filter(|&r| p.items[r].section == Section::Block);
            let (local, found): (Vec<Target>, Vec<Target>) = found.into_iter().partition(|t| record(t).is_some());
            let local: Vec<Target> = local.into_iter().filter(|t| id == self.id && record(t).is_some_and(|r| self.visible.contains(&r))).collect();
            if !local.is_empty() {
                return local;
            }
            // Within a type, its own names go before others. Elsewhere there
            // are only those of their copies.
            let (hidden, found): (Vec<Target>, Vec<Target>) =
                found.into_iter().partition(|t| self.item_of(*t).is_some_and(|i| p.is_in_type(i)));
            if let Some(record) = self.in_type.filter(|_| id == self.id) {
                let own: Vec<Target> =
                    hidden.into_iter().filter(|t| self.item_of(*t).is_some_and(|i| p.record_of(i) == record)).collect();
                if !own.is_empty() {
                    return own;
                }
            }
            if !found.is_empty() {
                return found;
            }
            program = p.parent;
        }
        Vec::new()
    }

    /// A name without qualifiers, which is not one of data.
    fn is_plain_unknown(&self, identifier: &Rc<Tree>) -> bool {
        let name = name_of(identifier);
        !name.contains(' ') && self.candidates(&name, &[]).is_empty()
    }

    /// What looks like an item in a group, but there is only a paragraph in a section:
    /// the names of both.
    fn paragraph_in(&self, node: &Rc<Tree>) -> Option<(Rc<Tree>, Rc<Tree>)> {
        let node = first_below(node, "qualifiedDataName")?;
        let name = node.child_named("dataName")?;
        let qualifier = node.child_named("qualifier")?;
        let qualifiers = crate::syntax::qualifier_names(&qualifier);
        let [section] = qualifiers.as_slice() else { return None };
        let is_item = !self.candidates(&name_of(&name), &[name_of(section)]).is_empty();
        (!is_item && !node.has_child("subscript")).then(|| (name, section.clone()))
    }

    /// The item a definition belongs to.
    fn item_of(&self, t: Target) -> Option<ItemId> {
        self.model.programs[t.program].item_of(t.definition)
    }

    /// The names which can qualify a definition, innermost first.
    fn chain(&self, t: Target) -> Vec<&str> {
        let p = &self.model.programs[t.program];
        if let Definition::Other(i) = t.definition {
            return p.others[i].switch.iter().map(String::as_str).collect();
        }
        let Some(item) = self.item_of(t) else { return Vec::new() };
        let mut out = p.containers(item);
        if !matches!(t.definition, Definition::Item(_)) {
            if let Some(n) = &p.items[item].name {
                out.insert(0, n);
            }
        }
        out
    }

    fn is_in_table(&self, t: Target, table: ItemId) -> bool {
        let p = &self.model.programs[t.program];
        let mut item = if t.program == self.id { self.item_of(t) } else { None };
        while let Some(i) = item {
            if i == table {
                return true;
            }
            item = p.items[i].parent;
        }
        false
    }

    /// Qualifiers are references, too: to the containing items.
    fn qualifiers(&mut self, nodes: &[Rc<Tree>], target: Target) {
        let model = self.model;
        let p = &model.programs[target.program];
        let Some(item) = self.item_of(target) else {
            // The name of a switch.
            return nodes.iter().for_each(|n| self.data(n, &[], None));
        };
        let mut containers: Vec<Definition> = Vec::new();
        let mut at = if matches!(target.definition, Definition::Item(_)) { p.items[item].parent } else { Some(item) };
        while let Some(i) = at {
            containers.push(Definition::Item(i));
            at = p.items[i].parent;
        }
        containers.extend(p.items[p.record_of(item)].file.map(Definition::File));
        let mut containers = containers.into_iter();
        for n in nodes {
            let name = name_of(n);
            let found = containers.find(|d| match *d {
                Definition::Item(i) => p.items[i].name.as_ref() == Some(&name),
                Definition::File(i) => p.files[i].name == name,
                _ => false,
            });
            if let Some(definition) = found {
                let outcome = Outcome::Resolved(Target { program: target.program, definition });
                self.references.push(Reference { name, qualifiers: Vec::new(), node: n.clone(), outcome });
            }
        }
    }

    // -- procedure names -----------------------------------------------------

    /// The section of this name which gives back a value, if there is one.
    fn returning_section(&self, name: &str) -> Option<usize> {
        let p = self.program();
        let returns = |i: &usize| {
            let header = p.procedures[*i].node.child_named("sectionParameters");
            header.is_some_and(|h| h.child_tokens().iter().any(|t| t.text().eq_ignore_ascii_case("RETURNING")))
        };
        let mut found = (0..p.procedures.len()).filter(|&i| p.procedures[i].is_section && p.procedures[i].name == name);
        found.find(returns)
    }

    fn procedure(&mut self, name_node: &Rc<Tree>, section: Option<Rc<Tree>>, place: Place) {
        let name = name_of(name_node);
        let model = self.model;
        let p = &model.programs[self.id];
        let named: Vec<usize> = (0..p.procedures.len()).filter(|&i| p.procedures[i].name == name).collect();
        let found: Vec<usize> = match &section {
            Some(s) => {
                let s = name_of(s);
                let in_s = |i: &usize| p.procedures[*i].section.is_some_and(|x| p.procedures[x].name == s);
                named.into_iter().filter(in_s).collect()
            }
            None => {
                // A paragraph of the current section goes before others.
                let is_near = |i: &usize| !p.procedures[*i].is_section && p.procedures[*i].section == place.section;
                let near: Vec<usize> = named.iter().copied().filter(is_near).collect();
                if near.len() == 1 && place.section.is_some() { near } else { named }
            }
        };
        let program = self.id;
        let target = |i: usize| Target { program, definition: Definition::Procedure(i) };
        let outcome = match found.as_slice() {
            [one] => Outcome::Resolved(target(*one)),
            [] => Outcome::Undefined,
            _ => Outcome::Ambiguous(found.iter().map(|&i| target(i)).collect()),
        };
        if let (Some(s), [one]) = (&section, found.as_slice()) {
            if let Some(x) = p.procedures[*one].section {
                let outcome = Outcome::Resolved(target(x));
                self.references.push(Reference { name: name_of(s), qualifiers: Vec::new(), node: s.clone(), outcome });
            }
        }
        let qualifiers = section.iter().map(|s| name_of(s)).collect();
        self.add(name, qualifiers, name_node, outcome, true);
    }

    fn add(&mut self, name: String, qualifiers: Vec<String>, node: &Rc<Tree>, outcome: Outcome, procedure: bool) {
        let full = std::iter::once(&name).chain(&qualifiers).map(|s| s.as_str()).collect::<Vec<_>>().join(" OF ");
        let what = match &outcome {
            Outcome::Undefined if procedure => Some(format!("there is no section or paragraph {full}")),
            Outcome::Undefined => Some(format!("{full} is not defined")),
            // Pro*COBOL: "Qualify elementary names to avoid ambiguity", as GROUP.ITEM (Pro*COBOL
            // Programmer's Guide 10.2, 4-17 and 4-18; 12.2, 4-18 and 4-19); its message PCB-00224
            // (Error Messages 9.2 to 11.2).
            Outcome::Ambiguous(t) if self.pro_cobol && self.in_host_name => Some(format!(
                "{full} is ambiguous: it has {} definitions; Pro*COBOL refuses it with PCB-00224 \"Ambiguously referenced variable\", \
                 and asks to qualify it as GROUP.ITEM (Pro*COBOL Programmer's Guide 10.2, 4-17 and 4-18). It runs if it is \
                 qualified, as :GROUP.{name} (OF and IN are not allowed in SQL statements, 4-18), or if only one of them is in \
                 a Declare Section, with DECLARE_SECTION=YES or MODE=ANSI (2-15, 2-18)",
                t.len()
            )),
            Outcome::Ambiguous(t) => Some(format!("{full} is ambiguous: it has {} definitions", t.len())),
            _ => None,
        };
        if let Some(text) = what {
            if self.reported.insert((full, procedure)) {
                // Global names can also come from the containing programs.
                let mut complete = true;
                let mut program = Some(self.id);
                while let Some(id) = program {
                    complete &= self.model.programs[id].gaps.is_empty();
                    program = self.model.programs[id].parent;
                }
                let warned = matches!(outcome, Outcome::Undefined)
                    && self.rules.warns_after_constant_conditions == Some(true)
                    && crate::never::is_only_warned(node, &|n| self.constant_value(n));
                let (certainty, text) = if warned {
                    (Certainty::Remark, format!("{text}, which cobc only warns about after a condition on constants"))
                } else if complete || matches!(outcome, Outcome::Ambiguous(_)) {
                    (Certainty::Sure, text)
                } else {
                    (Certainty::Unsure, format!("{text} (it may be in a copybook or other text which was not understood)"))
                };
                let id = match outcome {
                    Outcome::Ambiguous(_) => ids::NAMES_AMBIGUOUS,
                    _ if procedure => ids::NAMES_NO_PROCEDURE,
                    _ => ids::NAMES_UNDEFINED,
                };
                self.issues.push(Issue { id, certainty, text, node: node.clone() });
            }
        }
        self.references.push(Reference { name, qualifiers, node: node.clone(), outcome });
    }
}

/// Whether the qualifiers appear in the chain, in order.
pub(crate) fn qualifies(chain: &[&str], qualifiers: &[String]) -> bool {
    let mut chain = chain.iter();
    qualifiers.iter().all(|q| chain.any(|c| c == q))
}
