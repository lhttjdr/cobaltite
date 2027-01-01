//! Third pass: what each name stands for.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::of_dialect::Colons;

use crate::assigned::Part;
use crate::syntax::*;
use crate::*;
use crate::ids;

/// The qualifier which follows `name` in `clause`, such as `OF G`.
pub(crate) fn qualifier_after(clause: &Rc<Tree>, name: &Rc<Tree>) -> Option<Rc<Tree>> {
    let next = clause.children().into_iter().skip(name.child_index() as usize + 1).find(|n| !n.is_token());
    next.filter(|n| n.is_node_named("qualifier"))
}

/// The operand of the KEY phrase of a READ or START statement: the first data-name, split-key-name or literal after its
/// KEY word, not that of a WHILE KEY ... LIKE phrase.
fn key_operand(statement: &Rc<Tree>) -> Option<Rc<Tree>> {
    let mut prev = String::new();
    let mut after_key = false;
    for p in crate::assigned::parts(statement) {
        match p {
            Part::Word(w) => {
                if w == "KEY" {
                    after_key = prev != "WHILE";
                }
                prev = w;
            }
            Part::Node(n) if after_key => match n.name() {
                Some("identifier" | "qualifiedDataName") => return Some(n),
                Some("literal") => return None,
                _ => {}
            },
            _ => {}
        }
    }
    None
}

/// [MF] Whether a SELECT statement declares an indexed file: ORGANIZATION IS INDEXED, or a RECORD KEY or ALTERNATE
/// RECORD KEY clause (RM/COBOL Language Reference 12, pp. 86, 380, 416).
fn select_is_indexed(select: &Rc<Tree>) -> bool {
    select.children().iter().any(|n| n.is_node_named("recordKeyClause") || n.is_node_named("alternateRecordKeyClause"))
        || select
            .children()
            .iter()
            .filter(|n| n.is_node_named("organizationClause"))
            .any(|n| text_of(n).to_uppercase().split_whitespace().any(|w| w == "INDEXED"))
}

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
        let arrays: HashSet<String> =
            crate::described::in_header(&model.programs[id]).iter().filter(|d| d.is_array && crate::described::record_of(items, d).is_none()).map(|d| name_of(&d.name)).collect();
        let mut r = Resolver { model, id, rules: &model.programs[id].settings.rules, cics, dli, hirdb, pro_cobol: options.pro_cobol, declared: declared.as_deref(), in_host_name: false, clash: false, entries, in_type: None, provided: None, procedure_names: model.programs[id].procedures.iter().map(|p| p.name.as_str()).collect(), locals: arrays.clone(), arrays, visible: HashSet::new(), references, issues, reported, dereferences: Vec::new(), unknown_dereferences: Vec::new(), codes: &options.source_bytes, written: None, in_other_codes: false };
        r.walk(&unit, Place::default());
        let (references, issues, dereferences, unknown) = (r.references, r.issues, r.dereferences, r.unknown_dereferences);
        let p = &mut model.programs[id];
        p.dereferences.extend(dereferences);
        p.unknown_dereferences.extend(unknown);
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
    /// The name being added is a host variable which Pro*COBOL takes, but which its generated code names
    /// by qualifiers that do not tell it apart for the compiler ([`Self::host_candidates`]).
    clash: bool,
    /// The items by their node.
    entries: HashMap<*const Tree, ItemId>,
    /// The names of the paragraphs and sections of the program, to tell whether a name in an SQL
    /// statement is one of them without going through all of them for each name (docs/execution/performance.md,
    /// "Language server: latency per edit").
    procedure_names: HashSet<&'a str>,
    /// The TYPEDEF whose description we are in.
    in_type: Option<ItemId>,
    /// What the name we are at could be, beside those which are declared.
    provided: Option<Provided>,
    /// The parameters and the returned item of the parameterized section we are in, which its
    /// header declares (GUID-5F718DAC of Visual COBOL 9.0). Their types are not known here.
    locals: HashSet<String>,
    /// The arrays of managed COBOL which the header of the unit describes, known in all of it as `locals`: they have no item,
    /// as a table of locals has none.
    arrays: HashSet<String>,
    /// The items of these which the current blocks declare: their records, see [`BlockLocal`].
    visible: HashSet<ItemId>,
    references: Vec<Reference>,
    issues: Vec<Issue>,
    /// [MF] What stands for the storage at the address in a pointer.
    dereferences: Vec<Dereference>,
    unknown_dereferences: Vec<UnknownDereference>,
    /// Undefined names are reported once.
    reported: HashSet<(String, bool)>,
    /// The codes of the characters of the source which the encoding has more than one code for
    /// ([`Options::source_bytes`]): a name with one of them is not that with the other
    /// ([`Self::written_alike`]).
    codes: &'a cobaltite_core::sources::SourceBytes,
    /// The name being added is not defined, but one of its text is, in other codes.
    in_other_codes: bool,
    /// The name whose definitions are looked for, and its qualifiers, which they and their containers
    /// must be written alike with.
    written: Option<(Rc<Tree>, Vec<Rc<Tree>>)>,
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
                | "renamesClause" | "indexedBy" | "usageClause" | "typeNameTypeClause"
                | "sameAsClause" | "constantEntry" | "communicationDescriptionEntry" | "sectionName"
                | "paragraphName" | "functionName" | "copyStatement" | "replaceStatement" | "directive"
                | "execTextDataStatement" | "cicsValue" | "unknown" | "water" => continue,
                // A picture clause of the data division names nothing; one in ACCEPT or DISPLAY has the
                // name after DEPENDING ON or LOCALE SIZE IS (design/reads.md).
                "pictureClause" if node.ancestor("statement").is_none() => continue,

                "execSQLStatement" | "execCICSStatement" | "execHTMLStatement" => {
                    for n in embedded::names(&c, self.pro_cobol, false) {
                        // Pro*COBOL puts the action of WHENEVER at each SQL statement in its scope,
                        // also in the program units after it, so its paragraph is one of the program
                        // of that statement (G 8-15, 8-17): cobaltite_ir looks for it there. Without
                        // such a statement it is not used, and not an error (12.2, 8-14).
                        let elsewhere = self.pro_cobol
                            && c.is_node_named("execSQLStatement")
                            && !self.procedure_names.contains(name_of(&n.node).as_str());
                        if n.is_procedure {
                            if !elsewhere {
                                self.procedure(&n.node, None, place);
                            }
                        } else {
                            let name = n.name.unwrap_or_else(|| name_of(&n.node));
                            // Text in HTML can look like a variable.
                            if !c.is_node_named("execHTMLStatement") || !self.candidates(&name, &[]).is_empty() {
                                self.in_host_name = crate::pro_cobol::is_host_variable(&n.node);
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
                // [MF] "Subsequent assignments within any one ASSIGN clause are documentary only" (HRLHLHPDF209): only the first
                // name stands for something.
                "name" | "dataName" if (is("assignToClause") || is("diskClause")) && self.is_documentary(node, &c) => continue,
                // [MF] The name after a device, such as PRINTER or DISK, can be a word which is only for the operating system, as in
                // ASSIGN TO name (HRLHLHPDF209: "external-file-reference, data-name-1 or literal-1").
                "dataName" if is("diskClause") && self.is_word_after_device(node, &c) => continue,
                // [MF] The name which a split key gets here (HRLHLHPDF209).
                "identifier" if is("recordKeyDefinition") && node.has_child("dataName") => continue,
                "dataName" if is("recordKeyDefinition") || is("diskClause") => {
                    let mut qualifiers = qualifier_after(node, &c).map(|q| q.children_named("dataName").to_vec()).unwrap_or_default();
                    if is("recordKeyDefinition") {
                        if let Some(file) = self.implicit_key_file(&c) {
                            if !qualifiers.last().is_some_and(|q| name_of(q).eq_ignore_ascii_case(&name_of(&file))) {
                                qualifiers.push(file);
                            }
                        }
                    }
                    self.data(&c, &qualifiers, None);
                    continue;
                }
                "dataName" if is("valueOfFileId") || is("generateStatement") || is("sumClause") => {
                    let qualifiers = qualifier_after(node, &c).map(|q| q.children_named("dataName").to_vec()).unwrap_or_default();
                    self.data(&c, &qualifiers, None);
                    continue;
                }
                "qualifier" if is("recordKeyDefinition") || is("diskClause") || is("assignToClause") || is("valueOfFileId") || is("generateStatement") || is("sumClause") => continue,
                "octalLiteral" => {
                    self.octal_literal(&c);
                    continue;
                }
                "alphanumericHexadecimal" => {
                    self.hexadecimal_literal(&c);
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
                    let own = header.iter().flat_map(|h| all_below(h, "dataName")).map(|n| name_of(&n)).chain(self.arrays.iter().cloned()).collect();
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
                "setStatement" | "moveStatement" => {
                    let since = self.references.len();
                    self.walk(&c, place);
                    self.types_match(&c, since);
                    continue;
                }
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
                        let mut qualifiers: Vec<Rc<Tree>> =
                            c.child_named("qualifier").map(|q| crate::syntax::qualifier_names(&q)).unwrap_or_default();
                        if let Some(file) = self.implicit_key_file(&name) {
                            if !qualifiers.last().is_some_and(|q| name_of(q).eq_ignore_ascii_case(&name_of(&file))) {
                                qualifiers.push(file);
                            }
                        }
                        if self.dereferences(&c, &name, &qualifiers) {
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
                "managedExpression" if self.member_of_own(&c, place) => continue,
                // [MF] DATA AT pointer, name AT pointer, pointer AS typedef :: name, pointer :: DATA.
                "pointerDereference" => {
                    self.pointer_dereference(&c, place);
                    continue;
                }
                // [MF] DISPLAY name AT pointer, ACCEPT name AT pointer.
                "identifier" if self.screen_dereference(&c, node, place) => continue,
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
                    let qualifiers = qualifier_after(node, &c).map(|q| q.children_named("dataName").to_vec()).unwrap_or_default();
                    let can_be_item = self.model.programs[self.id].rules_of_assigned(&c).assign_to_items != Some(false) || has_dynamic(node);
                    if can_be_item && (!qualifiers.is_empty() || !self.candidates(&name_of(&c), &[]).is_empty()) {
                        self.data(&c, &qualifiers, None);
                    }
                    continue;
                }
                // SET ... TO name. An `integer` in it, as LENGTH OF A, is walked for the names it has.
                "name" if !c.has_child("integer") && is("to") && node.parent().is_some_and(|p| p.is_node_named("setStatement")) => {
                    self.data(&c, &[], None);
                    continue;
                }
                "name" if !c.has_child("integer") && is("classType") => {
                    self.data(&c, &[], None);
                    continue;
                }
                _ => {}
            }
            self.walk(&c, place);
        }
    }

    /// `X"41"`: pairs of hexadecimal digits, or an odd number of them where the dialect takes it ([`OddDigits`]). The spaces at the end of a line which a hyphen continues are in the literal
    /// (HRLHLHCPRO01U070), so one which goes on before the end of the line has them.
    fn hexadecimal_literal(&mut self, node: &Rc<Tree>) {
        let text = text_of(node);
        let inside = text.get(1..).and_then(|t| t.strip_prefix(['"', '\'']).and_then(|t| t.strip_suffix(['"', '\''])));
        let odd = OddDigits::of(&self.model.programs[self.id].settings);
        if inside.is_some_and(|digits| hexadecimal_bytes(digits, odd).is_none()) {
            // The words of the lowering, which tells it for what it reads.
            self.issues.push(Issue { id: ids::LITERALS_HEXADECIMAL, certainty: Certainty::Sure, text: format!("{text} is not a hexadecimal literal"), node: node.clone() });
        }
    }

    /// `%377`, with `-fhp-octal-literals` of cobc 3.2; `o"52"` of Micro Focus (UDT064).
    fn octal_literal(&mut self, node: &Rc<Tree>) {
        let text = text_of(node);
        let told = match (self.rules.hp_octal_literals, octal_literal(&text)) {
            _ if !text.starts_with('%') => (Certainty::Unsure, octal_literal_refused(&text, self.rules)),
            (Some(true), Some(_)) => return,
            (Some(true), None) => (Certainty::Sure, format!("{text} is no octal literal, which has up to 22 digits from 0 to 7")),
            (Some(false), _) => (Certainty::Sure, format!("{text} is an octal literal of HP COBOL, which needs -fhp-octal-literals")),
            (None, _) => (Certainty::Unsure, format!("not supported: the octal literal {text}, as the rules do not tell whether there are such literals")),
        };
        self.issues.push(Issue { id: ids::LITERALS_OCTAL, certainty: told.0, text: told.1, node: node.clone() });
    }

    /// [MF] `P1::X`, the X at the address in the pointer P1 (format 1 of Pointer Dereferencing,
    /// la9sNSuv1cVrJ577_SFSKA of Visual COBOL 10.0), whose X "can be qualified with :: qualification
    /// but not with the OF keyword": the pointer is the outermost name. A name before `::` which is a
    /// pointer is this, not a qualifier (format 5 of HRLHLHCLANU045F001 of 9.0), as a pointer has no
    /// items; nor is one which is an object, whose members managed COBOL names so. That format came
    /// with 9.0 and is reported before it. Whether it is done here.
    fn dereferences(&mut self, node: &Rc<Tree>, name: &Rc<Tree>, qualifiers: &[Rc<Tree>]) -> bool {
        let colons = node.child_named("qualifier").is_some_and(|q| q.child_tokens().iter().any(|t| t.text() == ":"));
        let Some(first) = qualifiers.first().filter(|_| colons) else { return false };
        let wanted: Vec<String> = qualifiers[1..].iter().map(|q| name_of(q)).collect();
        let usage = |t: &Target| self.item_of(*t).map(|i| self.model.programs[t.program].items[i].usage.clone());
        let usages: Vec<Option<Usage>> = self.candidates(&name_of(first), &wanted).iter().map(usage).collect();
        let outermost = qualifiers.last().expect("there is one");
        let pointer = self.is_pointer_name(outermost);
        // An object before `::` has members, which managed COBOL accesses so (memberAccess).
        if usages.iter().any(|u| matches!(u, Some(Usage::ObjectReference))) {
            self.data(first, &qualifiers[1..], None);
            return true;
        }
        // [Fujitsu] `::` is only the in-line method invocation, of an object, a class or an enum
        // (12.3.4.2, p. 572 of NetCOBOL V12.2): never a qualification, so it is not read as one.
        if !pointer && self.rules.dialect().colons == Colons::InLineMethods {
            let text = format!(
                "not supported: {}, an in-line method invocation (12.3.4.2, p. 572 of NetCOBOL V12.2), as what is before :: is no object reference",
                text_of(node)
            );
            self.issues.push(Issue { id: ids::QUALIFICATION_METHOD, certainty: Certainty::Sure, text, node: node.clone() });
            self.data(first, &qualifiers[1..], None);
            return true;
        }
        if !pointer && !self.rules.mf_has_qualification_with_colons() {
            let text = format!("{}: qualification with :: came with 9.0, level 22 (Cumulative Changes 10.0, p. 22)", text_of(node));
            self.issues.push(Issue { id: ids::QUALIFICATION_LEVEL, certainty: Certainty::Sure, text, node: node.clone() });
        }
        if !pointer {
            return false;
        }
        self.dereference_level(node);
        let inner = &qualifiers[..qualifiers.len() - 1];
        match self.pointer_record(node, outermost, None) {
            Some(record) => self.dereference_name(node, name, inner, outermost, record),
            None => self.dereference_unknown(node, outermost),
        }
        true
    }

    /// Whether all the items which a name can stand for are pointers to data.
    fn is_pointer_name(&self, node: &Rc<Tree>) -> bool {
        let usage = |t: &Target| self.item_of(*t).map(|i| self.model.programs[t.program].items[i].usage.clone());
        let usages: Vec<Option<Usage>> = self.candidates(&name_of(node), &[]).iter().map(usage).collect();
        !usages.is_empty() && usages.iter().all(|u| matches!(u, Some(Usage::Pointer)))
    }

    /// [MF] Pointer Dereferencing came with 10.0, level 23 ("improvements have been made in the
    /// ability to dereference pointers using both the DATA...AT and :: (colon-colon) syntax",
    /// Cumulative Changes 12.0, p. 32), boxed MF (la9sNSuv1cVrJ577_SFSKA of Visual COBOL 10.0), so
    /// FLAG reports it for every dialect but MF: for what the parser cannot tell from a name, as it
    /// does with the marks of `pointerDereference`.
    fn dereference_level(&mut self, node: &Rc<Tree>) {
        let text = text_of(node);
        if matches!(self.rules.dialect().colons, Colons::None | Colons::Names) {
            let text = format!(
                "{text}: pointer dereferencing came with 10.0, level 23 (Cumulative Changes 12.0, p. 32); \
                 What's New 9.0 (GUID-66AAEFB6) names :: as a qualifier for data names and when dereferencing pointers, \
                 but no page of 9.0 gives its form"
            );
            self.issues.push(Issue { id: ids::DEREFERENCE_LEVEL, certainty: Certainty::Sure, text, node: node.clone() });
        }
        let (flag, flag_as) = (self.program().settings.flag.clone(), self.program().settings.flag_as);
        if let Some(flag) = flag.filter(|f| f != "MF" && matches!(flag_as, Some('S' | 'E'))) {
            let severity = flag_as.unwrap_or('S');
            let text = format!(
                "{text}: Micro Focus with FLAG\"{flag}\" and FLAGAS\"{severity}\" does not take pointer dereferencing, as {flag} does not have it (Pointer Dereferencing, boxed MF, la9sNSuv1cVrJ577_SFSKA of Visual COBOL 10.0)."
            );
            self.issues.push(Issue { id: ids::DEREFERENCE_FLAG, certainty: Certainty::Sure, text, node: node.clone() });
        }
    }

    /// The TYPEDEF which is at the address in a pointer: that of AS (`coerced`), or the one of the
    /// pointer, USAGE POINTER TO typedef-name-1. The pointer is resolved. `None`, with an issue,
    /// if the name is no pointer or the pointer is not typed.
    fn pointer_record(&mut self, node: &Rc<Tree>, pointer: &Rc<Tree>, coerced: Option<&Rc<Tree>>) -> Option<ItemId> {
        self.data(pointer, &[], None);
        let found = self.references.last().filter(|r| Rc::ptr_eq(&r.node, pointer)).map(|r| r.outcome.clone());
        let Some(Outcome::Resolved(Target { program, definition: Definition::Item(item) })) = found else { return None };
        let text = text_of(node);
        let p = &self.model.programs[program];
        let name = name_of(pointer);
        if p.items[item].usage != Usage::Pointer {
            let text = format!("{text}: {name} is no pointer, so nothing is at its address (Pointer Dereferencing, la9sNSuv1cVrJ577_SFSKA of Visual COBOL 10.0)");
            self.issues.push(Issue { id: ids::DEREFERENCE_NOT_POINTER, certainty: Certainty::Sure, text, node: node.clone() });
            return None;
        }
        let typed = match coerced {
            Some(t) => {
                let wanted = name_of(t);
                let p = self.program();
                let found = p.items.iter().position(|x| x.is_type() && x.name.as_deref() == Some(wanted.as_str()));
                let Some(record) = found else {
                    let text = format!("{text}: there is no TYPEDEF {wanted} in this program for AS");
                    self.issues.push(Issue { id: ids::DEREFERENCE_NO_TYPEDEF, certainty: Certainty::Sure, text, node: t.clone() });
                    return None;
                };
                let outcome = Outcome::Resolved(Target { program: self.id, definition: Definition::Item(record) });
                self.references.push(Reference { name: wanted, qualifiers: Vec::new(), node: t.clone(), outcome });
                Some((self.id, record))
            }
            None => p.items[item].points_to,
        };
        match typed {
            Some((program, record)) if program == self.id => Some(record),
            Some(_) => {
                let text = format!("not supported: {text}, as the TYPEDEF of {name} is of a program which contains this one");
                self.issues.push(Issue { id: ids::DEREFERENCE_OUTER_TYPEDEF, certainty: Certainty::Sure, text, node: node.clone() });
                None
            }
            None => {
                let text = format!(
                    "{text}: {name} is no typed pointer, so only DATA with a reference modification can be at its address: \"pointer-1 must be typed unless used with the DATA keyword\" (Syntax Rules, la9sNSuv1cVrJ577_SFSKA of Visual COBOL 10.0)"
                );
                self.issues.push(Issue { id: ids::DEREFERENCE_UNTYPED, certainty: Certainty::Sure, text, node: node.clone() });
                None
            }
        }
    }

    /// A name of an item of the TYPEDEF `record`, which is at the address in `pointer`.
    fn dereference_name(&mut self, node: &Rc<Tree>, name: &Rc<Tree>, qualifiers: &[Rc<Tree>], pointer: &Rc<Tree>, record: ItemId) {
        let outer = self.in_type.replace(record);
        self.data(name, qualifiers, None);
        self.in_type = outer;
        let found = self.references.last().filter(|r| Rc::ptr_eq(&r.node, name)).map(|r| r.outcome.clone());
        let Some(Outcome::Resolved(Target { program, definition })) = found else {
            self.dereference_unknown(node, pointer);
            return;
        };
        let p = self.program();
        match definition {
            Definition::Item(i) if program == self.id && p.record_of(i) == record => {
                self.dereferences.push(Dereference { node: name.clone(), pointer: pointer.clone(), record });
            }
            _ => {
                let typedef = p.items[record].name.clone().unwrap_or_default();
                let text = format!(
                    "{}: {} is not in {typedef}, which is at the address in {} (Syntax Rules, la9sNSuv1cVrJ577_SFSKA of Visual COBOL 10.0)",
                    text_of(node),
                    name_of(name),
                    name_of(pointer)
                );
                self.issues.push(Issue { id: ids::DEREFERENCE_NOT_IN_RECORD, certainty: Certainty::Sure, text, node: node.clone() });
                self.dereference_unknown(node, pointer);
            }
        }
    }

    /// A dereference of which the storage is not known: an issue tells why.
    fn dereference_unknown(&mut self, node: &Rc<Tree>, pointer: &Rc<Tree>) {
        self.unknown_dereferences.push(UnknownDereference { node: node.clone(), pointer: pointer.clone() });
    }

    /// `pointerDereference`: DATA AT pointer, name AT pointer, pointer :: DATA, and pointer AS
    /// typedef :: name.
    fn pointer_dereference(&mut self, node: &Rc<Tree>, place: Place) {
        let Some(form) = node.children().into_iter().find(|c| !c.is_token()) else { return };
        let Some(pointer) = form.child_named("dataName") else { return };
        let coerced = form.child_named("typedefName");
        for m in form.children_named("referenceModifier") {
            self.walk(&m, place);
        }
        let name = form.child_named("qualifiedDataName");
        let has_modifier = form.has_child("referenceModifier");
        let typed = match (&name, has_modifier) {
            // An untyped pointer with DATA and a reference modification.
            (None, true) if coerced.is_none() && !self.is_typed_pointer(&pointer) => {
                self.data(&pointer, &[], None);
                let text = format!(
                    "not supported: {}, the bytes at the address in an untyped pointer, which have no TYPEDEF to be the storage of (Pointer Dereferencing, la9sNSuv1cVrJ577_SFSKA of Visual COBOL 10.0)",
                    text_of(node)
                );
                self.issues.push(Issue { id: ids::DEREFERENCE_UNTYPED_DATA, certainty: Certainty::Sure, text, node: node.clone() });
                self.dereference_unknown(node, &pointer);
                return;
            }
            _ => self.pointer_record(node, &pointer, coerced.as_ref()),
        };
        let Some(record) = typed else {
            self.dereference_unknown(node, &pointer);
            for s in name.iter().flat_map(|q| q.children_named("subscript")) {
                self.walk(&s, place);
            }
            return;
        };
        match name {
            Some(q) => {
                let Some(dn) = q.child_named("dataName") else { return };
                let qualifiers: Vec<Rc<Tree>> = q.child_named("qualifier").map(|q| crate::syntax::qualifier_names(&q)).unwrap_or_default();
                self.dereference_name(node, &dn, &qualifiers, &pointer, record);
                for s in q.children_named("subscript") {
                    self.walk(&s, place);
                }
            }
            None => {
                let typedef = self.program().items[record].name.clone().unwrap_or_default();
                let outcome = Outcome::Resolved(Target { program: self.id, definition: Definition::Item(record) });
                self.references.push(Reference { name: typedef, qualifiers: Vec::new(), node: node.clone(), outcome });
                self.dereferences.push(Dereference { node: node.clone(), pointer, record });
            }
        }
    }

    /// [MF] "If a typed pointer is set or moved to another typed pointer, the types must match ...
    /// Also, if a typed pointer is set to the address of a typed item ... the types must again
    /// match. Pointer coercion can be specified after the pointer or ADDRESS OF identifier to ensure
    /// the types match", but a pointer to a type of PIC X "can point to any data of PIC X(n) and vice
    /// versa" (USAGE, orn0QZ4XgkL2ETAB_kfGIw of Visual COBOL 10.0); without AS the examples "would
    /// produce syntax errors" (SxqxYvQ3NfNo9YB4zwNvCw). Of SET and MOVE, `s`, whose references begin with `since`.
    fn types_match(&mut self, s: &Rc<Tree>, since: usize) {
        use crate::pointer_coercion::{address_moves, coercion_not_allowed, looks_at_names, moves_as_set, From};
        let is_move = s.is_node_named("moveStatement");
        let settings = self.program().settings.clone();
        // GnuCOBOL takes a pointer in MOVE as it is.
        if is_move && !moves_as_set(&settings) {
            return;
        }
        let looks_at_names = looks_at_names(&settings);
        for of in address_moves(s) {
            let From::Value(value) = of.from else { continue };
            let mut receivers = of.receivers;
            let is_address = |r: &Self, n: &Rc<Tree>| n.is_node_named("addressOf") || r.is_pointer_operand(n, since);
            if is_move {
                let is_moved = is_address(self, &value.node) || receivers.iter().any(|r| r.node.is_node_named("addressOf"));
                if let Some(text) = settings.rules.pointer_in_move_refused().filter(|_| is_moved) {
                    self.issues.push(Issue { id: ids::MOVES_KINDS, certainty: Certainty::Sure, text, node: s.clone() });
                    return;
                }
            }
            // The names behind AS, which are no TYPEDEF: of the value and of each receiver.
            let unknown = |r: &mut Self, end: &crate::pointer_coercion::End| {
                let Some((name, node)) = end.wanted().filter(|_| is_address(r, &end.node)) else { return false };
                let text = match is_move.then(|| coercion_not_allowed(&settings, &text_of(s))).flatten() {
                    Some(text) => text,
                    None if looks_at_names && !crate::pointer_coercion::is_typedef(r.model, r.id, &name) => format!("{}: there is no TYPEDEF {name} in this program for AS", text_of(s)),
                    None => return false,
                };
                r.issues.push(Issue { id: ids::DEREFERENCE_NO_TYPEDEF, certainty: Certainty::Sure, text, node });
                true
            };
            let is_value_unknown = unknown(self, &value);
            receivers.retain(|r| !unknown(self, r));
            if is_value_unknown {
                continue;
            }
            // Elsewhere no page tells of AS behind a receiver of SET, and what stands up to one with it is taken as it is.
            if !looks_at_names {
                let compared = receivers.iter().rposition(|r| r.coercion.is_some()).map_or(0, |last| last + 1);
                receivers.drain(..compared);
            }
            let Some(from) = self.type_of_operand(&value.node, value.coercion.as_ref(), true, since) else { continue };
            for r in receivers {
                let Some(to) = self.type_of_operand(&r.node, r.coercion.as_ref(), r.node.is_node_named("addressOf"), since) else { continue };
                if to == from || self.is_pic_x_type(to) || self.is_pic_x_type(from) {
                    continue;
                }
                // An object view which `pointer_coercion` left, as its name is no TYPEDEF.
                let is_view = value.coercion.as_ref().is_none_or(|c| c.is_node_named("objectView"));
                if let Some((wanted, name)) = value.wanted().filter(|_| is_view) {
                    let text = format!("{}: there is no TYPEDEF {wanted} in this program for AS", text_of(s));
                    // Told at AS.
                    self.issues.push(Issue { id: ids::DEREFERENCE_NO_TYPEDEF, certainty: Certainty::Sure, text, node: name.parent().unwrap_or(name) });
                    continue;
                }
                let p = self.program();
                let (a, b) = (p.items[to].name.clone().unwrap_or_default(), p.items[from].name.clone().unwrap_or_default());
                let text = format!(
                    "{}: {} is a pointer to {a}, and {} is of {b}: the types must match, which AS can make them (USAGE, orn0QZ4XgkL2ETAB_kfGIw of Visual COBOL 10.0)",
                    text_of(s),
                    text_of(&r.node).to_uppercase(),
                    text_of(&value.node).to_uppercase()
                );
                self.issues.push(Issue { id: ids::DEREFERENCE_TYPES, certainty: Certainty::Sure, text, node: s.clone() });
            }
        }
    }

    /// The item which an operand of SET or MOVE is, with its program.
    fn item_of_operand(&self, node: &Rc<Tree>, since: usize) -> Option<(ProgramId, ItemId)> {
        let name = match node.name().unwrap_or_default() {
            "qualifiedDataName" => node.child_named("dataName")?,
            // SET ... TO name
            "name" => node.clone(),
            "identifier" => first_below(node, "qualifiedDataName")?.child_named("dataName")?,
            _ => return None,
        };
        self.item_named(&name, since)
    }

    fn item_named(&self, name: &Rc<Tree>, since: usize) -> Option<(ProgramId, ItemId)> {
        let found = self.references[since..].iter().rev().find(|r| Rc::ptr_eq(&r.node, name))?;
        let Outcome::Resolved(Target { program, definition: Definition::Item(i) }) = found.outcome else { return None };
        Some((program, i))
    }

    fn is_pointer_operand(&self, node: &Rc<Tree>, since: usize) -> bool {
        // A part of a pointer is characters.
        own_part(node).is_none() && self.item_of_operand(node, since).is_some_and(|(program, i)| self.model.programs[program].items[i].usage == Usage::Pointer)
    }

    /// The TYPEDEF of an operand of SET or MOVE: that of AS, the one a typed pointer points to, or with
    /// `address`, the one of the item whose address ADDRESS OF is.
    fn type_of_operand(&self, node: &Rc<Tree>, coerced: Option<&Rc<Tree>>, address: bool, since: usize) -> Option<ItemId> {
        let p = self.program();
        if let Some(t) = coerced.and_then(|c| c.child_named("typedefName")) {
            let wanted = name_of(&t);
            return p.items.iter().position(|x| x.is_type() && x.name.as_deref() == Some(wanted.as_str()));
        }
        let is_address = node.is_node_named("addressOf");
        let (program, i) = match is_address {
            true if crate::syntax::is_program_address(node) || !address => return None,
            true => self.item_named(&first_below(node, "qualifiedDataName")?.child_named("dataName")?, since)?,
            false => self.item_of_operand(node, since)?,
        };
        let item = &self.model.programs[program].items[i];
        let typed = if is_address { item.type_of } else { item.points_to.filter(|_| item.usage == Usage::Pointer) };
        typed.filter(|&(q, _)| q == self.id).map(|(_, t)| t)
    }

    /// A TYPEDEF which is of PIC X, elementary and alphanumeric.
    fn is_pic_x_type(&self, record: ItemId) -> bool {
        let item = &self.program().items[record];
        !item.is_group() && item.picture.as_ref().is_some_and(|p| p.category == Category::Alphanumeric)
    }

    /// Whether a name stands for a pointer with a TYPEDEF.
    fn is_typed_pointer(&self, node: &Rc<Tree>) -> bool {
        let candidates = self.candidates(&name_of(node), &[]);
        candidates.iter().any(|t| self.item_of(*t).is_some_and(|i| self.model.programs[t.program].items[i].points_to.is_some()))
    }

    /// [MF] DISPLAY and ACCEPT with a name, and AT with a pointer after it, which is format 2 of
    /// Pointer Dereferencing ("display array1(2) at p1", SxqxYvQ3NfNo9YB4zwNvCw of Visual COBOL
    /// 10.0), not the position on the screen. Whether it is this.
    fn screen_dereference(&mut self, operand: &Rc<Tree>, parent: &Rc<Tree>, place: Place) -> bool {
        let Some(at) = screen_at(operand, parent) else { return false };
        let Some(pointer) = at_pointer(&at).filter(|p| self.is_pointer_name(p)) else { return false };
        let Some(q) = first_below(operand, "qualifiedDataName").filter(|q| !q.has_child("qualifier")) else { return false };
        let Some(dn) = q.child_named("dataName") else { return false };
        self.dereference_level(operand);
        match self.pointer_record(operand, &pointer, None) {
            Some(record) => self.dereference_name(operand, &dn, &[], &pointer, record),
            None => self.dereference_unknown(operand, &pointer),
        }
        for s in q.children_named("subscript") {
            self.walk(&s, place);
        }
        if let Some(m) = own_part(operand) {
            self.walk(&m, place);
        }
        true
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
        let modifier = high_low_modifier(node);
        // [MF] ptr1::array1(2)(2:1): format 1 of Pointer Dereferencing, the subscripts after the
        // component (Syntax Rules, la9sNSuv1cVrJ577_SFSKA of Visual COBOL 10.0).
        if self.is_pointer_name(&names[0].0) {
            self.dereference_level(node);
            let (pointer, subscripts) = &names[0];
            if !subscripts.is_empty() {
                let text = format!("{}: the pointer {} cannot have subscripts here (Syntax Rules, la9sNSuv1cVrJ577_SFSKA of Visual COBOL 10.0)", text_of(node), texts[0]);
                self.issues.push(Issue { id: ids::DEREFERENCE_SUBSCRIPTS, certainty: Certainty::Sure, text, node: node.clone() });
            }
            if let Some(record) = self.pointer_record(node, pointer, None) {
                let qualifiers: Vec<Rc<Tree>> = names[1..names.len() - 1].iter().rev().map(|(n, _)| n.clone()).collect();
                let (name_node, _) = names.last().expect("there are two names at least");
                self.dereference_name(node, name_node, &qualifiers, pointer, record);
            }
            for s in names.iter().flat_map(|(_, s)| s).chain(&modifier) {
                self.walk(s, place);
            }
            return true;
        }
        let is_data = !first.is_empty() && first.iter().all(|u| u.is_some() && !matches!(u, Some(Usage::ObjectReference | Usage::Pointer)));
        if !is_data || self.candidates(last, &wanted).is_empty() {
            return false;
        }
        let text = text_of(node);
        // A reference modification alone is that of format 5 without subscripts.
        let has_subscripts = names.iter().any(|(_, s)| !s.is_empty());
        if has_subscripts && matches!(self.rules.dialect().colons, Colons::None | Colons::Names) {
            let text = format!(
                "{text}: qualification with :: and subscripts came with 10.0, level 23 (Qualification, MINrWe_o30Xc_kMAiR6GUg of Visual COBOL 10.0; format 5 of 9.0, GUID-CC7AE3C9, has no subscripts)"
            );
            self.issues.push(Issue { id: ids::QUALIFICATION_LEVEL, certainty: Certainty::Sure, text, node: node.clone() });
        }
        let (flag, flag_as) = (self.program().settings.flag.clone(), self.program().settings.flag_as);
        if let Some(flag) = flag.filter(|f| has_subscripts && f != "MF" && matches!(flag_as, Some('S' | 'E'))) {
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
        for s in names.iter().flat_map(|(_, s)| s).chain(&modifier) {
            self.walk(s, place);
        }
        true
    }

    /// [MF] `SELF::N` is the item N of the object, also where the method has an item N of its own
    /// (`set self::"gpa" to gpa`, GUID-C5989ABA of Enterprise Developer 11.0), and `SELF::G::X` is X in
    /// its group G. `TYPE C::N` and `C::"N"` are the STATIC item N of the class C the statement is in
    /// ([`Self::class_around`]), or of another one of the source ([`Self::open_static_of`]). Not so for
    /// the name of a method or property of the object, and nothing is said about a name which is none of these: it can be a member of a class this one inherits from.
    fn member_of_own(&mut self, node: &Rc<Tree>, place: Place) -> bool {
        let parts: Vec<Rc<Tree>> = node.children().into_iter().filter(|c| c.is_node()).collect();
        let Some((base, members)) = parts.split_first() else { return false };
        let words = name_of(base);
        let is_special = base.is_node_named("identifier_format6");
        let is_self = is_special && words == "SELF";
        let of_class = match base.name() {
            Some("type") => Some(words.strip_prefix("TYPE").filter(|n| n.starts_with(char::is_whitespace)).unwrap_or(&words).trim()),
            Some("identifier_format2") => Some(words.trim()),
            _ => None,
        };
        // SELFCLASS is the class of the object, whose items are not those of the object.
        let class = if is_special && words == "SELFCLASS" { self.innermost_class() } else { of_class.and_then(|name| self.class_around(name)) };
        let other = of_class.filter(|_| class.is_none()).and_then(|name| self.other_class(name, base.is_node_named("type")));
        if !is_self && class.is_none() && other.is_none() {
            return false;
        }
        // Up to the first which is certainly a method: with `()`, or with arguments of types.
        let is_method = |m: &Rc<Tree>| m.has_child("typeArguments") || m.child_named("managedArguments").is_some_and(|a| !a.has_child("managedArgument"));
        let names: Vec<Rc<Tree>> =
            members.iter().filter(|m| m.is_node_named("memberAccess")).take_while(|m| !is_method(m)).filter_map(|m| m.child_named("memberName")).collect();
        let texts: Vec<String> = names.iter().map(|n| name_of(n).trim_matches(['"', '\'']).to_string()).collect();
        let Some(first) = texts.first() else { return false };
        if other.is_none() && self.has_statements(first, class) {
            return false;
        }
        let programs = &self.model.programs;
        let of_object = |t: &Target| {
            if is_self { !self.is_of_member(t.program) && matches!(t.definition, Definition::Item(_) | Definition::Condition(_)) } else { self.is_static(t) }
        };
        let candidates = |name: &str, groups: &[String]| match other {
            Some(class) => self.open_static_of(class, name, groups),
            None => self.candidates_where(name, groups, &of_object),
        };
        let found = candidates(first, &[]);
        let (name, node, qualifiers, found) = if found.is_empty() {
            if other.is_some() || !crate::inherited::lacks_data(&self.program().node) {
                return false;
            }
            // It may be in the data which was not found, as for a name without SELF.
            (first.clone(), names[0].clone(), Vec::new(), found)
        } else {
            let has_members = |t: &Target| self.item_of(*t).is_some_and(|i| matches!(programs[t.program].items[i].usage, Usage::ObjectReference | Usage::Pointer));
            let (last, above) = texts.split_last().expect("there is one");
            let wanted: Vec<String> = above.iter().rev().cloned().collect();
            let below = if above.is_empty() || found.iter().any(has_members) { Vec::new() } else { candidates(last, &wanted) };
            if below.is_empty() {
                (first.clone(), names[0].clone(), Vec::new(), found)
            } else {
                (last.clone(), names[names.len() - 1].clone(), names[..names.len() - 1].iter().rev().cloned().collect::<Vec<_>>(), below)
            }
        };
        let outcome = match found.as_slice() {
            [] => Outcome::Undefined,
            [one] => {
                self.qualifiers(&qualifiers, *one);
                Outcome::Resolved(*one)
            }
            _ => Outcome::Ambiguous(found),
        };
        let qualifiers = qualifiers.iter().map(|q| name_of(q)).collect();
        self.references.push(Reference { name, qualifiers, node, outcome });
        members.iter().for_each(|m| self.walk(m, place));
        true
    }

    /// Whether a program is a method, a property, an iterator or an operator of a class.
    fn is_of_member(&self, id: ProgramId) -> bool {
        ["methodDefinition", "propertyDefinition", "iteratorDefinition", "operatorDefinition"].iter().any(|n| self.model.programs[id].node.is_node_named(n))
    }

    /// Whether a method or property has the name: one of the class, in it or in its CLASS-OBJECT or FACTORY paragraph, also
    /// where this is in its OBJECT paragraph; without a class, one of the object this is in.
    fn has_statements(&self, name: &str, class: Option<ProgramId>) -> bool {
        let programs = &self.model.programs;
        let around: Vec<ProgramId> = std::iter::successors(Some(self.id), |&id| programs[id].parent).collect();
        let is_one_of = |id: ProgramId, kinds: &[&str]| kinds.iter().any(|n| programs[id].node.is_node_named(n));
        let of_class = ["factoryDefinition", "classObjectDefinition"];
        let is_class_method = around.iter().any(|&id| is_one_of(id, &of_class) && !crate::class_body::is_of_class_body(&programs[id].node));
        let is_home = |up: ProgramId| match class {
            Some(class) => up == class || programs[up].parent == Some(class) && is_one_of(up, &of_class),
            // From a property, which is in the class itself, also the methods of the paragraph beside it.
            None => {
                let is_beside = programs[up].parent.is_some_and(|c| around.contains(&c));
                around.contains(&up) || is_beside && (crate::class_body::is_of_class_body(&programs[up].node) || !is_class_method && is_one_of(up, &["instanceDefinition"]))
            }
        };
        let is_it = |(id, p): (ProgramId, &Program)| self.is_of_member(id) && p.parent.is_some_and(is_home) && is_member_called(p, name);
        programs.iter().enumerate().any(is_it)
    }

    fn is_class(&self, id: ProgramId) -> bool {
        ["classDefinition", "valueTypeDefinition"].iter().any(|n| self.model.programs[id].node.has_child(n))
    }

    /// The class this is in.
    fn innermost_class(&self) -> Option<ProgramId> {
        std::iter::successors(Some(self.id), |&id| self.model.programs[id].parent).find(|&id| self.is_class(id))
    }

    /// [MF] The class around this program which has the name, which can be named in it also if it is
    /// not in the REPOSITORY or CLASS-CONTROL paragraph (HRLHLHCLANU911); not where an item has the name.
    fn class_around(&self, name: &str) -> Option<ProgramId> {
        let programs = &self.model.programs;
        let is_class = |t: &Target| matches!(t.definition, Definition::Other(i) if programs[t.program].others[i].kind == "class");
        let is_it = |&id: &ProgramId| self.is_class(id) && programs[id].name.trim() == name;
        let class = std::iter::successors(Some(self.id), |&id| programs[id].parent).find(is_it);
        class.filter(|_| self.rules.run.objects == Some(cobaltite_rules::Objects::MicroFocus) && self.candidates(name, &[]).iter().all(is_class))
    }

    /// [MF] Whether there is one of it for the class: an item with STATIC (HRLHLHCPRO01U992), or of the
    /// part of the class before its objects, and a constant of level 78, "always implicitly static"
    /// (GUID-AD6B1202 of Enterprise Developer 11.0).
    fn is_static(&self, t: &Target) -> bool {
        let p = &self.model.programs[t.program];
        if self.is_of_member(t.program) || !p.is_object {
            return false;
        }
        let Some(item) = self.item_of(*t) else { return matches!(t.definition, Definition::Constant(i) if !p.constants[i].by_directive) };
        let says_static = p.items[p.record_of(item)].node.child_tokens().iter().any(|w| w.text().eq_ignore_ascii_case("STATIC"));
        says_static || ["factoryDefinition", "classObjectDefinition"].iter().any(|n| p.node.is_node_named(n))
    }

    /// [MF] What `C::N` and `N OF C` stand for, with the name C of the class this is in: a member of it which
    /// is static, `type-specifier::member-name` of GUID-CF8F85BD of Enterprise Developer 11.0.
    fn static_of_class(&self, name: &str, wanted: &[String]) -> Vec<Target> {
        let Some((class, groups)) = wanted.split_last() else { return Vec::new() };
        match self.class_around(class) {
            Some(class) if self.has_statements(name, Some(class)) => Vec::new(),
            Some(_) => self.candidates_where(name, groups, &|t| self.is_static(t)),
            None => self.other_class(class, false).map_or_else(Vec::new, |other| self.open_static_of(other, name, groups)),
        }
    }

    /// [MF] The class of the source which a name stands for, if that is not one this is in: "only one class definition can
    /// be defined in the compilation group" for a class name, which the REPOSITORY or CLASS-CONTROL paragraph declares
    /// (HRLHLHCLANU911), or TYPE before it (`is_type`, HRLHLHCPRO01U991). `None` if these paragraphs give the name to a class
    /// which another file has.
    fn other_class(&self, name: &str, is_type: bool) -> Option<ProgramId> {
        let programs = &self.model.programs;
        let is_class = |t: &Target| matches!(t.definition, Definition::Other(i) if programs[t.program].others[i].kind == "class");
        let declared = self.candidates(name, &[]);
        if self.rules.run.objects != Some(cobaltite_rules::Objects::MicroFocus) || declared.is_empty() && !is_type || !declared.iter().all(is_class) {
            return None;
        }
        let unit = &programs[std::iter::successors(Some(self.id), |&id| programs[id].parent).last()?].node;
        let mut of_name = programs.iter().enumerate().filter(|(_, p)| p.parent.is_none() && p.node.has_child("classDefinition") && p.name.trim().eq_ignore_ascii_case(name));
        let (class, p) = of_name.next()?;
        if of_name.next().is_some() {
            return None;
        }
        let is_there = crate::inherited::file_of(unit, name).is_none_or(|file| p.node.child_named("classDefinition").is_some_and(|c| crate::inherited::is_class_of_file(&c, &file)));
        let literal = |n: &Rc<Tree>| first_below(n, "literal").map(|l| name_of(&l).trim_matches(['"', '\'']).to_string());
        let named = all_below(unit, "classSpecifier").iter().find(|c| first_below(c, "className").is_some_and(|n| name_of(&n) == name)).and_then(literal);
        let own = first_below(&p.node, "classIdParagraph").as_ref().and_then(literal);
        let is_named = named.is_none_or(|n| own.map_or_else(|| n == name, |o| o == n));
        (is_there && is_named).then_some(class)
    }

    /// [MF] The STATIC data of another class which this can use: with PUBLIC, or INTERNAL, as it is in the same source; with
    /// PROTECTED where this is in a class which inherits from that one. Without a word a field is PRIVATE (GUID-1DFADC8F of
    /// Enterprise Developer 11.0).
    fn open_static_of(&self, class: ProgramId, name: &str, groups: &[String]) -> Vec<Target> {
        let programs = &self.model.programs;
        let p = &programs[class];
        let is_method = |(id, m): (ProgramId, &Program)| {
            self.is_of_member(id) && std::iter::successors(m.parent, |&up| programs[up].parent).any(|up| up == class) && is_member_called(m, name)
        };
        if groups.is_empty() && programs.iter().enumerate().any(is_method) {
            return Vec::new();
        }
        let is_open = |t: &Target| {
            let entry = match (self.item_of(*t), t.definition) {
                (Some(item), _) => &p.items[p.record_of(item)].node,
                (None, Definition::Constant(i)) => &p.constants[i].node,
                _ => return false,
            };
            let says = |word: &str| entry.child_tokens().iter().any(|w| w.text().eq_ignore_ascii_case(word));
            says("PUBLIC") || says("INTERNAL") || says("PROTECTED") && self.inherits(class)
        };
        let all = p.names.get(name).into_iter().flatten().map(|&definition| Target { program: class, definition });
        let all = all.filter(|t| !self.item_of(*t).is_some_and(|i| p.is_in_type(i)) && qualifies(&self.chain(*t), groups));
        all.filter(|t| self.is_static(t) && is_open(t)).collect()
    }

    /// Whether a class this is in inherits from a class of the source, directly or through others of it.
    fn inherits(&self, from: ProgramId) -> bool {
        let programs = &self.model.programs;
        let class_of = |name: &str| programs.iter().position(|p| p.parent.is_none() && p.node.has_child("classDefinition") && p.name.trim().eq_ignore_ascii_case(name));
        let mut at = std::iter::successors(Some(self.id), |&id| programs[id].parent).last();
        // A circle ends after as many steps as there are programs.
        for _ in 0..programs.len() {
            let parent = at.and_then(|id| programs[id].node.child_named("classDefinition")).and_then(|c| crate::inherited::inherits_from(&c)).and_then(|name| class_of(&name));
            match parent {
                Some(id) if id == from => return true,
                Some(id) => at = Some(id),
                None => return false,
            }
        }
        false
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

    // -- data names ----------------------------------------------------------

    /// [MF] Whether the `assignToClause` has DYNAMIC, whose name is that of an item (HRLHLHPDF209), whatever ASSIGN tells for a
    /// clause without it (HRCDRHCDIR1D).
    fn has_dynamic_item(&self, clause: &Rc<Tree>) -> bool {
        self.rules.run.variable_contents == Some(cobaltite_rules::VariableContents::MicroFocus)
            && has_dynamic(clause)
    }

    /// [MF] Whether `name`, in the `diskClause` `device`, is the word after DISK, KEYBOARD, DISPLAY, PRINTER or PRINTER-1 which names
    /// no item: none is declared, or ASSIGN"EXTERNAL" makes such a name one for the operating system only (HRCDRHCDIR1D).
    fn is_word_after_device(&self, device: &Rc<Tree>, name: &Rc<Tree>) -> bool {
        let words = device.child_tokens().iter().map(|t| t.text().trim().to_uppercase()).filter(|w| !matches!(w.as_str(), "," | ";")).collect::<String>();
        self.rules.run.variable_contents == Some(cobaltite_rules::VariableContents::MicroFocus)
            // `PRINTER-1` is two tokens, `PRINTER-` and `1`.
            && matches!(words.as_str(), "DISK" | "DISKFILE" | "FILE" | "KEYBOARD" | "DISPLAY" | "PRINTER" | "PRINTER-1")
            && qualifier_after(device, name).is_none()
            && (self.model.programs[self.id].rules_of_assigned(name).assign_to_items == Some(false) && !device.parent().is_some_and(|to| self.has_dynamic_item(&to))
                || self.candidates(&name_of(name), &[]).is_empty())
    }

    /// [MF] Whether `name`, in the `assignToClause` or `diskClause` `clause`, comes after another name or literal.
    fn is_documentary(&self, clause: &Rc<Tree>, name: &Rc<Tree>) -> bool {
        self.rules.run.variable_contents == Some(cobaltite_rules::VariableContents::MicroFocus)
            && clause.children().iter().take(name.child_index() as usize).any(|c| matches!(c.name(), Some("name" | "dataName" | "literal" | "nonstopFileName")) && c.is_node())
    }

    /// [MF] Whether key names of RECORD KEY, ALTERNATE RECORD KEY, READ and START are implicitly qualified by the
    /// file-name: with DIALECT"RM" or DIALECT"ACU" (rdi1742952335634, sxw1742952255288, xha1742952401834) and in
    /// RM/COBOL (Language Reference 12, pp. 86, 380, 416).
    fn qualifies_keys_by_file(&self) -> bool {
        self.program().settings.rules.keys_qualified_by_file == Some(true)
    }

    /// [MF] The node of the file-name which `node`, a data-name in a KEY phrase or in RECORD KEY or ALTERNATE RECORD KEY,
    /// has implicitly as its last qualifier (rdi1742952335634, sxw1742952255288, xha1742952401834; RM/COBOL Language
    /// Reference 12, pp. 86, 380, 416). `None` where no such clause is around it, or in a RELATIVE KEY clause.
    fn implicit_key_file(&self, node: &Rc<Tree>) -> Option<Rc<Tree>> {
        if !self.qualifies_keys_by_file() {
            return None;
        }
        let p = self.program();
        // A split-key-name is an OtherName here, which needs no qualifier.
        if let Some(defs) = p.names.get(&name_of(node)) {
            if defs.iter().any(|d| matches!(d, Definition::Other(i) if p.others[*i].kind == "record key")) {
                return None;
            }
        }
        let mut up = node.parent();
        while let Some(n) = up {
            match n.name() {
                Some("recordKeyClause" | "alternateRecordKeyClause") => {
                    // Only the key's own data-name is qualified, not a name in its subscript or reference modification.
                    let parent = node.parent()?;
                    let own = parent.is_node_named("recordKeyDefinition")
                        || (parent.is_node_named("qualifiedDataName") && parent.parent().is_some_and(|q| q.is_node_named("recordKeyDefinition")));
                    if !own {
                        return None;
                    }
                    let mut sel = n.parent();
                    while let Some(s) = sel {
                        if s.is_node_named("selectStatement") {
                            if !select_is_indexed(&s) {
                                return None;
                            }
                            let p = self.program();
                            let found = p.files.iter().find(|f| f.select.as_ref().is_some_and(|x| Rc::ptr_eq(x, &s)))?;
                            return Some(found.name_node.clone());
                        }
                        sel = s.parent();
                    }
                    return None;
                }
                Some("relativeKeyClause") => return None,
                Some("readStatement" | "startStatement") => {
                    // Only the key operand itself is qualified, no name in a subscript or a reference modification of
                    // it; and only for an indexed file (RM/COBOL Language Reference 12, pp. 380, 416).
                    let operand = key_operand(&n)?;
                    let key = match operand.name() {
                        Some("qualifiedDataName") => operand,
                        Some("identifier") => first_below(&operand, "qualifiedDataName")?,
                        _ => return None,
                    };
                    if !node.parent().is_some_and(|parent| Rc::ptr_eq(&parent, &key)) {
                        return None;
                    }
                    let file_node = n.child_named("fileName")?;
                    let name = name_of(&file_node);
                    let p = self.program();
                    let found = p.files.iter().find(|f| f.name == name)?;
                    if !found.select.as_ref().is_some_and(select_is_indexed) {
                        return None;
                    }
                    return Some(found.name_node.clone());
                }
                _ => {}
            }
            up = n.parent();
        }
        None
    }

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
        // Its definitions are those of this name which are written alike.
        self.written = Some((node.clone(), qualifiers.to_vec()));
        let (mut found, clash) = if is_function { (Vec::new(), false) } else { self.host_candidates(&name, &wanted) };
        self.written = None;
        if found.is_empty() {
            found = self.static_of_class(&name, &wanted);
        }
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
            // A report group and a sum counter need no qualifier: the compiler does not see the REPORT SECTION.
            let needs_none = |t: &Target| wanted.is_empty() && self.in_report(t).is_some();
            let exact: Vec<Target> = found.iter().copied().filter(|t| needs_none(t) || self.chain(*t).len() == wanted.len()).collect();
            if exact.len() == 1 {
                found = exact;
            }
        }
        if found.len() > 1 {
            if let Some(own) = self.of_own_report(node, &found) {
                found = vec![own];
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
        // [MF] The SQLCA which GEN-SQLCA of OpenESQL adds (GUID-F3AFCCF2), see `open_esql`.
        let of_open_esql = self.program().settings.open_esql.is_some_and(|o| o.gen_sqlca) && open_esql::names_one(&name, &wanted);
        let built_in = of_cics
            || of_dli
            || of_hirdb
            || of_open_esql
            || is_function
            || (wanted.is_empty() && functions::is_intrinsic(&name) && self.all_intrinsic())
            || self.is_provided(&name, &wanted)
            || (wanted.is_empty() && matches!(name.as_str(), "LIN" | "COL") && self.program().settings.ms)
            // Micro Focus: NIL, which the Checker inserts ("OO Programming with Object COBOL", 11.7).
            || (wanted.is_empty() && name == "NIL" && self.rules.run.objects == Some(cobaltite_rules::Objects::MicroFocus))
            // [MF managed COBOL] The value which GETTER gives and SETTER gets (GUID-DC9A6B61, GUID-3148BD21); the word is reserved
            // there only (column MGD of HRLHLHARES01U005).
            || (wanted.is_empty() && name == "PROPERTY-VALUE" && node.ancestor("accessor").is_some())
            // The class itself, as in `INVOKE C "new"`.
            || (wanted.is_empty() && found.is_empty() && self.class_around(&name).is_some())
            || if wanted.is_empty() { BUILT_IN.contains(&name.as_str()) } else { COUNTERS.contains(&name.as_str()) };
        // Micro Focus: the type itself is not a data item. A name of the type in its own
        // description stands for the copy where the type is used (HRLHLHPDF40Q), see `count_of`.
        // In a call prototype the parameters and the returned item of ENTRY and of the header of the
        // procedure division may be types: `using by value int … returning int` of sample.cpy, the
        // example of call prototypes (HRLHLHEXAM02 of 3.0 to 11.0, HRLHLHEXAM01 of the Japanese 2.1 to
        // 2.3 Update 2, lhexam02 of Server Express 4.0 SP2).
        let is_prototype_parameter = self.program().node.has_child("callPrototypeDefinition")
            && (node.ancestor("entryStatement").is_some() || (node.ancestor("header").is_some() && node.ancestor("procedureDivision").is_some()));
        if self.rules.micro_focus_types == Some(true) && !is_prototype_parameter {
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
            [] if self.is_property(&name, &wanted) => {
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
        self.clash = clash;
        self.in_other_codes = matches!(outcome, Outcome::Undefined) && !self.candidates(&name, &wanted).is_empty();
        self.add(name, wanted, node, outcome, false);
        self.clash = false;
        self.in_other_codes = false;
    }

    /// The source text of the value of a constant which holds here.
    fn constant_value(&self, name: &str) -> Option<String> {
        let mut own = true;
        for id in self.scopes() {
            let p = &self.model.programs[id];
            if let Some(c) = p.constants.iter().rfind(|c| c.name == name && (own || c.global || p.is_object)) {
                return Some(c.value.clone());
            }
            own = false;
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

    /// `PROPERTY OF OBJECT`, and `PROPERTY OF CLASS`.
    fn is_property(&self, name: &str, qualifiers: &[String]) -> bool {
        let [object] = qualifiers else { return false };
        if object == "SELF" || object == "SUPER" {
            return true;
        }
        match self.candidates(object, &[]).as_slice() {
            [Target { program, definition: Definition::Item(i) }] => {
                self.model.programs[*program].items[*i].usage == Usage::ObjectReference
            }
            [Target { program, definition: Definition::Other(i) }] => self.model.programs[*program].others[*i].kind == "class",
            // The class this is in.
            _ => self.class_around(object).is_some_and(|class| self.may_have(class, name)),
        }
    }

    /// Whether a name can be that of a member of a class this is in, which has statements or is inherited.
    fn may_have(&self, class: ProgramId, name: &str) -> bool {
        let programs = &self.model.programs;
        let is_in_class = |id: ProgramId| std::iter::successors(programs[id].parent, |&up| programs[up].parent).any(|up| up == class);
        let is_it = |(id, p): (ProgramId, &Program)| self.is_of_member(id) && is_in_class(id) && is_member_called(p, name);
        programs.iter().enumerate().any(is_it) || crate::syntax::first_below(&programs[class].node, "classIdParagraph").is_some_and(|h| crate::syntax::says(&h, "INHERITS"))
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
    ///
    /// In the scope so found (the innermost program which has any), an item whose entry, or the entry of a
    /// group which holds it, is in a copybook of COPY is not one which Pro*COBOL reads: "Copy statements are
    /// not parsed by Pro*COBOL. Therefore, files included with the COPY command should not contain
    /// definitions of Host variables" (Programmer's Guide 26, 2.2.8, GUID-0499C071; 19c, 2-12; 10.2, 2-10).
    /// - Two or more entries which it reads: those, ambiguous among themselves (PCB-00224, Error Messages
    ///   9.2, A96525-01, p. 43-9).
    /// - Only entries in copybooks: those, refused by `pro_cobol::refuse_host_variables_in_copybooks`. A
    ///   GLOBAL item of a containing program does not stand in for them, as the scope stays where it is.
    /// - One entry which it reads: that one, if the code it generates names it uniquely for the compiler.
    ///   It passes the host variable as `CALL "SQLADR" USING item IN group ...`, qualified by the groups of
    ///   the entry as it parsed them: only those inside the Declare Section with MODE=ANSI (README bug
    ///   634854, Japanese README of 11.1, E05740-04; 10.1, ch09), and `EMPNAME-LEN IN EMPNAME` (bug 631374,
    ///   README of 8.0.5). The compiler needs a set of qualifiers which no other entry of the name has
    ///   ("The complete set of qualifiers for a data-name must not be the same as any partial set of
    ///   qualifiers for another data-name", Object COBOL 4.1, 2.6.5.1; Enterprise Developer 2.1,
    ///   HRLHLHCLANU045F001). Two inferences, which no page states: an item of level 01 is generated without
    ///   qualifiers, and groups in copybooks of COPY are left out of the chain, as GUID-0499C071 says
    ///   Pro*COBOL does not parse them. Otherwise all entries, ambiguous, with the second value true, so that
    ///   [`Self::add`] tells why.
    fn host_candidates(&self, name: &str, qualifiers: &[String]) -> (Vec<Target>, bool) {
        let mut found = Vec::new();
        if let Some(declared) = self.declared.filter(|_| self.in_host_name) {
            let is_declared = |t: &Target| self.item_of(*t).is_some_and(|i| declared[t.program].contains(&i));
            found = self.candidates_where(name, qualifiers, &is_declared);
        }
        if found.is_empty() {
            found = self.candidates(name, qualifiers);
        }
        if !(self.pro_cobol && self.in_host_name) {
            return (found, false);
        }
        let (_, read): (Vec<Target>, Vec<Target>) = found.iter().copied().partition(|t| self.in_copybook_of_copy(*t));
        match read.as_slice() {
            [] => (found, false),
            [one] => {
                // As the compiler resolves the generated reference: the innermost program with an entry
                // which these qualifiers fit, COPY ones included.
                let generated = self.generated_qualifiers(*one);
                match self.candidates(name, &generated).as_slice() {
                    [only] if *only == *one => (read, false),
                    _ => {
                        let mut all = self.candidates(name, &generated);
                        if !all.contains(one) {
                            all.push(*one);
                        }
                        (all, true)
                    }
                }
            }
            _ => (read, false),
        }
    }

    /// The groups by which the code which Pro*COBOL generates names a host variable, innermost first: those
    /// above it which have a name, which Pro*COBOL reads (not in a copybook of COPY) and, with
    /// DECLARE_SECTION=YES or MODE=ANSI, which are in a Declare Section (see [`Self::host_candidates`]).
    fn generated_qualifiers(&self, t: Target) -> Vec<String> {
        let Some(item) = self.item_of(t) else { return Vec::new() };
        let p = &self.model.programs[t.program];
        let copied = |i: ItemId| self.model.copies.begin(&p.items[i].node);
        let declared = |i: ItemId| self.declared.is_none_or(|d| d[t.program].contains(&i));
        std::iter::successors(p.items[item].parent, |&i| p.items[i].parent)
            .filter(|&i| !copied(i) && declared(i))
            .filter_map(|i| p.items[i].name.clone())
            .collect()
    }

    /// Whether the entry of the item, or of a group which holds it, begins in a copybook of COPY (also one of a member of EXEC SQL
    /// INCLUDE) or in the text of its REPLACING, not in the program or in a member which a precompiler copies in. An entry which only
    /// goes on in a copybook, `01 P COPY M.`, counts as one which Pro*COBOL reads: it takes it without an error (README of 11.1, bug
    /// 616243), and no page tells what it then knows of P, so another entry of the name does not take its place.
    fn in_copybook_of_copy(&self, t: Target) -> bool {
        let Some(item) = self.item_of(t) else { return false };
        let p = &self.model.programs[t.program];
        std::iter::successors(Some(item), |&i| p.items[i].parent)
            .any(|i| self.model.copies.begin(&p.items[i].node))
    }

    /// Of several entries of one name, whether one begins in the program and goes on in a COPY: where, and the nearest group with a
    /// name of another one of which Pro*COBOL reads all, if there is such an entry.
    fn partly_unread(&self, all: &[Target]) -> Option<(String, Option<Option<String>>)> {
        let unread = |t: &Target| {
            let entry = &self.model.programs[t.program].items[self.item_of(*t)?].node;
            self.model.copies.unread(entry).filter(|u| matches!(u.how, crate::pro_cobol::How::Partly | crate::pro_cobol::How::Goes))
        };
        let at = all.iter().find_map(unread)?.place();
        let whole = all.iter().find_map(|t| Some((t.program, self.item_of(*t)?)).filter(|&(p, i)| crate::pro_cobol::unread_of(self.model, p, i).is_empty()));
        let group = |(p, i): (ProgramId, ItemId)| {
            let items = &self.model.programs[p].items;
            std::iter::successors(items[i].parent, |&i| items[i].parent).find_map(|i| items[i].name.clone())
        };
        Some((at, whole.map(group)))
    }

    /// Definitions with this name and these qualifiers; from the innermost
    /// program which has any.
    fn candidates(&self, name: &str, qualifiers: &[String]) -> Vec<Target> {
        self.candidates_where(name, qualifiers, &|_| true)
    }

    /// This program and those around it, in the order in which a name is looked for in them.
    fn scopes(&self) -> Vec<ProgramId> {
        let programs = &self.model.programs;
        let mut around: Vec<ProgramId> = std::iter::successors(Some(self.id), |&id| programs[id].parent).collect();
        // [MF] The class initialization code is of the class, whose names go before those of the class object.
        if crate::class_body::is_initialization(&programs[self.id].node) {
            around.swap(1, 2);
        }
        around
    }

    /// Those of [`Self::candidates`] which are `kept`.
    fn candidates_where(&self, name: &str, qualifiers: &[String], kept: &dyn Fn(&Target) -> bool) -> Vec<Target> {
        for id in self.scopes() {
            let p = &self.model.programs[id];
            let found: Vec<Target> = p
                .names
                .get(name)
                .into_iter()
                .flatten()
                .map(|&definition| Target { program: id, definition })
                .filter(|t| id == self.id || p.is_global(t.definition))
                .filter(|t| qualifies(&self.chain(*t), qualifiers))
                .filter(|t| self.written.as_ref().is_none_or(|(w, q)| self.written_alike(w, t) && self.qualified_alike(t, q)))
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
            let of_report = self.containers_in_report(p, i).into_iter().map(|c| p.others[c].name.as_str());
            return p.others[i].switch.iter().map(String::as_str).chain(of_report).collect();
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

    /// The entries of the REPORT SECTION which can qualify one of the [`Program::others`], innermost first: for a report group its
    /// report, for a sum counter the named entries around it and the report.
    /// - Micro Focus: HRLHLHRWRI17 (GENERATE), HRLHLHRWRI10 (UPON; "the highest permissible qualifier of a sum counter is the
    ///   report-name"), HRLHLHRWRI0Q (a control footing and a line qualify a sum counter). COBOL 85: X3.23-1985, XIII-14, 22, 52, 66.
    /// - IBM has only the report-name (SC26-4301-03, p. 312, RW-128-S), and cobc 3.2 only the groups (measured).
    fn containers_in_report(&self, p: &Program, other: usize) -> Vec<usize> {
        let Some(at) = p.others[other].in_report.as_ref().filter(|at| at.is_named) else { return Vec::new() };
        let run = &self.rules.run;
        let groups = at.groups.iter().copied().filter(|_| run.groups_qualify_sum_counters());
        groups.chain(run.report_names_qualify().then_some(at.report)).collect()
    }

    fn in_report(&self, t: &Target) -> Option<&InReport> {
        let Definition::Other(i) = t.definition else { return None };
        self.model.programs[t.program].others[i].in_report.as_ref()
    }

    /// Of names which are all in reports, that of the report in which the clause is: the operand of SUM, UPON and SOURCE can
    /// be of no other one ([`cobaltite_rules::Run::sums_name_own_report`], [`cobaltite_rules::Run::sources_name_own_report`]). A
    /// subscript in it is an identifier as any other.
    fn of_own_report(&self, node: &Rc<Tree>, found: &[Target]) -> Option<Target> {
        let mut around = std::iter::successors(node.parent(), |n| n.parent());
        let clause = around.find(|n| matches!(n.name(), Some("subscript" | "referenceModifier" | "sumClause" | "sourceClause" | "statement")))?;
        let run = &self.rules.run;
        if !(clause.is_node_named("sumClause") && run.sums_name_own_report() || clause.is_node_named("sourceClause") && run.sources_name_own_report()) {
            return None;
        }
        let entry = clause.parent()?;
        let entries = entry.parent()?.children();
        let before = entries.iter().take(entry.child_index() as usize).rev();
        let name = first_below(before.into_iter().find(|e| e.is_node_named("reportDescriptionEntry"))?, "reportName")?;
        let own = self.program().others.iter().position(|o| Rc::ptr_eq(&o.name_node, &name))?;
        let is_of_own = |t: &&Target| t.program == self.id && self.in_report(t).is_some_and(|r| r.report == own && r.is_named);
        let mut of_own = found.iter().filter(is_of_own);
        let one = of_own.next()?;
        (of_own.next().is_none() && found.iter().all(|t| self.in_report(t).is_some())).then_some(*one)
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
    /// The items which contain the item of a definition, innermost first, and the file of its record,
    /// which qualifiers name; `None` for a definition of no item, as a switch.
    fn containers(&self, target: Target) -> Option<Vec<Definition>> {
        let p = &self.model.programs[target.program];
        if let Definition::Other(i) = target.definition {
            let in_report = self.containers_in_report(p, i);
            return (!in_report.is_empty()).then(|| in_report.into_iter().map(Definition::Other).collect());
        }
        let item = self.item_of(target)?;
        let mut containers: Vec<Definition> = Vec::new();
        let mut at = if matches!(target.definition, Definition::Item(_)) { p.items[item].parent } else { Some(item) };
        while let Some(i) = at {
            containers.push(Definition::Item(i));
            at = p.items[i].parent;
        }
        containers.extend(p.items[p.record_of(item)].file.map(Definition::File));
        Some(containers)
    }

    /// Whether a container has the name of a qualifier, written alike ([`Self::written_alike`]).
    fn names_container(&self, program: ProgramId, d: Definition, node: &Tree, name: &str) -> bool {
        let p = &self.model.programs[program];
        let named = match d {
            Definition::Item(i) => p.items[i].name.as_deref() == Some(name),
            Definition::File(i) => p.files[i].name == name,
            Definition::Other(i) => p.others[i].name == name,
            _ => false,
        };
        named && self.written_alike(node, &Target { program, definition: d })
    }

    /// Whether the qualifiers name containers of the definition, in order, each written as the
    /// container is: a qualifier with a character in another code names another group
    /// (HRLHLHDBCS01S007), as [`Self::qualifiers`] finds them.
    fn qualified_alike(&self, t: &Target, nodes: &[Rc<Tree>]) -> bool {
        if nodes.is_empty() || self.codes.is_empty() {
            return true;
        }
        let Some(containers) = self.containers(*t) else { return true };
        let mut containers = containers.into_iter();
        nodes.iter().all(|n| {
            let name = name_of(n);
            containers.any(|d| self.names_container(t.program, d, n, &name))
        })
    }

    fn qualifiers(&mut self, nodes: &[Rc<Tree>], target: Target) {
        let Some(containers) = self.containers(target) else {
            // The name of a switch.
            return nodes.iter().for_each(|n| self.data(n, &[], None));
        };
        let mut containers = containers.into_iter();
        for n in nodes {
            let name = name_of(n);
            let found = containers.find(|d| self.names_container(target.program, *d, n, &name));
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
        let alike = |i: &usize| self.written_alike(name_node, &Target { program: self.id, definition: Definition::Procedure(*i) });
        let named: Vec<usize> = (0..p.procedures.len()).filter(|&i| p.procedures[i].name == name).filter(alike).collect();
        let found: Vec<usize> = match &section {
            Some(s) => {
                let (node, s) = (s, name_of(s));
                let alike = |x: usize| self.written_alike(node, &Target { program: self.id, definition: Definition::Procedure(x) });
                let in_s = |i: &usize| p.procedures[*i].section.is_some_and(|x| p.procedures[x].name == s && alike(x));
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
        self.in_other_codes = matches!(outcome, Outcome::Undefined) && p.procedures.iter().any(|x| x.name == name);
        self.add(name, qualifiers, name_node, outcome, true);
        self.in_other_codes = false;
    }

    /// Whether the name of a definition is written as `node` is, whose text is the same: two codes
    /// of one character, as X'8790' and X'81E0' of ≒ or X'ED40' and X'FA5C' of 纊 in Shift_JIS, are
    /// two characters, and so names with them are two names (HRLHLHDBCS01S007 of Visual COBOL: "its
    /// DBCS and SBCS representations will not be regarded as equivalent"; T0281,
    /// docs/evidence/micro-focus.md "two-code-characters"). Where a code is not known, the text decides
    /// ([`cobaltite_core::sources::SourceBytes::same_codes`]).
    fn written_alike(&self, node: &Tree, t: &Target) -> bool {
        if self.codes.is_empty() {
            return true;
        }
        let Some(name) = self.model.programs[t.program].name_node(t.definition) else { return true };
        let tokens = |n: &Tree| -> Vec<cobaltite_core::TokenRef> { n.tokens_after_preprocessing().into_iter().filter(counts).collect() };
        self.codes.same_characters(&tokens(node), &tokens(name))
    }

    fn add(&mut self, name: String, qualifiers: Vec<String>, node: &Rc<Tree>, outcome: Outcome, procedure: bool) {
        let full = std::iter::once(&name).chain(&qualifiers).map(|s| s.as_str()).collect::<Vec<_>>().join(" OF ");
        let what = match &outcome {
            Outcome::Undefined if self.in_other_codes => Some(format!(
                "{} is not defined: a name of the same characters is, but in other codes of the encoding of the source, \
                 and two codes of one character are two characters (HRLHLHDBCS01S007)",
                if procedure { format!("the section or paragraph {full}") } else { full.clone() }
            )),
            // It may be in the data which was not found, which is told once, at CLASS-ID (`crate::inherited`).
            Outcome::Undefined if !procedure && crate::inherited::lacks_data(&self.model.programs[self.id].node) => None,
            Outcome::Undefined if procedure => Some(format!("there is no section or paragraph {full}")),
            Outcome::Undefined => Some(match unfilled_after(node) {
                Some(p) => format!("{full} is not defined; {}", cobaltite_core::placeholders::advice(&p)),
                None => {
                    let p = &self.model.programs[self.id];
                    let why = crate::forbidden::why_no_name_constant(p, &name)
                        .or_else(|| crate::forbidden::why_reserved_word(self.model, p, node, &name))
                        .map(|why| format!("{full} is not defined: {why}"));
                    crate::class_body::why_not_used(&p.node, &name).or(why).unwrap_or_else(|| format!("{full} is not defined"))
                }
            }),
            // Pro*COBOL: "Qualify elementary names to avoid ambiguity", as GROUP.ITEM (Pro*COBOL
            // Programmer's Guide 10.2, 4-17 and 4-18; 12.2, 4-18 and 4-19); its message PCB-00224
            // (Error Messages 9.2 to 11.2).
            // One of them begins in the program and goes on in a COPY. What is told to write is an entry which is taken then.
            Outcome::Ambiguous(t) if self.pro_cobol && self.in_host_name && self.partly_unread(t).is_some() => self.partly_unread(t).map(|(at, whole)| {
                let way = match whole {
                    Some(Some(group)) => format!("qualify the one which is whole in the program, as :{group}.{name}"),
                    Some(None) => "give the one which is whole in the program another name, and use that".into(),
                    None => format!(
                        "write the whole of an entry in the program or in a member of EXEC SQL INCLUDE, in a group whose name no other definition \
                         has, and qualify {name} with it"
                    ),
                };
                format!(
                    "{full} is ambiguous: it has {} definitions, and the entry of one goes on in {at}, which Pro*COBOL does not read \
                     (Programmer's Guide 26, 2.2.8, GUID-0499C071). It takes such an entry without an error (README of 11.1, bug 616243), \
                     and no page tells whether it then knows {name} by it; {way} (10.2, 4-18)",
                    t.len()
                )
            }),
            // One entry which Pro*COBOL takes, which its generated code names by qualifiers that do not tell
            // it apart from the others for the compiler (`Self::host_candidates`).
            Outcome::Ambiguous(t) if self.clash => Some(format!(
                "{full} has {} definitions: Pro*COBOL takes one, as it does not read copybooks of COPY (Programmer's Guide 26, \
                 2.2.8, GUID-0499C071) nor, with DECLARE_SECTION=YES or MODE=ANSI, items outside a Declare Section (10.2, \
                 2-15), but its generated code names it only by the groups it reads (CALL \"SQLADR\" USING item IN group, \
                 README bugs 634854 and 631374, E05740-04), and those do not tell it apart from the others for the COBOL \
                 compiler, which needs a unique set of qualifiers (HRLHLHCLANU045F001); put it in a group which Pro*COBOL \
                 reads and whose name no other definition has",
                t.len()
            )),
            // A parameter of WHENEVER ... DO CALL: a name of COBOL, so those in copybooks of COPY count.
            Outcome::Ambiguous(t) if self.pro_cobol && node.ancestor("doCall").is_some() => Some(format!(
                "{full} is ambiguous: it has {} definitions, and the CALL of COBOL which WHENEVER ... DO CALL becomes (Pro*COBOL Programmer's Guide \
                 10.2, 8-12, 8-13) sees those in copybooks of COPY too; give the item a name which no other one has, or move it to an item of \
                 its own and name that one",
                t.len()
            )),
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
                // Global names can also come from the containing programs. The REPLACE statements left in those which count
                // here are gaps of this program too.
                let mut complete = true;
                let mut program = Some(self.id);
                while let Some(id) = program {
                    complete &= self.model.programs[id].gaps.iter().all(|g| id != self.id && g.is_node_named("replaceStatement"));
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
                let id = if warned {
                    crate::remarks::UNDEFINED_AFTER_CONSTANT
                } else {
                    match outcome {
                        Outcome::Ambiguous(_) => ids::NAMES_AMBIGUOUS,
                        _ if procedure => ids::NAMES_NO_PROCEDURE,
                        _ => ids::NAMES_UNDEFINED,
                    }
                };
                self.issues.push(Issue { id, certainty, text, node: node.clone() });
            }
        }
        self.references.push(Reference { name, qualifiers, node: node.clone(), outcome });
    }
}

/// The placeholder right after a name, as `(TAG)` after WS in `COMPUTE C = WS-(TAG)-X`, which COPY REPLACING or REPLACE did not fill in.
fn unfilled_after(node: &Rc<Tree>) -> Option<String> {
    let last = node.tokens_after_preprocessing().into_iter().rfind(counts)?;
    let mut around = node.parent();
    while let Some(n) = around {
        let tokens = n.tokens_after_preprocessing();
        let after = tokens.iter().position(|t| Rc::ptr_eq(t, &last)).map_or(&[][..], |i| &tokens[i..]);
        if after.len() > 6 || n.name().is_some_and(|n| n.ends_with("Statement")) {
            let is_joined = after.len() > 1 && cobaltite_core::placeholders::are_joined(&after[0], &after[1]);
            return is_joined.then(|| cobaltite_core::placeholders::unfilled_at_start(&after[1..])).flatten();
        }
        around = n.parent();
    }
    None
}

/// Whether the qualifiers appear in the chain, in order.
pub(crate) fn qualifies(chain: &[&str], qualifiers: &[String]) -> bool {
    let mut chain = chain.iter();
    qualifiers.iter().all(|q| chain.any(|c| c == q))
}

/// Whether an `assignToClause` has the word DYNAMIC, behind which the name of an item is written, in whatever dialect
/// has the word (HRLHLHPDF209).
fn has_dynamic(clause: &Rc<Tree>) -> bool {
    clause.child_tokens().iter().any(|t| t.text().eq_ignore_ascii_case("DYNAMIC"))
}
