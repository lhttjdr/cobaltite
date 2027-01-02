//! First pass: collects all definitions.

use std::collections::HashMap;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_parser::preprocessing::debugging::{self, DebuggingLines};

use cobaltite_rules::of_dialect::CurrencySign;
use cobaltite_rules::{ImplicitItems, SameArea};

use crate::assigned::Part;
use crate::options::OptionsSoFar;
use crate::syntax::*;
use crate::*;
use crate::ids;

pub(crate) fn programs(tree: &Rc<Tree>, model: &mut Model, rules: &Arc<Rules>, directives: &Arc<Directives>, byte_order_mark: Option<bool>, encoding: Option<&str>) {
    let mut options = OptionsSoFar::new(rules, directives, byte_order_mark, tree, model.pro_cobol);
    let bytes = model.source_bytes.clone();
    let encodings = FileEncodings { read: &bytes, text: encoding };
    let first = model.programs.len();
    let dialect = rules.read_as.as_deref().or(rules.syntax.as_deref()).and_then(cobaltite_parser::Dialect::from_name);
    let lines = DebuggingLines::of(tree, dialect);
    let debugging_as_run = debugging::reach_of(dialect) == debugging::DebuggingReach::Unsettled;
    units(tree, None, &mut Vec::new(), model, &mut options, &encodings, &lines);
    model.programs.iter_mut().for_each(|p| p.debugging_as_run = debugging_as_run);
    name_files(tree, &mut model.programs[first..]);
    if let Some(last) = model.programs.iter_mut().rfind(|p| p.parent.is_none()) {
        last.refused.extend(options.refused());
    }
    // CSQL-I-003, "COBSQLTYPE is incorrect defaulting to Oracle", for a wrong value of the last COBSQLTYPE
    // (xqe1742952536056): lint SQL007.
    if let (Some((at, value)), Some(first)) = (options.wrong_type(), model.programs.iter_mut().find(|p| p.parent.is_none())) {
        let text = format!("COBSQLTYPE={value} is not among the values on the page of COBSQLTYPE (ORACLE, ORACLE8, SYBASE, INFORMIX-NEW; pbg1742952534367), so COBSQL gives CSQL-I-003 and uses Oracle (xqe1742952536056); the pages disagree for ORA, which the example of PREPROCESS(cobsql) writes (csqlt=ora, qfm1742952511753), and ORA8, which Oracle's guide writes (Pro*COBOL 26ai, F.1.4)");
        first.issue(Certainty::Remark, remarks::COBSQL_TYPE, &at, text);
    }
    // A directive of cobol.dir which the compiler of the level rejects and goes on without (HHBUCHCOMP09 of
    // Enterprise Developer 2.1 to 2.3, cycobc of Server Express 4.0 SP2): lint PRT002.
    if let Some(first) = model.programs.iter_mut().find(|p| p.parent.is_none()) {
        for text in options.passed_over() {
            first.issue(Certainty::Remark, remarks::COBOL_DIR_REJECTED, tree, text.clone());
        }
        // A directive of the source whose page has "$SET: No" (HRCDRHCDIR0X), such as INT and INTLEVEL: lint PRT003.
        for (at, text) in options.not_in_set() {
            first.issue(Certainty::Remark, remarks::NOT_IN_SET, at, text.clone());
        }
    }
    oracle_conditions(tree, model);
}

/// `directives`: those which define constants, in this program or before it.
fn units(tree: &Rc<Tree>, parent: Option<ProgramId>, directives: &mut Vec<Rc<Tree>>, model: &mut Model, options: &mut OptionsSoFar, encodings: &FileEncodings, lines: &DebuggingLines) {
    for c in tree.children() {
        if c.is_node_named("directive") && parent.is_none() {
            options.saw(&c);
            directives.extend(constant_of_directive(&c).map(|_| c));
        } else if is_unit(&c) {
            let id = model.programs.len();
            if parent.is_none() {
                directives.extend(all_below(&c, "directive").into_iter().filter(|d| constant_of_directive(d).is_some()));
            }
            // Those in it are for the programs in it as well.
            let (settings, assigned, spaces_zero, dbcs_space_turned, boolean_literals, normal_order, turned) = match parent {
                Some(p) => {
                    let parent = &model.programs[p];
                    (parent.settings.clone(), parent.assigned.clone(), parent.spaces_zero.clone(), parent.dbcs_space_turned.clone(), parent.boolean_literals.clone(), parent.normal_order.clone(), parent.turned.clone())
                }
                None => {
                    let (settings, assigned, changes, dbcs_space, binary_literals, order, turned) = options.of_unit(&c);
                    let turned = crate::options::settings_by_place(&c, &turned);
                    let spaces_zero = crate::options::statements_with_spaces_zero(&c, settings.spaces_zero, &changes);
                    let dbcs_space_turned = crate::options::turned_dbcs_space(&c, settings.dbcs_space, &dbcs_space);
                    let boolean_literals = match settings.rules.has_micro_focus_bits() {
                        true => crate::options::boolean_literals(&c, settings.binary_literals_are_boolean == Some(true), &binary_literals),
                        false => Default::default(),
                    };
                    let normal_order = crate::options::constants_in_normal_order(&c, settings.constants_in_normal_order, &order);
                    (settings, Rc::new(assigned), Rc::new(spaces_zero), Rc::new(dbcs_space_turned), Rc::new(boolean_literals), Rc::new(normal_order), Rc::new(turned))
                }
            };
            let mut p = program(&c, parent, if parent.is_none() { directives } else { &[] }, &model.programs, settings, turned, assigned, normal_order, encodings, Precompiler { open_esql: model.open_esql, pro_cobol: model.pro_cobol }, lines);
            p.spaces_zero = spaces_zero;
            p.dbcs_space_turned = dbcs_space_turned;
            p.boolean_literals = boolean_literals;
            p.refused.extend(options.refused());
            (p.refused_options, p.may_clear) = match parent {
                Some(p) => (model.programs[p].refused_options.clone(), model.programs[p].may_clear),
                None => (options.all_refused().to_vec(), options.may_clear()),
            };
            // COBSQL does not take object-oriented and nested programs (COBSQL (Known Issues), qzy1742952329320;
            // Database Access Preprocessors, pda1742952467598).
            if p.settings.cobsql.is_some() && (parent.is_some() || p.is_object || !c.is_node_named("sourceUnit")) {
                p.refused.push((c.clone(), "not supported: a nested program, class or method with PREPROCESS(cobsql), as COBSQL does not take object-oriented or nested programs (qzy1742952329320, pda1742952467598)".to_string()));
            }
            oracle_options(&c, &mut p.refused, model.oracle.release);
            if parent.is_none() && OddDigits::of(&p.settings) == OddDigits::ZeroBefore {
                for l in all_below(&c, "alphanumericHexadecimal") {
                    let text = text_of(&l);
                    let Some(digits) = crate::calls::text_in(&text[1..]).filter(|d| d.len() % 2 != 0 && d.bytes().all(|b| b.is_ascii_hexdigit())) else { continue };
                    let what = format!("{text} has an odd number of hexadecimal digits, so one zero is taken before them: X\"0{digits}\" (message 1080, HRLHLHCLANU014F001)");
                    p.issue(Certainty::Remark, remarks::ODD_HEXADECIMAL, &l, what);
                }
            }
            if parent.is_none() && p.settings.rules.empty_literal_is_space == Some(true) {
                for l in all_below(&c, "alphanumericLiteral") {
                    let text = text_of(&l);
                    if matches!(text.strip_prefix(['C', 'c']).unwrap_or(&text), "\"\"" | "''") {
                        p.issue(Certainty::Remark, remarks::EMPTY_LITERAL, &l, format!("{text} has no character, so it is one space (message 1010, COBCH1178)"));
                    }
                }
            }
            if parent.is_none() {
                for t in crate::syntax::line_end_literals_past_margin(&c.tokens_after_preprocessing()) {
                    let at = c.find(&t).unwrap_or_else(|| c.clone());
                    p.refused.push((at, "not supported: a literal which goes on on the next line, with ALPHA-LIT-CONT\"CR\" and text after the right margin, as the page of ALPHA-LIT-CONT does not tell whether the literal then goes on to the end of the line".to_string()));
                }
            }
            model.programs.push(p);
            units(&c, Some(id), directives, model, options, encodings, lines);
        } else {
            units(&c, parent, directives, model, options, encodings, lines);
        }
    }
}

/// The name and the value in `SET CONSTANT name value`, or `DEFINE` in its place.
fn constant_of_directive(directive: &Rc<Tree>) -> Option<(Rc<Tree>, String)> {
    let set = first_below(directive, "set").or_else(|| first_below(directive, "define"))?;
    if let Some(constant) = set.child_named("constant") {
        return cobaltite_core::trees::constant_of_directive(&constant);
    }
    let is_constant = set.all_text().split_whitespace().nth(1).is_some_and(|w| w.eq_ignore_ascii_case("CONSTANT"));
    let name = set.child_named("cdfVariable").filter(|_| is_constant)?;
    Some((name, set.child_named("value")?.all_text().trim().to_string()))
}

/// Like [`first_below`], but stays out of nested programs.
pub(crate) fn part(unit: &Rc<Tree>, name: &str) -> Option<Rc<Tree>> {
    unit.children().iter().filter(|c| !is_unit(c)).find_map(|c| {
        if c.is_node_named(name) { Some(c.clone()) } else { part(c, name) }
    })
}

/// [MF] The name of a program without PROGRAM-ID, if it is the first of its file: "Another way to identify the first source element
/// defined in a file is with the basename, which is derived from the filename" (HRLHLHPDFX01).
fn name_by_file(unit: &Rc<Tree>, rules: &Rules) -> Option<String> {
    if rules.programs_named_by_file != Some(true) || !unit.has_child("programDefinition") {
        return None;
    }
    Some(base_of_file(unit)?.to_uppercase())
}

/// [MF] Gives the first program of a source, `programs`, the name of the file: a CALL has "the Program-ID, the entry point name, or the basename of
/// the source file" (prcall of Server Express 2.0). A source with several programs has the first one in the executable file of its
/// own name, and each later one in that of its PROGRAM-ID (cycomp there, 6.3). One without PROGRAM-ID has that name already (HRLHLHPDFX01), so its
/// file is `Program::file_without_id`: it only tells which of several programs of one name a CALL finds.
///
/// The file is the one given to the command, also where COPY brings the program: what is before the text of a copybook is of that file.
fn name_files(tree: &Rc<Tree>, programs: &mut [Program]) {
    // A prototype is never executed (HRLHLHPDF601).
    let Some(p) = programs.iter_mut().find(|p| p.parent.is_none() && !p.is_prototype()) else { return };
    if p.settings.rules.programs_named_by_file != Some(true) || !p.node.has_child("programDefinition") {
        return;
    }
    let base = tree.raw_start().and_then(|at| base_of(at.resource_name()?));
    let base = base.filter(|base| is_executable_of_source(&p.settings, base) && !base.contains(['.', '/', '\\', '$']));
    match part(&p.node, "programIdParagraph") {
        Some(_) => p.file_name = base,
        None => p.file_without_id = base,
    }
}

/// [MF] Whether the executable file has the name of the source: PROGID-INT-NAME takes it from PROGRAM-ID (HRCDRHCDIR9H), and INT, GNT and OBJ can
/// name another one. With a folder alone, as `INT"lib/"`, it keeps that of the source (HRCDRHCDIR3R).
fn is_executable_of_source(settings: &Settings, base: &str) -> bool {
    let is_base = |file: &str| {
        let name = file.rsplit(['/', '\\']).next().unwrap_or_default();
        name.is_empty() || name.rsplit_once('.').map_or(name, |(name, _)| name) == base
    };
    !settings.executable_has_program_id && settings.executable_files.iter().all(|(_, file)| is_base(file))
}

fn base_of(file: &str) -> Option<String> {
    Some(std::path::Path::new(file).file_stem()?.to_str()?.to_string())
}

/// The basename of the file of a unit, with the letters which the file has.
fn base_of_file(unit: &Rc<Tree>) -> Option<String> {
    base_of(unit.start_position()?.resource_name()?)
}

/// [MF] The name of such a program as the file has it: with CASE names outside are not converted (HRCDRHCDIR1R).
pub(crate) fn letters_by_file(p: &Program) -> Option<String> {
    let has_paragraph = part(&p.node, "programIdParagraph").is_some();
    base_of_file(&p.node).filter(|base| !has_paragraph && base.to_uppercase() == p.name)
}

/// The integer from 0 on which is the value of a constant-name, as every clause takes it that wants an integer (HRLHLHCLANU014F005): digits,
/// with + or not, or H"nn". `settings`: those of the program which describes the constant. GnuCOBOL has H"nn" in such a value too (cobc 3.2,
/// design/probes/record-clause/cobc-3.2.txt).
pub fn integer_value(settings: &Settings, text: &str) -> Option<u64> {
    let text = text.trim();
    let is_known = || settings.rules.has_hexadecimal_constants() && !settings.acu;
    text.parse().ok().or_else(|| is_known().then(|| hexadecimal(text))?)
}

/// [MF] "hexadecimal binary values can be attributed to numeric literals by expressing
/// literals as: H"nn" ... nn can be repeated up to 8 times, but the number of hexadecimal
/// digits must be even" (HRLHLHCLANU014F002): H"0FFFFFFF", the maxNumberBytes of base.cbl of
/// Personal COBOL 1.1, is 268435455. With ACU H"..." is alphanumeric, as in cobaltite-ir.
fn hexadecimal(text: &str) -> Option<u64> {
    let quoted = text.strip_prefix(['H', 'h'])?;
    let quote = quoted.chars().next().filter(|q| matches!(q, '"' | '\''))?;
    let digits = quoted.strip_prefix(quote)?.strip_suffix(quote)?;
    let even = digits.len() % 2 == 0 && (2..=16).contains(&digits.len()) && digits.chars().all(|c| c.is_ascii_hexdigit());
    u64::from_str_radix(digits, 16).ok().filter(|_| even)
}

/// [MF] The word of PROGRAM-ID as it is written, where IDENTIFIERLEN has cut it (GUID-E0DE015B).
pub fn whole_program_name(p: &Program) -> Option<String> {
    let name = part(&p.node, "identificationDivision").and_then(|d| first_below(&d, "programName").or_else(|| first_below(&d, "name")))?;
    crate::syntax::whole_word_of(&name)
}

/// `before`: the programs of the file which come before this one. `assigned`: see [`Program::assigned`].
#[allow(clippy::too_many_arguments)]
fn program(
    unit: &Rc<Tree>,
    parent: Option<ProgramId>,
    directives: &[Rc<Tree>],
    before: &[Program],
    settings: Arc<Settings>,
    turned: Rc<HashMap<usize, Arc<Settings>>>,
    assigned: Rc<Vec<(Rc<Tree>, Arc<Settings>)>>,
    normal_order: Rc<std::collections::HashSet<usize>>,
    encodings: &FileEncodings,
    precompiler: Precompiler,
    lines: &DebuggingLines,
) -> Program {
    let precompiler = Precompiler { open_esql: precompiler.open_esql || settings.open_esql.is_some(), ..precompiler };
    let rules = &settings.rules.clone();
    let name = part(unit, "identificationDivision")
        .and_then(|d| first_below(&d, "programName").or_else(|| first_below(&d, "name")).or_else(|| first_below(&d, "valuetypeName")))
        .map(|n| {
            // [MF] The name in a literal with a prefix, as `Z"SUB"`, is that which a CALL gives (HRLHLHPDFX02, HRLHLHCLANU014F001).
            let of_literal = Some(&n).filter(|n| n.is_node_named("programName")).and_then(|n| crate::calls::name_with_prefix(&settings, &text_of(n)));
            of_literal.map_or_else(|| name_of(&n).trim_matches(['"', '\'']).to_string(), |name| name.to_uppercase())
        })
        .or_else(|| (parent.is_none() && before.is_empty()).then(|| name_by_file(unit, rules)).flatten())
        .unwrap_or_default();
    let contained = ["classDefinition", "valueTypeDefinition", "interfaceDefinition"];
    let is_object = contained.iter().any(|n| unit.has_child(n))
        || ["factoryDefinition", "classObjectDefinition", "instanceDefinition", "propertyDefinition"].iter().any(|n| unit.is_node_named(n));
    let is_method = unit.is_node_named("methodDefinition") || unit.is_node_named(crate::class_body::INITIALIZATION);
    let is_micro_focus = rules.run.recursion == Some(cobaltite_rules::Recursion::MicroFocus);
    let says_recursive = part(unit, "programIdParagraph").is_some_and(|h| says(&h, "RECURSIVE"));
    let by_storage = is_micro_focus
        && (part(unit, "localStorageSection").is_some() || parent.and_then(|q| before.get(q)).is_some_and(|o| o.is_recursive));
    let is_recursive = says_recursive || is_method || by_storage;
    let mut p = Program {
        name,
        parent,
        node: unit.clone(),
        is_recursive,
        is_object,
        is_text: false,
        file_name: None,
        file_without_id: None,
        is_initial: settings.is_initial || part(unit, "programIdParagraph").is_some_and(|i| says(&i, "INITIAL")),
        all_intrinsic: false,
        // The configuration section applies to contained programs.
        pictures: parent.map_or_else(|| pictures(&settings), |p| before[p].pictures.clone()),
        currency_by_clause: false,
        settings,
        assigned,
        spaces_zero: Rc::default(),
        turned,
        dbcs_space_turned: Rc::default(),
        boolean_literals: Rc::default(),
        normal_order,
        refused: Vec::new(),
        refused_options: Vec::new(),
        may_clear: MayClear::default(),
        items: Vec::new(),
        conditions: Vec::new(),
        indexes: Vec::new(),
        index_uses: Vec::new(),
        constants: Vec::new(),
        files: Vec::new(),
        procedures: Vec::new(),
        locals: Vec::new(),
        others: Vec::new(),
        references: Vec::new(),
        dereferences: Vec::new(),
        unknown_dereferences: Vec::new(),
        flow: Flow::default(),
        uses: Vec::new(),
        calls: Vec::new(),
        activations: Vec::new(),
        addressed: Vec::new(),
        entries: Vec::new(),
        pending: Vec::new(),
        gives_away: Vec::new(),
        can_leave: false,
        leaves_parameters: Default::default(),
        leaves_returning: false,
        prototyped: HashMap::new(),
        has_first_prototype: false,
        return_code: Default::default(),
        registers: Vec::new(),
        from_outside: Vec::new(),
        untold: Vec::new(),
        issues: Vec::new(),
        debugging: None,
        debugging_as_run: false,
        unread_clause: None,
        gaps: Vec::new(),
        utf32_alphabets: Vec::new(),
        names: HashMap::new(),
    };
    if let Some(n) = part(unit, "classIdParagraph").and_then(|i| first_below(&i, "typeParameterizedName")) {
        p.other(&n, "class");
    }
    // Those of the programs around it, whose text would be another one here too.
    if let Some(around) = parent.map(|p| &before[p]).filter(|p| !p.gaps.is_empty()) {
        let inherited = around.gaps.iter().filter(|g| g.is_node_named("replaceStatement") && !std::iter::successors(g.parent(), |n| n.parent()).any(|n| Rc::ptr_eq(&n, &around.node)));
        p.gaps.extend(inherited.cloned());
        p.gaps.extend(crate::syntax::replaces_before(&around.node, unit));
    }
    p.debugging_lines(lines, parent.map(|p| &before[p]));
    for d in directives {
        let Some((name_node, value)) = constant_of_directive(d) else { continue };
        let name = name_node.all_text().trim().to_uppercase();
        p.constants.push(Constant { name: name.clone(), node: d.clone(), name_node, global: true, value, by_directive: true, unknown: None, in_normal_order: false });
        p.define(&name, Definition::Constant(p.constants.len() - 1));
    }
    // [MF OO COBOL] The data of Base of the class library, for a class which inherits WITH DATA from
    // it without its source in the run: see `inherited::base_constants`. They are those of the
    // class object, which its methods, its OBJECT paragraph and the methods there see.
    if let Some(class) = unit.child_named("classDefinition") {
        for &(name, value) in crate::inherited::base_constants(&class) {
            if p.names.contains_key(name) {
                continue;
            }
            p.constants.push(Constant { name: name.to_string(), node: class.clone(), name_node: class.clone(), global: true, value: value.to_string(), by_directive: false, unknown: None, in_normal_order: false });
            p.define(name, Definition::Constant(p.constants.len() - 1));
        }
    }
    // [MF OO COBOL] What is missing is the data which the class should have by WITH DATA.
    if crate::inherited::lacks_data(unit) {
        p.gaps.push(unit.clone());
    }
    if let Some(d) = part(unit, "environmentDivision") {
        p.environment(&d, encodings);
    }
    // [MF OO COBOL] A class has its CLASS-CONTROL paragraph also after its environment division.
    if let Some(d) = part(unit, "objectSection").filter(|_| unit.has_child("classDefinition")) {
        p.environment(&d, encodings);
    }
    // [MF OO COBOL] The constant-names of the Object-Storage Section of the class object,
    // which "may be used wherever a literal appears in a format" and "can only be used after
    // it has been described" (Constant-names, GUID-286A88B5 of Visual COBOL 11.0), and which are
    // replaced by their values (8.1.1 of lrpdf4 of Object COBOL 4.1), so no data, which "may only
    // be accessed in class methods" (17.9.1 of lrooxt of Object COBOL 4.1), are used in
    // the instance methods and instance data of the class: the source of the class library of
    // Personal COBOL for Windows 1.1 (1996) declares "maxNumberBytes" and "objectReferenceSize"
    // so and uses them so (base.cbl, chararry.cbl, associtn.cbl). The class object's data is
    // copied into the subclass by WITH DATA, which is where a subclass gets them.
    if rules.run.objects == Some(cobaltite_rules::Objects::MicroFocus) && unit.is_node_named("instanceDefinition") {
        if let Some(class) = parent {
            let factory = before.iter().position(|q| {
                q.parent == Some(class) && (q.node.is_node_named("classObjectDefinition") || q.node.is_node_named("factoryDefinition"))
            });
            if let Some(factory) = factory {
                for c in &before[factory].constants {
                    if c.by_directive || p.names.contains_key(&c.name) {
                        continue;
                    }
                    let name = c.name.clone();
                    p.constants.push(Constant {
                        name: name.clone(),
                        node: c.node.clone(),
                        name_node: c.name_node.clone(),
                        global: c.global,
                        value: c.value.clone(),
                        by_directive: c.by_directive,
                        unknown: c.unknown,
                        in_normal_order: c.in_normal_order,
                    });
                    p.define(&name, Definition::Constant(p.constants.len() - 1));
                }
            }
        }
    }
    // [MF OO COBOL] The data of a CLASS-OBJECT comes first (HRLHLHOOXT05).
    if let Some(d) = unit.child_named("objectStorageSection").filter(|_| unit.is_node_named("classObjectDefinition")) {
        let (section, file, open, last) = (Section::Other, None, Vec::new(), None);
        DataBuilder { p: &mut p, precompiler, before, rules, section, file, open, last, after_gap: false, last_communication: None, in_xd: false }.enter(Section::WorkingStorage, &d);
    }
    if let Some(d) = part(unit, "dataDivision") {
        let (section, file, open, last) = (Section::Other, None, Vec::new(), None);
        let mut builder = DataBuilder { p: &mut p, precompiler, before, rules, section, file, open, last, after_gap: false, last_communication: None, in_xd: false };
        builder.walk(&d);
        crate::report_groups::place_names(builder.p, &d);
        builder.p.blank_when_zero_with_star(&d);
        builder.space_before_the_period(&d);
        builder.p.pictures_of_groups();
    }
    // [MF] The entries of a call prototype without the header of the data division or of a section:
    // the TYPEDEFs of sample.cpy, the example of call prototypes (HRLHLHEXAM02 of 3.0 to 11.0,
    // HRLHLHEXAM01 of the Japanese 2.1 to 2.3 Update 2, lhexam02 of Server Express 4.0 SP2). A prototype
    // is never run (cobaltite_ir leaves it out), so the section only places them; what counts is
    // that their names are defined, for the prototype and for the programs after it (HRLHLHPDF40P).
    let prototype = if unit.is_node_named("callPrototypeDefinition") { Some(unit.clone()) } else { unit.child_named("callPrototypeDefinition") };
    if let Some(prototype) = prototype {
        let entries: Vec<Rc<Tree>> = prototype.children().iter().filter(|c| c.is_node_named("recordDescriptionEntry")).cloned().collect();
        if !entries.is_empty() {
            let (section, file, open, last) = (Section::WorkingStorage, None, Vec::new(), None);
            let mut builder = DataBuilder { p: &mut p, precompiler, before, rules, section, file, open, last, after_gap: false, last_communication: None, in_xd: false };
            for entry in &entries {
                builder.walk(entry);
            }
        }
    }
    let in_header = crate::described::in_header(&p);
    if !in_header.is_empty() {
        let (section, file, open, last) = (Section::Linkage, None, Vec::new(), None);
        let mut builder = DataBuilder { p: &mut p, precompiler, before, rules, section, file, open, last, after_gap: false, last_communication: None, in_xd: false };
        let written = builder.p.items.len();
        in_header.iter().for_each(|d| builder.described(d, written));
    }
    if let Some(d) = part(unit, "procedureDivision") {
        p.collect_procedures(&d, None);
        let (section, file, open, last) = (Section::Block, None, Vec::new(), None);
        DataBuilder { p: &mut p, precompiler, before, rules, section, file, open, last, after_gap: false, last_communication: None, in_xd: false }.block_locals(&d, None);
    }
    p.names_of_files(before);
    p.external_names_differ();
    p.record_areas(unit);
    p.left_in_text();
    p
}

/// Those which a program has if it does not say otherwise.
fn pictures(settings: &Settings) -> PictureSettings {
    let default = PictureSettings::default();
    let numeric_sign = settings.rules.storage.default_sign.map(|s| Sign { leading: s.leading, separate: s.separate });
    // HRLHLHPDF401IMG of Micro Focus, and p. 214 of the Language Reference of Enterprise COBOL 6.4.
    let dialect = settings.rules.dialect();
    let floating_form = dialect.floating_pictures;
    let whose = dialect.currency_sign;
    // The sign of the option CURRENCY of IBM, as the CURRENCY SIGN clause has it (see `Program::currency`): a sign in
    // lower case is also the currency string, which editing puts in as it is, as pictures are read in upper case.
    // `CURRENCY('f')` keeps the case of its literal (Programming Guide of 6.4, SC27-8714-03, p. 358).
    let currency_strings = match settings.currency {
        Some(c) if c.to_ascii_uppercase() != c && whose != CurrencySign::GnuCobol => vec![CurrencyString { symbol: c, string: c.to_string(), bytes: c.is_ascii().then(|| vec![c as u8]), untold: None }],
        _ => Vec::new(),
    };
    // [MF] Without CURRENCY-SIGN the currency symbol is `$` alone: "省略値: CURRENCY-SIGN"36" (すなわち "$")"
    // (HRCDRHCDIR2B of Enterprise Developer 2.3); the default of the others, which also takes `\` and `¥`, is not
    // from a page of Micro Focus.
    let by_default = if whose == CurrencySign::MicroFocus { vec!['$'] } else { default.currency.clone() };
    let currency_rule = (whose == CurrencySign::MicroFocus).then(|| match settings.currency {
        None => "which is no currency symbol without CURRENCY-SIGN, whose default is \"36\", that is $ (HRCDRHCDIR2B)".to_string(),
        Some(c) => format!("which is no currency symbol with CURRENCY-SIGN\"{}\", that is {c} alone (HRCDRHCDIR2B)", c as u32),
    });
    PictureSettings {
        currency: settings.currency.map_or(by_default, |c| vec![c]),
        numeric_sign,
        floating_form,
        currency_strings,
        // For IBM currency symbols are case sensitive (the CURRENCY SIGN clause, p. 129 of the Language Reference of
        // Enterprise COBOL 6.4); see `PictureSettings::currency_case_sensitive`.
        currency_case_sensitive: whose == CurrencySign::Ibm,
        currency_rule,
        ..default
    }
}

impl Program {
    /// Debugging lines which were read wrongly, or of which it is not known what they are: a name which is not defined can be on one.
    /// The lines of an OBJECT or FACTORY are those of its class.
    fn debugging_lines(&mut self, lines: &DebuggingLines, around: Option<&Program>) {
        let is_unit = self.node.is_node_named("sourceUnit") || self.node.is_node_named("methodDefinition");
        self.debugging = if is_unit { lines.misread(&self.node) } else { around.and_then(|a| a.debugging.clone()) };
        let unknown = self.debugging.as_ref().map(|m| m.node.clone());
        let unknown = unknown.or_else(|| lines.unread_clause(&self.node)).or_else(|| around.filter(|_| !is_unit)?.unread_clause.clone());
        self.unread_clause = unknown.clone().filter(|_| self.debugging.is_none());
        if let Some(node) = unknown.filter(|u| !self.gaps.iter().any(|g| Rc::ptr_eq(g, u))) {
            self.gaps.push(node);
        }
    }

    /// The COPY and REPLACE statements left in the text which nothing above came to, as in an FD, a report, a screen or a
    /// sentence, so that no place of the grammar is forgotten: the lowering does not look at every sentence, as those of USE FOR
    /// DEBUGGING without WITH DEBUGGING MODE. After all others, as `gaps` tells what is certain by its order.
    fn left_in_text(&mut self) {
        for left in left_below(&self.node) {
            if !self.gaps.iter().any(|g| Rc::ptr_eq(g, &left)) {
                self.gaps.push(left);
            }
        }
        // An EXEC SQL INCLUDE between the paragraphs of the Identification Division, whose member can have a division.
        let division = part(&self.node, "identificationDivision").map(|d| d.children().to_vec()).unwrap_or_default();
        for paragraphs in division.iter().filter(|c| c.is_node_named("metadata")) {
            self.gaps.extend(paragraphs.children().iter().filter(|c| cobaltite_core::trees::is_include(c)).cloned());
        }
    }

    /// The records of a file share their storage ([MF] HRLHLHPDFB02), and those of the files in one SAME RECORD AREA clause
    /// too (HRLHLHPDF20A). This is the one place which joins files, for the run as well ([`File::area`]). What SAME AREA without RECORD
    /// joins is a rule of the dialect: with Micro Focus "the area being shared includes all storage areas assigned to the files"
    /// (HRLHLHPDF20A), and so it is with RM/COBOL (p. 90 of the Language Reference of version 12); with IBM only files with keys
    /// (PDF p. 184 of that of Enterprise COBOL 6.4). A clause with SORT is about work files, of which a program sees nothing.
    fn record_areas(&mut self, unit: &Rc<Tree>) {
        let mut areas: Vec<usize> = (0..self.files.len()).collect();
        for clause in part(unit, "environmentDivision").iter().flat_map(|d| all_below(d, "sameAreaClause")) {
            let says = |word: &str| clause.child_tokens().iter().any(|t| t.text().eq_ignore_ascii_case(word));
            let joins = |f: &usize| match self.settings.rules.run.same_area {
                _ if says("RECORD") => true,
                _ if says("SORT") || says("SORT-MERGE") => false,
                Some(SameArea::Storage) => true,
                Some(SameArea::RecordAreaIfKeyed) => self.files[*f].is_keyed(),
                Some(SameArea::NoEffect) | None => false,
            };
            let names = clause.children_named("fileName");
            let named: Vec<usize> = names.iter().filter_map(|n| self.files.iter().position(|f| f.name == name_of(n))).filter(joins).map(|f| areas[f]).collect();
            let Some(&first) = named.iter().min() else { continue };
            areas.iter_mut().filter(|a| named.contains(a)).for_each(|a| *a = first);
        }
        for f in 0..self.files.len() {
            let same = areas.iter().zip(&self.files).filter(|(a, _)| **a == areas[f]);
            self.files[f].first_record = same.filter_map(|(_, x)| x.records.first().copied()).next();
            self.files[f].area = areas[f];
        }
    }

    /// A PICTURE clause is only for an elementary item: "can be specified only at the elementary item level" (HRLHLHPDF40G;
    /// p. 207 of the Language Reference of Enterprise COBOL 6.4, SC27-8713-03; NetCOBOL V12.2, B1WD-3477-04, the PICTURE
    /// clause; cobc 3.2 with any -std). A 01 with PIC and items below it has the length of these, so the picture would be
    /// dropped without a word. `PIC X(n) VARYING` of Pro*COBOL is no group in the source: what is in it has no entry.
    fn pictures_of_groups(&mut self) {
        let certainty = if self.gaps.is_empty() { Certainty::Sure } else { Certainty::Unsure };
        let is_written = |i: &DataItem| i.copy_of.is_none() && i.renames.is_none() && i.node.name().unwrap_or_default().ends_with("DescriptionEntry");
        let wrong = self.items.iter().filter(|g| g.copy_of.is_none() && g.children.iter().any(|&c| is_written(&self.items[c])));
        let wrong: Vec<_> = wrong.filter_map(|g| Some((g.node.child_named("pictureClause")?, name_of_item(g).to_string()))).collect();
        for (clause, name) in wrong {
            self.issue(certainty, ids::DATA_PICTURE, &clause, format!("{name} cannot have a PICTURE clause, as it has items in it, and the clause is only for elementary items"));
        }
    }

    /// [MF] With NOBWZSTAR "a BLANK WHEN ZERO clause associated with a PIC * field is rejected" (BWZSTAR, cyadir of
    /// Server Express 1.0 to 2.2 SP1 and Object COBOL 4.1); "NOBWZSTARを指定すると、PIC*フィールドに関連するBLANK WHEN
    /// ZERO句は使用できない" (HRCDRHCDIR1L of Enterprise Developer 2.1 to 11.0). Its phase is the syntax check, so the
    /// program is wrong, whichever section of the data division the item is in. With BWZSTAR, the default, the item
    /// is blank when it is zero.
    fn blank_when_zero_with_star(&mut self, division: &Rc<Tree>) {
        for clause in all_below(division, "blankWhenZeroClause").into_iter().filter(|c| !self.settings_at(c).flags.bwz_star).collect::<Vec<_>>() {
            let mut entry = clause.parent();
            while let Some(e) = entry.clone().filter(|e| !e.name().unwrap_or_default().ends_with("DescriptionEntry")) {
                entry = e.parent();
            }
            let picture = entry.and_then(|e| e.children().iter().find(|c| c.is_node_named("pictureClause")).cloned());
            let Some(string) = picture.and_then(|p| first_below(&p, "pictureString")).map(|s| text_of(&s)) else { continue };
            if string.contains('*') {
                let which = if self.settings.is_without_bwz_star_by_default() { ", the default up to level 11 (BWZSTAR, cyadir)" } else { " (HRCDRHCDIR1L)" };
                self.issue(Certainty::Sure, ids::DATA_BWZ_STAR, &clause, format!(
                    "BLANK WHEN ZERO cannot be given for the picture {string}, which has *, with NOBWZSTAR{which}"
                ));
            }
        }
    }

    /// [MF] "In the same source element, the externalized name of the subject of the entry that includes the EXTERNAL clause must
    /// not be the same as the externalized name of any other entry that includes the EXTERNAL clause" (HRLHLHPDF409 of Enterprise
    /// Developer 2.1). A contained program is a source element of its own. The letters of a literal count, as for the storage (HRLHLHCLANU005).
    fn external_names_differ(&mut self) {
        if !self.settings.external_names_differ() {
            return;
        }
        // The names as they are written, also where IDENTIFIERLEN has cut them. The cut is the reason only between two names,
        // of which it has cut one or both: a literal is as it is written (HRCDRHCDIR99).
        let of_items = self.items.iter().filter(|i| i.external).filter_map(|i| Some((&i.node, i.name.as_deref()?, i.name_node.as_ref()?)));
        let of_files = self.files.iter().filter_map(|f| Some((f.description.as_ref()?, f.name.as_str(), &f.name_node)));
        let mut first: HashMap<String, (String, bool, bool)> = HashMap::new();
        let mut twice = Vec::new();
        for (entry, name, name_node) in of_files.chain(of_items) {
            let Some(external) = crate::calls::external_name(&self.settings, entry, name) else { continue };
            let whole = whole_word_of(name_node);
            let (is_cut, by_literal) = (whole.is_some(), first_below(entry, "externalClause").is_some_and(|c| first_below(&c, "literal").is_some()));
            let name = whole.unwrap_or_else(|| name.to_string());
            match first.get(&external) {
                Some((other, other_is_cut, other_by_literal)) => {
                    let by_cut = (is_cut || *other_is_cut) && !by_literal && !other_by_literal && !name.eq_ignore_ascii_case(other);
                    let reason = if by_cut { format!(", as IDENTIFIERLEN\"{}\" cuts their names (GUID-E0DE015B)", self.settings.identifier_length.unwrap_or_default()) } else { String::new() };
                    twice.push((entry.clone(), format!(
                        "{name} has the external name {external}, as {other} has{reason}, but those of a program have to differ (HRLHLHPDF409)"
                    )));
                }
                None => _ = first.insert(external, (name, is_cut, by_literal)),
            }
        }
        for (entry, text) in twice {
            let clause = first_below(&entry, "externalClause").unwrap_or(entry);
            self.issue(Certainty::Sure, ids::DATA_EXTERNAL_NAME, &clause, text);
        }
    }

    fn define(&mut self, name: &str, definition: Definition) {
        self.names.entry(name.to_string()).or_default().push(definition);
    }

    pub(crate) fn other(&mut self, node: &Rc<Tree>, kind: &'static str) {
        let name = name_of(node);
        self.others.push(OtherName { name: name.clone(), name_node: node.clone(), kind, switch: None, global: true, in_report: None });
        self.define(&name, Definition::Other(self.others.len() - 1));
    }

    /// Items which are only named where a file gets its name.
    pub(crate) fn names_of_files(&mut self, before: &[Program]) {
        for f in 0..self.files.len() {
            let file = &self.files[f];
            let assigned = file.select.as_ref().and_then(|s| first_below(s, "assignToClause")).and_then(|a| assigned_item(&a, &self.settings));
            let assigned = assigned.filter(|a| self.rules_of_assigned(a).assign_defines_items == Some(true));
            let id = || first_below(&first_below(file.description.as_ref()?, "valueOfFileId")?, "dataName");
            let id = id().filter(|_| self.settings.rules.assign_defines_items == Some(true));
            for node in [assigned, id].into_iter().flatten() {
                let name = name_of(&node);
                if is_word(&name) && !self.names.contains_key(&name) && !is_global_around(self.parent, before, &name) {
                    self.others.push(OtherName { name: name.clone(), name_node: node, kind: "name of a file", switch: None, global: false, in_report: None });
                    self.define(&name, Definition::Other(self.others.len() - 1));
                }
            }
        }
        self.dynamic_items(before);
        add_rm_implicit_items(self, before);
    }

    /// [MF] The item which ASSIGN names and the program does not declare: "プログラムでデータ項目が明示的に
    /// 宣言されていない場合は、PICTURE 句 PIC X(255) を使用して、コンパイラがデータ項目を自動的に作成します"
    /// (ファイル名の動的割り当て, BKFHFHNAMES005 of Enterprise Developer 11.0). It is in the working-storage section,
    /// as an item of level 77 without VALUE. So it is without DYNAMIC, unless ASSIGN"EXTERNAL" is on (the note of the same page;
    /// HRCDRHCDIR1D), and after a device such as PRINTER or DISK, which is ignored before a name; not after FROM (HRLHLHPDF209: "If it is not explicitly
    /// declared within the source element, your COBOL system declares it implicitly"). Of several names only the first counts
    /// (the same page). COBOL 3.2 and Object COBOL 4.1, level 10, make it PIC X(65) (Dynamic File Assignment, System Reference Vol 1,
    /// B2433-90044; 2.2.2 of fhname). No page tells the size in the levels before: the point UFI032, which the lowering decides, and
    /// whose value for `unguaranteed` is the same PIC X(65).
    ///
    /// Where nothing else in the program has the word, [`Program::only_assigned`] tells what it stands for.
    fn dynamic_items(&mut self, before: &[Program]) {
        if self.settings.rules.run.variable_contents != Some(cobaltite_rules::VariableContents::MicroFocus) {
            return;
        }
        let size = self.settings.rules.assigned_item_picture();
        for f in 0..self.files.len() {
            let Some(assign) = self.files[f].select.as_ref().and_then(|s| first_below(s, "assignToClause")) else { continue };
            let dynamic = assign.child_tokens().iter().any(|t| t.text().eq_ignore_ascii_case("DYNAMIC"));
            let is_item = |n: &Rc<Tree>| dynamic || self.rules_of_assigned(n).run.assigns_to_items == Some(true);
            let Some(node) = first_assigned(&assign, dynamic, &self.settings).filter(is_item) else { continue };
            let name = name_of(&node);
            if !is_word(&name) || self.names.contains_key(&name) || is_global_around(self.parent, before, &name) {
                continue;
            }
            let item = DataItem {
                level: 77,
                name: Some(name.clone()),
                node: node.clone(),
                name_node: Some(node),
                parent: None,
                children: Vec::new(),
                section: Section::WorkingStorage,
                file: None,
                picture: Some(made_up(size)),
                usage: Usage::Display,
                usage_bytes: None,
                sign: None,
                occurs: None,
                redefines: None,
                renames: None,
                synchronized: false,
                synchronized_itself: false,
                utf32: false,
                national_group: false,
                bit_group: false,
                justified: false,
                blank_when_zero: false,
                global: false,
                external: false,
                value: None,
                value_clause: None,
                type_of: None,

                points_to: None,
                copy_of: None,
                keeps_constant: false,
                has_conditions: false,
                incomplete: false,
                lacks_clauses: false,
                after_gap: false,
                layout: None,
            };
            let id = self.items.len();
            self.define(&name, Definition::Item(id));
            self.items.push(item);
        }
    }

    fn environment(&mut self, node: &Rc<Tree>, encodings: &FileEncodings) {
        // The grammar skips the rest of the paragraph if it comes across
        // something it does not know.
        if node.is_node_named("specialNamesParagraph") && has_own_text(node) {
            self.gaps.push(node.clone());
        }
        for c in node.children() {
            match c.name().unwrap_or_default() {
                // One in which WITH DEBUGGING MODE can be is there already.
                "copyStatement" | "replaceStatement" => self.gaps.extend((is_left(&c) && !self.gaps.iter().any(|g| Rc::ptr_eq(g, &c))).then(|| c.clone())),
                _ if is_skipped_text(&c) => self.gaps.push(c.clone()),
                "decimalIsComma" => self.pictures.decimal_point_is_comma = true,
                "numericSignIs" => {
                    self.pictures.numeric_sign = Some(Sign { leading: c.has_child("leading"), separate: c.has_child("separate") });
                }
                "currencySignIs" => self.currency(&c, encodings),
                "alphabetIs" => {
                    self.first_identifier(&c, "alphabet name");
                    let utf32 = first_below(&c, "alphabetType").is_some_and(|t| name_of(&t).starts_with("UTF32"));
                    if let Some(n) = first_below(&c, "identifier").filter(|_| utf32) {
                        self.utf32_alphabets.push(name_of(&n));
                    }
                }
                "programSpecifier" => self.first(&c, "programName", "program"),
                // The class itself can be in it, with the name which Java has for it.
                "classSpecifier" => {
                    let name = first_below(&c, "className").map(|n| name_of(&n));
                    let is_class = |d: &Definition| matches!(d, Definition::Other(o) if self.others[*o].kind == "class");
                    if !name.and_then(|n| self.names.get(&n)).is_some_and(|all| all.iter().any(is_class)) {
                        self.first(&c, "className", "class");
                    }
                }
                // [MF OO COBOL] The classes which a program or class uses, the class itself too.
                "classControlParagraph" => {
                    for n in c.children_named("className") {
                        let is_class = |d: &Definition| matches!(d, Definition::Other(o) if self.others[*o].kind == "class");
                        if !self.names.get(&name_of(&n)).is_some_and(|all| all.iter().any(is_class)) {
                            self.other(&n, "class");
                        }
                    }
                }
                "interfaceSpecifier" => self.first(&c, "interfaceName", "interface"),
                "delegateSpecifier" => self.first(&c, "delegateName", "delegate"),
                "enumSpecifier" => self.first(&c, "enumName", "enumeration"),
                "propertySpecifier" => self.first(&c, "propertyName", "property"),
                "functionSpecifier" => {
                    self.all_intrinsic |= says(&c, "ALL");
                    for n in c.children_named("functionName") {
                        let kind = if functions::is_intrinsic(&name_of(&n)) { "intrinsic function" } else { "function" };
                        self.other(&n, kind);
                    }
                }
                "classIs" => self.first_identifier(&c, "class name"),
                "localeIs" => self.first_identifier(&c, "locale name"),
                "mnemonicName" => self.other(&c, "mnemonic name"),
                "conditionName" => {
                    self.other(&c, "switch condition");
                    let switch = node.child_named("mnemonicName").map(|n| name_of(&n));
                    self.others.last_mut().expect("it was added").switch = switch;
                }
                "symbolicConstantIs" => {
                    for w in c.children_named("symbolicConstant") {
                        self.other(&w, "symbolic constant");
                    }
                }
                "positioningUnitIs" | "printingModeIs" => {}
                "symbolicChars" => {
                    for w in all_below(&c, "cobolWord") {
                        self.other(&w, "symbolic character");
                    }
                }
                "selectStatement" => {
                    if let Some(n) = first_below(&c, "fileName") {
                        let f = self.file(&n);
                        self.files[f].select = Some(c.clone());
                    }
                    // A key made of several items has a name of its own, which the name of the file can qualify.
                    let file = first_below(&c, "fileName").map(|n| name_of(&n));
                    for k in all_below(&c, "recordKeyDefinition") {
                        if let Some(n) = first_below(&k, "identifier") {
                            self.other(&n, "record key");
                            self.others.last_mut().expect("it was added").switch = file.clone();
                        }
                    }
                }
                _ => self.environment(&c, encodings),
            }
        }
    }

    fn first_identifier(&mut self, node: &Rc<Tree>, kind: &'static str) {
        self.first(node, "identifier", kind);
    }

    fn first(&mut self, node: &Rc<Tree>, name: &str, kind: &'static str) {
        if let Some(n) = first_below(node, name) {
            self.other(&n, kind);
        }
    }

    /// CURRENCY SIGN IS literal-6 [WITH PICTURE SYMBOL literal-7]. literal-6 is the currency
    /// string, and the symbol in pictures is literal-7, or else literal-6, which must then be one
    /// character. Both are alphanumeric literals, which can be hexadecimal ones: X"24" is `$`.
    /// What each compiler excludes, by the CURRENCY SIGN clause on p. 129-130 of the Language
    /// Reference of Enterprise COBOL 6.4, HRLHLHPDF205 of Micro Focus, and for GnuCOBOL what
    /// cobc 3.2 refuses with "invalid character in currency symbol" (the OpenCOBOL 1.1
    /// Programmer's Guide only says "any single character").
    fn currency(&mut self, node: &Rc<Tree>, encodings: &FileEncodings) {
        let Some(sign) = first_below(node, "sign").and_then(|c| first_below(&c, "literal")) else { return };
        let symbol = first_below(node, "symbol").and_then(|c| first_below(&c, "literal"));
        let whose = self.settings.rules.dialect().currency_sign;
        let odd = OddDigits::of(&self.settings);
        let value = match currency_literal(&text_of(&sign), &encodings.of(&sign), odd, &self.settings.rules) {
            Ok(v) => v,
            Err(why) => return self.issue(Certainty::Sure, ids::DATA_CURRENCY_SIGN, &sign, format!("{} cannot be the currency sign, {why}", text_of(&sign))),
        };
        let checked = match &symbol {
            None => currency_symbol(&value, whose, false),
            Some(_) => currency_string(&value, whose, &encodings.of(&sign)),
        };
        if let Err(why) = checked {
            return self.issue(Certainty::Sure, ids::DATA_CURRENCY_SIGN, &sign, format!("{} cannot be the currency sign, {why}", text_of(&sign)));
        }
        let c = match &symbol {
            None => value.chars().next().expect("one character"),
            Some(l) => match currency_literal(&text_of(l), &encodings.of(l), odd, &self.settings.rules).and_then(|s| currency_symbol(&s, whose, true).map(|_| s)) {
                Ok(s) => s.chars().next().expect("one character"),
                Err(why) => return self.issue(Certainty::Sure, ids::DATA_CURRENCY_SYMBOL, l, format!("{} cannot be a currency symbol, {why}", text_of(l))),
            },
        };
        // The clause takes the place of the default and of the option CURRENCY, which is then ignored ("CURRENCY"
        // in the Programming Guide of 6.4, SC27-8714-03, p. 358), with the currency string of its sign. Only the
        // first clause does: the next ones add their symbols, also when the list is still that of the default, as
        // `$` alone of Micro Focus after CURRENCY SIGN IS "$".
        let by_default = pictures(&self.settings);
        if !std::mem::replace(&mut self.currency_by_clause, true) && self.pictures.currency == by_default.currency {
            self.pictures.currency.clear();
            self.pictures.currency_strings.retain(|s| !by_default.currency_strings.contains(s));
            self.pictures.currency_rule = None;
        }
        // For IBM "D" and "d" are different currency symbols (p. 129-130), and pictures are read here in
        // upper case.
        if let Some(&other) = self.pictures.currency.iter().find(|&&s| whose == CurrencySign::Ibm && s != c && s.eq_ignore_ascii_case(&c)) {
            let at = symbol.as_ref().unwrap_or(&sign);
            return self.issue(Certainty::Sure, ids::DATA_CURRENCY_CASE, at, format!(
                "not supported: the currency symbols \"{other}\" and \"{c}\", which differ only in case (the CURRENCY SIGN clause, p. 129-130 of the Language Reference of Enterprise COBOL 6.4), as pictures are read here in upper case"
            ));
        }
        self.pictures.currency.push(c);
        // Editing puts in the currency string where the symbol is, which pictures have in upper case, so
        // also a symbol in lower case without PICTURE SYMBOL, as "f", is put in as it is. cobc 3.2 puts in the
        // symbol instead: "EUR" WITH PICTURE SYMBOL "@" edits 5 as " @5.00" in @@9.99, which GnuCOBOL
        // follows.
        //
        // [MF] A string with other characters than ASCII is put in by its bytes in the encoding of the source; no page of
        // the other dialects is read for it. Without PICTURE SYMBOL their symbol keeps its one position, and editing refuses it.
        let is_micro_focus = whose == CurrencySign::MicroFocus;
        if (value != c.to_ascii_uppercase().to_string() || !c.is_ascii() && is_micro_focus) && whose != CurrencySign::GnuCobol {
            let bytes = match encodings.of(&sign) {
                _ if value.is_ascii() => Some(value.clone().into_bytes()),
                FileEncoding::Known(e) if is_micro_focus => cobaltite_core::util::encode_with(&value, e.as_deref()).ok(),
                _ => None,
            };
            let untold = bytes.as_ref().filter(|b| symbol.is_none() && b.len() > 1).map(|bytes| {
                let place = format!(
                    "not supported: the currency sign {value:?} without PICTURE SYMBOL, which has {} bytes in the encoding of the source, as the page asks for \"a single character\" and does not tell whether that is a byte (HRLHLHPDF205): write PICTURE SYMBOL",
                    bytes.len()
                );
                match cobaltite_rules::unspecified::registry().decide("UDT067", &self.settings.rules.unspecified).noted() {
                    Err(refusal) => refusal.with(&place),
                    Ok(value) => unreachable!("UDT067 has no value, so the registry accepts none: {value}"),
                }
            });
            self.pictures.currency_strings.push(CurrencyString { symbol: c, string: value, bytes, untold });
        }
    }

    /// The file with the name in `node`, which is added if needed.
    fn file(&mut self, node: &Rc<Tree>) -> usize {
        let name = name_of(node);
        if let Some(i) = self.files.iter().position(|f| f.name == name) {
            return i;
        }
        self.files.push(File {
            name: name.clone(),
            name_node: node.clone(),
            select: None,
            description: None,
            is_sort_file: false,
            global: false,
            records: Vec::new(),
            first_record: None,
            area: self.files.len(),
        });
        let i = self.files.len() - 1;
        self.define(&name, Definition::File(i));
        i
    }

    fn collect_procedures(&mut self, node: &Rc<Tree>, section: Option<usize>) {
        for c in node.children() {
            let (name, is_section) = match c.name().unwrap_or_default() {
                "section" | "declarativeSection" => ("sectionName", true),
                "paragraph" => ("paragraphName", false),
                // Statements do not contain procedures.
                "sentence" => continue,
                _ if is_unit(&c) => continue,
                "copyStatement" => {
                    if !is_copied(&c) {
                        self.gaps.push(c.clone());
                    }
                    continue;
                }
                _ => {
                    self.collect_procedures(&c, section);
                    continue;
                }
            };
            let Some(name_node) = first_below(&c, name) else { continue };
            self.procedures.push(Procedure {
                name: name_of(&name_node),
                node: c.clone(),
                name_node,
                is_section,
                section: if is_section { None } else { section },
            });
            if is_section {
                self.collect_procedures(&c, Some(self.procedures.len() - 1));
            }
        }
    }
}

/// [MF] Implicit data-names of RM/COBOL (sjz1742952238557; RM/COBOL Language Reference 12, pp. 69, 70, 78, 79, 81, 83,
/// 88, 105, 107, 120): where a data-name in one of these clauses is not qualified and not defined in the Data Division,
/// the compiler assumes an item of the Working-Storage Section. DIALECT"RM" assumes them too, and a remark `NAM002` is
/// given for each; RM/COBOL itself assumes its `ASSIGN` data-name too (p. 79).
fn add_rm_implicit_items(p: &mut Program, before: &[Program]) {
    let (with_message, in_assign) = match p.settings.rules.implicit_items {
        Some(ImplicitItems::AssumedWithMessage) => (true, false),
        Some(ImplicitItems::Assumed) => (false, true),
        Some(ImplicitItems::None) | None => return,
    };
    let mut found: Vec<(Rc<Tree>, &'static str, bool)> = Vec::new();
    if let Some(env) = part(&p.node, "environmentDivision") {
        collect_rm_implicit(&env, in_assign, &mut found);
    }
    if let Some(data) = part(&p.node, "dataDivision") {
        collect_rm_implicit(&data, in_assign, &mut found);
    }
    for (node, picture, binary) in found {
        let name = name_of(&node);
        if !is_word(&name) || p.names.contains_key(&name) || is_global_around(p.parent, before, &name) {
            continue;
        }
        let (usage, usage_bytes) = if binary { (Usage::Binary, Some(4)) } else { (Usage::Display, None) };
        let item = DataItem {
            level: 77,
            name: Some(name.clone()),
            node: node.clone(),
            name_node: Some(node.clone()),
            parent: None,
            children: Vec::new(),
            section: Section::WorkingStorage,
            file: None,
            picture: Some(made_up(picture)),
            usage,
            usage_bytes,
            sign: None,
            occurs: None,
            redefines: None,
            renames: None,
            synchronized: false,
            synchronized_itself: false,
            utf32: false,
            national_group: false,
            bit_group: false,
            justified: false,
            blank_when_zero: false,
            global: false,
            external: false,
            value: None,
            value_clause: None,
            type_of: None,
            points_to: None,
            copy_of: None,
            keeps_constant: false,
            has_conditions: false,
            incomplete: false,
            lacks_clauses: false,
            after_gap: false,
            layout: None,
        };
        let id = p.items.len();
        p.define(&name, Definition::Item(id));
        if with_message {
            let desc = if binary { format!("PIC {picture} BINARY(4)") } else { format!("PIC {picture}") };
            let text = format!("{name} is not defined in the Data Division, so the compiler assumes {desc} in the Working-Storage Section (RM/COBOL Language Reference Manual, second edition; sjz1742952238557)");
            p.issue(Certainty::Remark, remarks::IMPLICIT_DATA_NAME, &node, text);
        }
        p.items.push(item);
    }
}

/// The data-names of the clauses of [`add_rm_implicit_items`], those of ASSIGN if `in_assign`, with their pictures and
/// whether USAGE is BINARY (4).
fn collect_rm_implicit(node: &Rc<Tree>, in_assign: bool, out: &mut Vec<(Rc<Tree>, &'static str, bool)>) {
    for c in node.children() {
        if is_unit(&c) {
            continue;
        }
        match c.name().unwrap_or_default() {
            "crtStatusIs" => {
                if let Some(n) = first_below(&c, "dataName") {
                    out.push((n, "9(9)", true));
                }
            }
            "cursorIs" => {
                if let Some(n) = first_below(&c, "dataName") {
                    out.push((n, "9(6)", false));
                }
            }
            "fileStatusClause" => {
                for q in all_below(&c, "qualifiedDataName") {
                    if let Some(n) = unqualified_qualified(&q) {
                        out.push((n, "X(2)", false));
                    }
                }
            }
            "paddingClause" => {
                let name = match first_below(&c, "qualifiedDataName") {
                    Some(q) => unqualified_qualified(&q),
                    None => first_below(&c, "dataName"),
                };
                if let Some(n) = name {
                    out.push((n, "X(1)", false));
                }
            }
            "relativeKeyClause" => {
                if let Some(def) = first_below(&c, "recordKeyDefinition") {
                    if let Some(n) = unqualified_in_record_key(&def) {
                        out.push((n, "9(9)", true));
                    }
                }
            }
            "linageClause" => {
                for n in all_below(&c, "dataName") {
                    out.push((n, "9(9)", true));
                }
            }
            "recordClause" => {
                if let Some(rec) = first_below(&c, "recordIsVaryingClause") {
                    if let Some(n) = first_below(&rec, "fileName") {
                        out.push((n, "9(9)", true));
                    }
                }
            }
            "occursClause" => {
                if let Some(dep) = c.child_named("dependingOn") {
                    if let Some(n) = first_below(&dep, "qualifiedDataName").and_then(|q| unqualified_qualified(&q)) {
                        out.push((n, "9(9)", true));
                    }
                }
            }
            "valueOfFileId" => {
                if let Some(n) = c.child_named("dataName").filter(|_| !c.has_child("qualifier")) {
                    out.push((n, "X(256)", false));
                }
            }
            "valueOf" => {
                for n in all_below(&c, "dataName") {
                    out.push((n, "X(256)", false));
                }
            }
            "assignClause" if in_assign => {
                if let Some(n) = unqualified_assign_data_name(&c) {
                    out.push((n, "X(256)", false));
                }
            }
            _ => collect_rm_implicit(&c, in_assign, out),
        }
    }
}

/// The data-name of a `qualifiedDataName` when it is not qualified.
fn unqualified_qualified(q: &Rc<Tree>) -> Option<Rc<Tree>> {
    if q.has_child("qualifier") {
        return None;
    }
    q.child_named("dataName")
}

/// The data-name of a RELATIVE KEY clause when it is not qualified.
fn unqualified_in_record_key(def: &Rc<Tree>) -> Option<Rc<Tree>> {
    if def.has_child("identifier") || def.has_child("literal") {
        return None;
    }
    if let Some(q) = def.child_named("qualifiedDataName") {
        return unqualified_qualified(&q);
    }
    let n = def.child_named("dataName")?;
    (!def.children().iter().any(|c| c.is_node_named("qualifier"))).then_some(n)
}

/// [RM] The data-name of the ASSIGN clause of RM/COBOL (LRM p. 79, and p. 88 for sort-merge files) when it is not qualified.
fn unqualified_assign_data_name(clause: &Rc<Tree>) -> Option<Rc<Tree>> {
    let to = clause.child_named("assignToClause")?;
    let parts = crate::assigned::parts(&to);
    if parts.iter().any(|p| matches!(p, Part::Word(w) if w == "EXTERNAL" || w == "DYNAMIC")) {
        return None;
    }
    let qualified_after = |parts: &[Part], at: usize| matches!(parts.get(at + 1), Some(Part::Node(q)) if q.is_node_named("qualifier"));
    for (i, p) in parts.iter().enumerate() {
        let Part::Node(n) = p else { continue };
        match n.name().unwrap_or_default() {
            "diskClause" => {
                let inner = crate::assigned::parts(n);
                for (j, ip) in inner.iter().enumerate() {
                    let Part::Node(m) = ip else { continue };
                    match m.name().unwrap_or_default() {
                        "literal" => return None,
                        "dataName" => {
                            let qualified = matches!(inner.get(j + 1), Some(Part::Node(q)) if q.is_node_named("qualifier"));
                            return (!qualified).then(|| m.clone());
                        }
                        _ => {}
                    }
                }
                return None;
            }
            "literal" => return None,
            "name" | "dataName" => {
                let word = text_of(n).to_uppercase();
                if crate::assigned::rm_device_word(&word).is_some() {
                    continue;
                }
                return (!qualified_after(&parts, i)).then(|| n.clone());
            }
            _ => {}
        }
    }
    None
}

/// The name in an ASSIGN clause which can be that of an item. After EXTERNAL it is
/// only for the operating system, and after DYNAMIC, FROM or USING the item has to
/// be declared.
fn assigned_item(assign: &Rc<Tree>, settings: &crate::Settings) -> Option<Rc<Tree>> {
    let names = |node: &Rc<Tree>, name| node.children_named(name).last().cloned().filter(|_| !declares_itself(node));
    match assign.child_named("diskClause") {
        Some(disk) => names(&disk, "dataName").filter(|_| !declares_itself(assign) && !disk.has_child("qualifier")),
        None => {
            // [MF] A device word of RM/COBOL read as a name is no name of an item (sjz1742952238557; Language Reference 12,
            // p. 79).
            let names = assign
                .children_named("name")
                .into_iter()
                .filter(|n| crate::assigned::rm_assigned_device_word(settings, &text_of(n).to_uppercase()).is_none());
            names.last().filter(|_| !declares_itself(assign))
        }
    }
}

/// [MF] The first name of an `assignToClause` or of the device in it, if it is a word without a qualifier which can be an item that
/// the program does not declare.
fn first_assigned(assign: &Rc<Tree>, dynamic: bool, settings: &crate::Settings) -> Option<Rc<Tree>> {
    let device = assign.child_named("diskClause");
    if !dynamic && declares_itself(assign) || device.as_ref().is_some_and(declares_itself) {
        return None;
    }
    let names = device.as_ref().unwrap_or(assign).children();
    let mut names = names.into_iter().filter(|c| {
        c.is_node()
            && matches!(c.name(), Some("name" | "dataName" | "literal" | "nonstopFileName" | "qualifier"))
            && !(c.is_node_named("name") && crate::assigned::rm_assigned_device_word(settings, &text_of(c).to_uppercase()).is_some())
    });
    let first = names.next().filter(|n| matches!(n.name(), Some("name" | "dataName")))?;
    names.next().is_none_or(|n| !n.is_node_named("qualifier")).then_some(first)
}

fn declares_itself(node: &Rc<Tree>) -> bool {
    node.child_tokens().iter().any(|t| ["EXTERNAL", "DYNAMIC", "FROM", "USING", "VARYING"].iter().any(|w| t.text().eq_ignore_ascii_case(w)))
}

fn is_global_around(mut parent: Option<ProgramId>, before: &[Program], name: &str) -> bool {
    while let Some(p) = parent.map(|id| &before[id]) {
        if p.names.get(name).is_some_and(|d| d.iter().any(|d| p.is_global(*d))) {
            return true;
        }
        parent = p.parent;
    }
    false
}

/// The precompiler whose SQL the program has, as far as it is given: by it an item `SQL TYPE IS ...` is made.
#[derive(Clone, Copy)]
struct Precompiler {
    open_esql: bool,
    pro_cobol: bool,
}

struct DataBuilder<'a> {
    p: &'a mut Program,
    precompiler: Precompiler,
    before: &'a [Program],
    rules: &'a Rules,
    section: Section,
    file: Option<usize>,
    /// The items which are still open, from the level 01 item inwards.
    open: Vec<ItemId>,
    last: Option<ItemId>,
    after_gap: bool,
    /// The area of the last CD.
    last_communication: Option<ItemId>,
    /// After an XD of the XML syntax of Micro Focus, until the next file or section.
    in_xd: bool,
}

impl DataBuilder<'_> {
    /// [MF] The items of parameterized sections and DECLARE statements, see [`BlockLocal`].
    fn block_locals(&mut self, node: &Rc<Tree>, block: Option<usize>) {
        for c in node.children() {
            match c.name().unwrap_or_default() {
                _ if is_unit(&c) => {}
                "section" | "declarativeSection" | "paragraph" => {
                    let i = self.p.procedures.iter().position(|p| Rc::ptr_eq(&p.node, &c));
                    if let (Some(i), Some(header)) = (i, c.child_named("sectionParameters")) {
                        self.section_locals(&header, i);
                    }
                    self.block_locals(&c, i.or(block));
                }
                "declareStatement" => self.declared(&c, block),
                _ => self.block_locals(&c, block),
            }
        }
    }

    /// The parameters and the RETURNING item of a parameterized section (HRLHLHPDF601 of
    /// Visual COBOL 9.0).
    fn section_locals(&mut self, header: &Rc<Tree>, section: usize) {
        for param in header.children_named("sectionParameter") {
            let words = param.child_tokens();
            let is = |w: &str| words.iter().any(|t| t.text().eq_ignore_ascii_case(w));
            let passing = if is("REFERENCE") { calls::Passing::Reference } else { calls::Passing::Value };
            let default = param.children().iter().find(|c| c.is_node() && !c.is_node_named("dataName") && !c.is_node_named("typeName")).cloned();
            let (Some(name), ty) = (param.child_named("dataName"), param.child_named("typeName")) else { continue };
            self.block_local(&param, &name, ty.as_ref(), Some(section), LocalRole::Parameter { passing, default });
        }
        let after = header.children().iter().skip_while(|c| !c.token().is_some_and(|t| t.text().eq_ignore_ascii_case("RETURNING"))).cloned().collect::<Vec<_>>();
        let name = after.iter().find(|c| c.is_node_named("dataName")).cloned();
        let ty = after.iter().find(|c| c.is_node_named("typeName")).cloned();
        if let Some(name) = name {
            self.block_local(header, &name, ty.as_ref(), Some(section), LocalRole::Returning);
        }
    }

    /// The names of a DECLARE statement, each with the type and value after it (GUID-E7356F19
    /// of Visual COBOL 9.0). With OCCURS there is none, as tables of locals are not supported.
    fn declared(&mut self, statement: &Rc<Tree>, block: Option<usize>) {
        let mut names: Vec<Rc<Tree>> = Vec::new();
        let (mut ty, mut value, mut is_table, mut after_equals) = (None, None, false, false);
        let done = |b: &mut Self, names: &mut Vec<Rc<Tree>>, ty: &mut Option<Rc<Tree>>, value: &mut Option<Rc<Tree>>, is_table: &mut bool| {
            for name in names.drain(..) {
                if !*is_table {
                    let role = LocalRole::Declared { statement: statement.clone(), value: value.clone() };
                    b.block_local(statement, &name, ty.as_ref(), block, role);
                }
            }
            (*ty, *value, *is_table) = (None, None, false);
        };
        for c in statement.children() {
            if let Some(t) = c.token() {
                let word = t.text().trim().to_uppercase();
                if word.is_empty() {
                    continue;
                }
                after_equals = word == "=";
                is_table |= word == "OCCURS";
                continue;
            }
            if c.is_node_named("dataName") && (ty.is_some() || value.is_some()) && !after_equals {
                done(self, &mut names, &mut ty, &mut value, &mut is_table);
            }
            match c.name().unwrap_or_default() {
                "dataName" if !after_equals => names.push(c.clone()),
                "typeName" => ty = Some(c.clone()),
                _ if after_equals => {
                    value = Some(c.clone());
                    after_equals = false;
                }
                _ => {}
            }
        }
        done(self, &mut names, &mut ty, &mut value, &mut is_table);
    }

    /// An item of a block. Without a type there is none, as no manual tells what it is then.
    fn block_local(&mut self, node: &Rc<Tree>, name_node: &Rc<Tree>, ty: Option<&Rc<Tree>>, block: Option<usize>, role: LocalRole) {
        let Some(ty) = ty else { return };
        let item = self.record_of_type(node, name_node, ty);
        self.p.locals.push(BlockLocal { item, block, role });
    }

    /// [MF managed COBOL] An item which a header describes: a record of the linkage section, whose place the AS phrase takes
    /// (HRLHLHDPF602). One which is among the first `written` items, those of the data division, has its record there. An array has
    /// none, see `Resolver::locals`.
    fn described(&mut self, d: &crate::described::Described, written: usize) {
        let record = crate::described::record_of(&self.p.items[..written], d);
        if d.is_array && record.is_none() {
            return;
        }
        let item = record.unwrap_or_else(|| self.record_of_type(&d.node, &d.name, &d.ty));
        // The header names it, as USING names a record of the linkage section. In a procedure division `resolve` finds that.
        if d.name.ancestor("procedureDivision").is_some() {
            return;
        }
        let outcome = Outcome::Resolved(Target { program: self.before.len(), definition: Definition::Item(item) });
        self.p.references.push(Reference { name: name_of(&d.name), qualifiers: Vec::new(), node: d.name.clone(), outcome });
    }

    /// A record of the section we are in, described by the name of a type.
    fn record_of_type(&mut self, node: &Rc<Tree>, name_node: &Rc<Tree>, ty: &Rc<Tree>) -> ItemId {
        let id = self.p.items.len();
        let mut item = self.item(node, 1, Some(name_node.clone()), None);
        item.section = self.section;
        let type_name = name_of(ty);
        let typedef = match self.micro_focus_types() {
            true => self.type_of_micro_focus(ty, false, id),
            false => self.type_called(&type_name, id),
        };
        if typedef.is_none() {
            item.usage = Usage::from_text(&type_name);
        }
        let name = item.name.clone();
        self.p.items.push(item);
        if let Some(name) = &name {
            self.p.define(name, Definition::Item(id));
        }
        if let Some((program, source)) = typedef {
            let outcome = Outcome::Resolved(Target { program, definition: Definition::Item(source) });
            self.p.references.push(Reference { name: type_name, qualifiers: Vec::new(), node: ty.clone(), outcome });
            self.copy(program, source, id);
        }
        id
    }

    fn enter(&mut self, section: Section, node: &Rc<Tree>) {
        self.section = section;
        self.in_xd = false;
        self.file = None;
        self.open.clear();
        self.last = None;
        self.walk(node);
    }

    fn walk(&mut self, node: &Rc<Tree>) {
        for c in node.children() {
            match c.name().unwrap_or_default() {
                "fileSection" => self.enter(Section::File, &c),
                "workingStorageSection" => self.enter(Section::WorkingStorage, &c),
                "localStorageSection" => self.enter(Section::LocalStorage, &c),
                "linkageSection" => self.enter(Section::Linkage, &c),
                "communicationSection" => self.enter(Section::Communication, &c),
                // [MF OO COBOL] The data of a class or of each of its objects (HRLHLHOOXT05, 06).
                "objectStorageSection" => self.enter(Section::WorkingStorage, &c),
                // [MF] "In a single-threaded environment, thread-local storage behaves exactly as working storage"
                // (HRLHLHPDF304). Not yet for that of a class or a method.
                "threadLocalStorageSection" if !self.p.is_object && !self.p.node.is_node_named("methodDefinition") => {
                    self.enter(Section::WorkingStorage, &c);
                    for clause in all_below(&c, "externalClause") {
                        self.p.refused.push((clause, "EXTERNAL cannot be given in the THREAD-LOCAL-STORAGE SECTION (HRLHLHPDF304)".into()));
                    }
                }
                "reportSection" | "screenSection" | "threadLocalStorageSection"
                | "basedStorageSection" | "constantSection" | "windowSection" => self.enter(Section::Other, &c),
                // [MF] An XD of the XML syntax describes its file as an FD does, with the records after it
                // (HRLHLHXMLS02); they are not records of the file of an FD before it.
                "fdFileDescriptionEntry" | "sdFileDescriptionEntry" | "xdFileDescriptionEntry" => self.file_description(&c),
                "dataDescriptionEntry" => {
                    self.entry(&c);
                    self.gaps_of_entry(&c);
                }
                "constantEntry" => self.constant(&c),
                "communicationDescriptionEntry" => {
                    for n in all_below(&c, "cdName") {
                        self.p.other(&n, "communication description");
                        self.communication(&n, &c);
                    }
                }
                "reportDescriptionEntry" => {
                    if let Some(n) = first_below(&c, "reportName") {
                        self.p.other(&n, "report");
                    }
                }
                "reportGroupDescriptionEntry" => {
                    if let Some(n) = c.child_named("dataName") {
                        self.p.other(&n, "report group");
                    }
                    self.counters(&c);
                }
                "screenDescriptionEntry" | "windowDescriptionEntry" => {
                    if let Some(n) = c.child_named("screenName") {
                        self.p.other(&n, "screen item");
                    }
                }
                "copyStatement" | "replaceStatement" => {
                    if is_left(&c) {
                        self.gap(&c);
                    }
                }
                _ if is_skipped_text(&c) => self.gap(&c),
                "execSQLStatement" => {
                    if says(&c, "SQLCA") || says(&c, "SQLDA") {
                        // These are known to be records of their own.
                        self.p.gaps.push(c.clone());
                    } else if says(&c, "INCLUDE") {
                        self.gap(&c);
                    }
                }
                _ => self.walk(&c),
            }
        }
    }

    /// The area of a CD, as the standard describes it. The records after it
    /// redefine it.
    fn communication(&mut self, name: &Rc<Tree>, entry: &Rc<Tree>) {
        let format = |n: u32| entry.child_named(&format!("communicationDescriptionEntry_format{n}"));
        // Name, picture, and the clause.
        let input: &[(&str, &str)] = &[
            ("X(12)", "QUEUE"), ("X(12)", "SUB-QUEUE-1"), ("X(12)", "SUB-QUEUE-2"), ("X(12)", "SUB-QUEUE-3"), ("9(6)", "DATE"), ("9(8)", "TIME"),
            ("X(12)", "SOURCE"), ("9(4)", "LENGTH"), ("X", "END"), ("XX", "STATUS"), ("9(6)", "COUNT"),
        ];
        let output: &[(&str, &str)] = &[("9(4)", "COUNT"), ("9(4)", "LENGTH"), ("XX", "STATUS"), ("X", "ERROR"), ("X(12)", "DESTINATION")];
        let both: &[(&str, &str)] = &[("9(6)", "DATE"), ("9(8)", "TIME"), ("X(12)", "TERMINAL"), ("9(4)", "LENGTH"), ("X", "END"), ("XX", "STATUS")];
        let found = [(1, input), (2, output), (3, both)].into_iter().find_map(|(n, fields)| Some((format(n)?, fields)));
        let Some((node, fields)) = found else {
            // That of Hitachi has another area.
            all_below(entry, "dataName").iter().for_each(|n| self.p.other(n, "communication field"));
            self.last_communication = None;
            return;
        };
        // The clauses name a field each, and without them there is a list.
        let (mut names, mut listed, mut clause) = (Vec::new(), 0, None);
        let (mut table, mut indexes) = (None, Vec::new());
        for c in node.children() {
            match (c.name().unwrap_or_default(), c.token()) {
                ("cdName", _) => clause = None,
                ("dataName", _) => {
                    let field = clause.take().or_else(|| {
                        listed += 1;
                        (listed <= fields.len()).then(|| listed - 1)
                    });
                    match field {
                        Some(i) => names.push((i, c.clone())),
                        None => self.p.issue(Certainty::Sure, ids::DATA_CD_NAMES, &c, format!("{} is one name more than there are fields in this CD", name_of(&c))),
                    }
                }
                ("integer", _) => table = text_of(&c).parse::<u64>().ok().filter(|n| *n > 0),
                ("indexName", _) => indexes.push(c.clone()),
                (_, Some(t)) => match t.text().to_uppercase().as_str() {
                    "FILLER" => listed += 1,
                    // What is after this is the number of occurrences.
                    "TABLE" => clause = None,
                    // The lexer splits SUB-QUEUE-1 before its number.
                    "SUB-QUEUE-" => clause = Some(0),
                    n @ ("1" | "2" | "3") if clause == Some(0) => clause = n.parse().ok(),
                    word => clause = fields.iter().position(|f| f.1 == word).or(clause),
                },
                _ => {}
            }
        }
        self.open.clear();
        let mut add = |name: Option<&Rc<Tree>>, parent: Option<ItemId>, level: u32, picture: Option<&str>, occurs: Option<u64>| {
            let item = DataItem {
                level,
                name: name.map(|n| name_of(n)),
                node: name.filter(|_| parent.is_some()).unwrap_or(&node).clone(),
                name_node: name.cloned(),
                parent,
                children: Vec::new(),
                section: Section::Communication,
                file: None,
                picture: picture.map(made_up),
                usage: Usage::Display,
                usage_bytes: None,
                sign: None,
                occurs: occurs.map(|n| Occurs { min: Some(n), max: Some(n), variable: false, unbounded: false }),
                redefines: None,
                renames: None,
                synchronized: false,
                synchronized_itself: false,
                utf32: false,
                national_group: false,
                bit_group: false,
                justified: false,
                blank_when_zero: false,
                global: false,
                external: false,
                value: None,
                value_clause: None,
                type_of: None,

                points_to: None,
                copy_of: None,
                keeps_constant: false,
                has_conditions: false,
                incomplete: false,
                lacks_clauses: false,
                after_gap: false,
                layout: None,
            };
            self.p.items.push(item);
            let id = self.p.items.len() - 1;
            if let Some(parent) = parent {
                self.p.items[parent].children.push(id);
                if let Some(n) = name {
                    self.p.define(&name_of(n), Definition::Item(id));
                }
            }
            id
        };
        let area = add(Some(name), None, 1, None, None);
        let mut group = (area, 2);
        for (i, (picture, clause)) in fields.iter().enumerate() {
            if let Some(n) = table.filter(|_| *clause == "ERROR") {
                group = (add(None, Some(area), 2, None, Some(n)), 3);
            }
            let mut all = names.iter().filter(|(f, _)| *f == i).map(|(_, n)| n);
            add(all.next(), Some(group.0), group.1, Some(picture), None);
        }
        for n in indexes {
            let name = name_of(&n);
            self.p.indexes.push(Index { name: name.clone(), name_node: n, item: group.0 });
            self.p.define(&name, Definition::Index(self.p.indexes.len() - 1));
        }
        self.last_communication = Some(area);
    }

    /// VARYING defines what it counts with. Other entries can have the same one.
    fn counters(&mut self, entry: &Rc<Tree>) {
        for n in entry.child_named("varyingClause").iter().flat_map(|v| v.children_named("dataName")) {
            if !self.p.names.contains_key(&name_of(&n)) {
                self.p.other(&n, "counter");
            }
        }
    }

    /// What is missing here may belong to the items which are still open.
    fn gap(&mut self, node: &Rc<Tree>) {
        self.p.gaps.push(node.clone());
        for &i in &self.open {
            self.p.items[i].incomplete = true;
        }
        self.after_gap = true;
    }

    /// A COPY behind the clauses of an entry which was not done. The entry itself was looked at before, so that what is
    /// wrong in it is certain. The copybook can have more clauses for its item, and more entries.
    fn gaps_of_entry(&mut self, entry: &Rc<Tree>) {
        let left = left_below(entry);
        if left.is_empty() {
            return;
        }
        for item in self.p.items.iter_mut().filter(|i| Rc::ptr_eq(&i.node, entry)) {
            (item.incomplete, item.lacks_clauses) = (true, true);
        }
        left.iter().for_each(|c| self.gap(c));
    }

    fn file_description(&mut self, node: &Rc<Tree>) {
        self.in_xd = node.is_node_named("xdFileDescriptionEntry");
        let Some(name) = first_below(node, "fileName") else { return };
        let f = self.p.file(&name);
        let file = &mut self.p.files[f];
        file.description = Some(node.clone());
        file.is_sort_file = node.is_node_named("sdFileDescriptionEntry");
        file.global = first_below(node, "globalClause").is_some();
        self.file = Some(f);
        self.open.clear();
        self.last = None;
    }

    fn constant(&mut self, node: &Rc<Tree>) {
        let Some(name_node) = node.child_named("entryName") else { return };
        let name = name_of(&name_node);
        let in_normal_order = self.p.normal_order.contains(&(Rc::as_ptr(node) as usize));
        let value = ["constantValueClause", "literal", "identifier"].iter().find_map(|n| node.child_named(n));
        let value = match value {
            Some(v) if v.is_node_named("constantValueClause") => {
                let earlier = |n: &str| self.p.constants.iter().rev().find(|c| c.name == n).map(|c| c.value.clone()).or_else(|| self.constant_of_level_78_around(n));
                // Those with items are worked out once these are laid out, or, for Micro Focus, where a PICTURE
                // uses them (`with_lengths_of_items`).
                let compiled = crate::constant_expressions::date_compiled(&self.p.settings);
                let operators = crate::constant_expressions::Operators::of(&self.p.settings, in_normal_order);
                match crate::constant_expressions::value(&v, operators, compiled, &earlier, &|_| None, &|_| None) {
                    Some(n) => n.to_string(),
                    None => constant_value(&v),
                }
            }
            Some(v) => text_of(&first_below(&v, "literal").unwrap_or(v)),
            None => String::new(),
        };
        self.p.constants.push(Constant {
            name: name.clone(),
            node: node.clone(),
            name_node,
            global: node.has_child("globalClause"),
            value,
            by_directive: false,
            unknown: None,
            in_normal_order,
        });
        self.p.define(&name, Definition::Constant(self.p.constants.len() - 1));
    }

    /// [MF] The constants in the PICTURE `picture` (`X(L)`) with `LENGTH OF` or `SIZE OF` an item, "the size of the
    /// storage allocated for" it (HRLHLHPDF40R), which are otherwise worked out only once the program is read and its
    /// items are laid out: they are worked out here, where the picture needs them. The items so far are laid out as
    /// they will be (a record is laid out the same whatever comes after it), and the layouts and their problems are
    /// taken away again, as [`crate::layout::compute`] does it all at the end. Not with a group which is not complete
    /// yet (in `open`), nor for other dialects.
    fn with_lengths_of_items(&mut self, picture: &str) {
        if !self.p.settings.rules.dialect().level_78_lengths_and_dates || self.p.settings.acu {
            return;
        }
        let names_items = |c: &Constant| {
            let words = c.node.child_named("constantValueClause").map(|v| v.program_text().to_uppercase()).unwrap_or_default();
            c.value.parse::<i64>().is_err() && words.split_whitespace().any(|w| w == "LENGTH" || w == "SIZE")
        };
        let pending: Vec<usize> = picture
            .split('(')
            .skip(1)
            .filter_map(|rest| rest.split_once(')'))
            .filter_map(|(name, _)| self.p.constants.iter().rposition(|c| c.name == name.trim().to_uppercase()))
            .filter(|&i| names_items(&self.p.constants[i]))
            .collect();
        if pending.is_empty() {
            return;
        }
        let issues = self.p.issues.len();
        let rules = self.p.settings.rules.clone();
        crate::layout::compute(self.p, &rules);
        let compiled = crate::constant_expressions::date_compiled(&self.p.settings);
        let mut values = Vec::new();
        for i in pending {
            let p = &*self.p;
            let Some(clause) = p.constants[i].node.child_named("constantValueClause") else { continue };
            let earlier = |n: &str| p.constants[..i].iter().rev().find(|c| c.name == n).map(|c| c.value.clone()).or_else(|| self.constant_of_level_78_around(n));
            let length = |n: &str| crate::constant_expressions::item_length(p, n, &self.open);
            let operators = crate::constant_expressions::Operators::of(&p.settings, p.constants[i].in_normal_order);
            if let Some(v) = crate::constant_expressions::value(&clause, operators, compiled, &earlier, &length, &|_| None) {
                values.push((i, v));
            }
        }
        for item in &mut self.p.items {
            item.layout = None;
        }
        self.p.issues.truncate(issues);
        for (i, v) in values {
            self.p.constants[i].value = v.to_string();
        }
    }

    /// How sure we are that something missing before this point is an error.
    fn certainty(&self) -> Certainty {
        if self.p.gaps.is_empty() { Certainty::Sure } else { Certainty::Unsure }
    }

    /// Whether TYPEDEF and USAGE with the name of a type are as the manual of Micro Focus has
    /// them, which is not as GnuCOBOL has them: see docs/dialects/typedef.md.
    fn micro_focus_types(&self) -> bool {
        self.rules.micro_focus_types == Some(true)
    }

    /// What the manual of Micro Focus says of an entry with TYPEDEF (HRLHLHPDF40P of Visual COBOL
    /// 11.0, 8.1.1.22 of Object COBOL 4.1).
    fn typedef_of_micro_focus(&mut self, node: &Rc<Tree>, level: u32, name_node: Option<&Rc<Tree>>) {
        if !node.has_child("typedefClause") {
            return;
        }
        // Level 01, and also 77: the syntax rule of HRLHLHPDF40P says 01 only, but the example of call
        // prototypes declares the C base types as "Level 77's that map all the basic C data types to COBOL
        // typedefs" (HRLHLHEXAM02, HRLHLHEXAM01, lhexam02), h2cpy writes them so (prh2cp), and no COBCH
        // message ties TYPEDEF to a level (docs/evidence/README.md#mf-typedef-level-77, T0549, T0550).
        if level != 1 && level != 77 {
            self.p.issue(Certainty::Sure, ids::TYPES_TYPEDEF_LEVEL, node, format!("TYPEDEF is only for an item of level 01 or 77, not of level {level:02}"));
        }
        if name_node.is_none() {
            self.p.issue(Certainty::Sure, ids::TYPES_TYPEDEF_FILLER, node, "TYPEDEF needs a name, so it cannot be FILLER".into());
        }
        const BESIDE: [(&str, &str); 5] = [
            ("dynamicLengthClause", "DYNAMIC LENGTH"),
            ("externalClause", "EXTERNAL"),
            ("globalClause", "GLOBAL"),
            ("occursClause", "OCCURS"),
            ("redefinesClause", "REDEFINES"),
        ];
        for (clause, name) in BESIDE {
            if let Some(c) = node.child_named(clause) {
                self.p.issue(Certainty::Sure, ids::TYPES_BESIDE_TYPEDEF, &c, format!("{name} cannot be given beside TYPEDEF"));
            }
        }
    }

    /// "XD 段落では次のものはサポートされません": TYPEDEF, IS EXTERNAL, IS THREAD-LOCAL, VALUE and
    /// ANY LENGTH (BKDIDIXMLES004 of Visual COBOL and Enterprise Developer 3.0 to 11.0).
    fn xd_entry(&mut self, node: &Rc<Tree>) {
        let clauses = [("typedefClause", "TYPEDEF"), ("externalClause", "EXTERNAL"), ("threadLocalClause", "THREAD-LOCAL"), ("valueClause", "VALUE"), ("anyLengthClause", "ANY LENGTH")];
        for (clause, word) in clauses {
            if let Some(c) = node.child_named(clause) {
                self.p.issue(Certainty::Sure, ids::DATA_XD, &c, format!("{word} is not for an item of an XD (BKDIDIXMLES004)"));
            }
        }
    }

    fn entry(&mut self, node: &Rc<Tree>) {
        if self.in_xd {
            self.xd_entry(node);
        }
        let Some(level) = node.child_named("levelNumber").and_then(|n| text_of(&n).parse::<u32>().ok()) else {
            self.gap(node);
            return;
        };
        let name_node = node.child_named("entryName").filter(|n| name_of(n) != "FILLER");
        if self.micro_focus_types() {
            self.typedef_of_micro_focus(node, level, name_node.as_ref());
        }
        if level == 88 {
            return self.condition(node, name_node);
        }

        // Find what it is a part of.
        let parent = match level {
            1 | 77 => {
                self.open.clear();
                None
            }
            66 => self.open.first().copied(),
            _ => {
                while self.open.last().is_some_and(|&i| self.p.items[i].level >= level) {
                    self.open.pop();
                }
                self.open.last().copied()
            }
        };
        if parent.is_none() && !matches!(level, 1 | 77) {
            // Happens after a COPY, or when a copybook is analysed by itself.
            let certainty = self.certainty();
            self.p.issue(certainty, ids::DATA_NO_LEVEL_01, node, format!("level {level:02} item without a level 01 item"));
            if level == 66 {
                return;
            }
        }

        // Micro Focus: no subordinate item, 66 and 88 included, after an item with USAGE and the
        // name of a type (HRLHLHPDF40Q).
        let is_mf = self.micro_focus_types();
        if let Some(typed) = parent.filter(|&p| (level != 66 || is_mf) && self.p.items[p].type_of.is_some()) {
            let p = &self.p.items[typed];
            // Only the first one.
            if p.children.iter().all(|&c| self.p.items[c].copy_of.is_some()) {
                let name = name_node.as_ref().map_or("FILLER".into(), |n| name_of(n));
                let text = format!("{name} cannot be in {}, which gets all that is in it by {}", name_of_item(p), typed_by(&p.node));
                self.refused_in_types(node, text);
            }
        }
        let id = self.p.items.len();
        let item = self.item(node, level, name_node, parent);
        let name = item.name.clone();
        self.p.items.push(item);
        // Micro Focus: VALUE is not for the items in a type, 88 aside (HRLHLHPDF40P).
        if is_mf && self.p.is_in_type(id) && node.has_child("valueClause") {
            let name = name_of_item(&self.p.items[id]);
            self.p.issue(Certainty::Sure, ids::TYPES_VALUE_IN_TYPE, node, format!("VALUE cannot be given in {name}, which is in a type"));
        }
        if let Some(name) = &name {
            self.p.define(name, Definition::Item(id));
        }
        for n in all_below(node, "indexedBy").iter().flat_map(|n| all_below(n, "indexName")) {
            let name = name_of(&n);
            self.p.indexes.push(Index { name: name.clone(), name_node: n, item: id });
            self.p.define(&name, Definition::Index(self.p.indexes.len() - 1));
        }

        if level == 66 {
            self.p.items[id].renames = self.renames(node, id);
            return;
        }
        match parent {
            Some(parent) => self.p.items[parent].children.push(id),
            None if self.section == Section::Communication => {
                if self.last_communication.is_none() {
                    let certainty = self.certainty();
                    self.p.issue(certainty, ids::DATA_NO_CD, node, "there is no CD before this record".into());
                }
                self.p.items[id].redefines = self.last_communication;
            }
            None => {
                if let Some(f) = self.file {
                    self.p.files[f].records.push(id);
                }
            }
        }
        if let Some(clause) = node.child_named("redefinesClause") {
            self.redefines(&clause, id);
        }
        self.counters(node);
        self.varying(node, id);
        self.sql_type(node, id);
        self.typed(node, id);
        self.open.push(id);
        self.last = Some(id);
    }

    /// TYPE, USAGE with the name of a type, and SAME AS: the item gets what the
    /// other one has, and copies of all in it.
    fn typed(&mut self, node: &Rc<Tree>, id: ItemId) {
        let type_name = node.child_named("typeNameTypeClause").and_then(|c| c.child_named("typeName"));
        let clause = node.child_named("usageClause");
        let is_pointer = clause.as_ref().is_some_and(|c| text_of(c).split_whitespace().any(|w| w.eq_ignore_ascii_case("POINTER")));
        if let Some(n) = clause.as_ref().filter(|_| is_pointer).and_then(|c| first_below(c, "typedefName")) {
            self.points_to(&n, id);
        }
        let usage = || first_below(&clause.clone().filter(|_| !is_pointer)?, "typedefName");
        let same = node.child_named("sameAsClause");
        let same = || same.as_ref().and_then(|c| c.child_named("dataName"));
        let mut qualifiers = Vec::new();
        let is_mf = self.micro_focus_types();
        let is_type_clause = type_name.is_some();
        let (name_node, found) = if let Some(n) = type_name.or_else(usage) {
            let found = if is_mf { self.type_of_micro_focus(&n, is_type_clause, id) } else { self.type_called(&name_of(&n), id) };
            (n, found)
        } else if let Some(n) = same() {
            let clause = node.child_named("sameAsClause").and_then(|c| c.child_named("qualifier"));
            qualifiers = clause.map(|q| q.children_named("dataName").to_vec()).unwrap_or_default();
            let found = self.item_called(&name_of(&n), &qualifiers.iter().map(|q| name_of(q)).collect::<Vec<_>>(), id);
            (n, found)
        } else {
            return;
        };
        let Some((program, source)) = found else { return };
        // Micro Focus: it is an error if there is an explicit USAGE clause at a higher level in
        // the same hierarchy (HRLHLHPDF40Q).
        if is_mf {
            let mut up = self.p.items[id].parent;
            while let Some(p) = up {
                if self.p.items[p].node.has_child("usageClause") {
                    let (name, above) = (name_of_item(&self.p.items[id]), name_of_item(&self.p.items[p]));
                    self.p.issue(Certainty::Sure, ids::TYPES_USAGE_ABOVE, node, format!("{} cannot be given in {name}, as {above} has a USAGE clause", typed_by(node)));
                    break;
                }
                up = self.p.items[p].parent;
            }
        }
        const OWN: [&str; 6] = ["pictureClause", "usageClause", "signClause", "synchronizedClause", "justifiedClause", "blankWhenZeroClause"];
        for c in node.children().iter().filter(|c| OWN.iter().any(|o| c.is_node_named(o)) && first_below(c, "typedefName").is_none()) {
            self.refused_in_types(c, format!("{} cannot be given beside {}", text_of(c), typed_by(node)));
        }
        let inherited = if program == self.before.len() { &*self.p } else { &self.before[program] }.items[source].value_clause.is_some();
        // Micro Focus: VALUE cannot be given beside USAGE with the name of a type.
        if let Some(value) = node.child_named("valueClause").filter(|_| inherited || is_mf) {
            let text = if inherited {
                format!("{} already has a VALUE by {}", name_of_item(&self.p.items[id]), typed_by(node))
            } else {
                format!("VALUE cannot be given beside {}", typed_by(node))
            };
            self.refused_in_types(&value, text);
        }
        // What the qualifiers of SAME AS stand for, from the inside out, among the items and files
        // of the program of what it names. That is this one, as SAME AS names an item of this
        // program (`item_called`); the type of USAGE, which has no qualifiers, may be of one around.
        let typed = if program == self.before.len() { &*self.p } else { &self.before[program] };
        let (of, files): (Vec<(Option<String>, Option<ItemId>)>, Vec<String>) = match qualifiers.is_empty() {
            true => (Vec::new(), Vec::new()),
            false => (typed.items.iter().map(|x| (x.name.clone(), x.parent)).collect(), typed.files.iter().map(|f| f.name.clone()).collect()),
        };
        let mut around = of.get(source).and_then(|s| s.1);
        for q in &qualifiers {
            let name = name_of(q);
            while around.is_some_and(|i| of[i].0.as_ref() != Some(&name)) {
                around = around.and_then(|i| of[i].1);
            }
            let file = || files.iter().position(|f| *f == name).map(Definition::File);
            if let Some(definition) = around.map(Definition::Item).or_else(file) {
                let outcome = Outcome::Resolved(Target { program, definition });
                self.p.references.push(Reference { name, qualifiers: Vec::new(), node: q.clone(), outcome });
            }
            around = around.and_then(|i| of[i].1);
        }
        let outcome = Outcome::Resolved(Target { program, definition: Definition::Item(source) });
        let name = name_of(&name_node);
        let qualifiers = qualifiers.iter().map(|q| name_of(q)).collect();
        self.p.references.push(Reference { name, qualifiers, node: name_node, outcome });
        self.copy(program, source, id);
    }

    /// [MF] USAGE POINTER [TO] typedef-name-1: "When specifying typedef-name-1 for a pointer, it is
    /// considered to be typed" (USAGE, orn0QZ4XgkL2ETAB_kfGIw of Visual COBOL 10.0). The pointer
    /// gets no items of the TYPEDEF, which is what is at its address.
    fn points_to(&mut self, name_node: &Rc<Tree>, id: ItemId) {
        let found = if self.micro_focus_types() { self.type_of_micro_focus(name_node, false, id) } else { self.type_called(&name_of(name_node), id) };
        let name = name_of(name_node);
        let Some((program, source)) = found else {
            self.p.issue(Certainty::Sure, ids::DEREFERENCE_POINTER_TYPEDEF, name_node, format!("there is no TYPEDEF {name} before this, for the pointer to point to"));
            return;
        };
        self.p.items[id].points_to = Some((program, source));
        let outcome = Outcome::Resolved(Target { program, definition: Definition::Item(source) });
        self.p.references.push(Reference { name, qualifiers: Vec::new(), node: name_node.clone(), outcome });
    }

    /// The type which USAGE names, as the manual of Micro Focus has it: previously defined in the
    /// same source file (HRLHLHPDF40Q of Visual COBOL 11.0, 8.1.1.23 of Object COBOL 4.1). TYPE
    /// is for a type of .NET or JVM in managed COBOL, which is not a TYPEDEF.
    ///
    /// Typedef-names are data-names, unique within a program but excluding any contained program
    /// (2.2.4 of lrclan of Object COBOL 4.1), so a program, as a method, can have a type of the same
    /// name as one of the program which contains it: its own is meant, as with other names, then that
    /// of the nearest program around it (guibase.cbl of Personal COBOL 1.1 copies `c2.cpy` with its
    /// typedefs into the class and into two of its methods). Among the other programs before it the
    /// name must be one.
    fn type_of_micro_focus(&mut self, name_node: &Rc<Tree>, is_type_clause: bool, id: ItemId) -> Option<(ProgramId, ItemId)> {
        let name = name_of(name_node);
        let is_type = |x: &DataItem| x.is_type() && x.name.as_deref() == Some(name.as_str());
        let of = |program: ProgramId| -> Vec<(ProgramId, ItemId)> {
            let items = if program == self.before.len() { &self.p.items[..id] } else { &self.before[program].items[..] };
            items.iter().enumerate().filter(|(_, x)| is_type(x)).map(|(i, _)| (program, i)).collect()
        };
        let mut around = vec![self.before.len()];
        let mut parent = self.p.parent;
        while let Some(p) = parent {
            around.push(p);
            parent = self.before[p].parent;
        }
        let rest = (0..self.before.len()).filter(|p| !around.contains(p)).flat_map(&of).collect::<Vec<_>>();
        let found = around.iter().map(|&p| of(p)).find(|f| !f.is_empty()).unwrap_or(rest);
        let mut all = found.into_iter();
        let (Some(first), second) = (all.next(), all.next()) else { return None };
        if second.is_some() {
            self.p.issue(Certainty::Sure, ids::TYPES_SEVERAL, name_node, format!("there are several types {name} before this"));
            return None;
        }
        if is_type_clause {
            self.p.issue(
                Certainty::Sure,
                ids::TYPES_TYPE_CLAUSE,
                name_node,
                format!("not supported: TYPE {name}, as Micro Focus has USAGE {name} for a type of TYPEDEF, and TYPE for a type of .NET or JVM in managed COBOL"),
            );
            return None;
        }
        Some(first)
    }

    fn refused_in_types(&mut self, node: &Rc<Tree>, text: String) {
        if self.micro_focus_types() {
            return self.p.issue(Certainty::Sure, ids::TYPES_REFUSED, node, text);
        }
        match self.rules.add_to_types {
            Some(true) => {}
            Some(false) => self.p.issue(Certainty::Sure, ids::TYPES_REFUSED, node, text),
            None => self.p.issue(Certainty::Unsure, ids::TYPES_REFUSED, node, format!("{text} (as far as GnuCOBOL is concerned)")),
        }
    }

    /// An earlier TYPEDEF, in this program or a global one around it.
    fn type_called(&self, name: &str, id: ItemId) -> Option<(ProgramId, ItemId)> {
        let is_type = |x: &DataItem| x.is_type() && x.name.as_deref() == Some(name);
        if let Some(i) = self.p.items[..id].iter().position(is_type) {
            return Some((self.before.len(), i));
        }
        let mut around = self.p.parent;
        while let Some(program) = around {
            let p = &self.before[program];
            if let Some(i) = p.items.iter().position(|x| is_type(x) && (x.global || p.is_object)) {
                return Some((program, i));
            }
            around = p.parent;
        }
        None
    }

    /// The only earlier item with this name which is already complete.
    fn item_called(&self, name: &str, qualifiers: &[String], id: ItemId) -> Option<(ProgramId, ItemId)> {
        let is_open = |i: ItemId| self.open.contains(&i) && self.p.items[id].parent.is_some();
        let mut found = (0..id).filter(|&i| {
            self.p.items[i].name.as_deref() == Some(name) && self.p.items[i].level != 66 && !self.p.is_in_type(i) && !is_open(i)
                && resolve::qualifies(&self.p.containers(i), qualifiers)
        });
        let one = found.next()?;
        found.next().is_none().then_some((self.before.len(), one))
    }

    fn copy(&mut self, program: ProgramId, source: ItemId, id: ItemId) {
        let of = if program == self.before.len() { &*self.p } else { &self.before[program] };
        let mut all = Vec::new();
        collect(of, source, &mut all);
        if of.items[source].parent.is_none() {
            all.extend((0..of.items.len()).filter(|&i| of.items[i].level == 66 && of.items[i].parent == Some(source)));
        }
        let first = self.p.items.len();
        let mut copies: HashMap<ItemId, ItemId> = all.iter().enumerate().map(|(n, &i)| (i, first + n)).collect();
        copies.insert(source, id);

        let from = of.items[source].clone();
        let base = |level: u32| if level == 77 { 1 } else { level };
        let to = &self.p.items[id];
        let (level, section, sign) = (base(to.level), self.section, from.sign.or(to.sign));
        let (synchronized, utf32) = (from.synchronized || to.synchronized, from.utf32 || to.utf32);
        let copied = |i: ItemId| DataItem {
            level: match of.items[i].level {
                66 => 66,
                l => (level + l.saturating_sub(base(from.level))).min(49),
            },
            parent: of.items[i].parent.map(|p| copies[&p]),
            children: of.items[i].children.iter().map(|c| copies[c]).collect(),
            section,
            file: None,
            redefines: of.items[i].redefines.map(|r| copies[&r]),
            renames: of.items[i].renames.map(|(a, b)| (copies[&a], copies[&b])),
            synchronized: of.items[i].synchronized || synchronized,
            utf32: of.items[i].utf32 || utf32,
            national_group: of.items[i].national_group,
            bit_group: of.items[i].bit_group,
            copy_of: Some(of.items[i].copy_of.unwrap_or((program, i))),
            ..of.items[i].clone()
        };
        let items: Vec<DataItem> = all.iter().map(|&i| copied(i)).collect();
        let conditions: Vec<Condition> =
            of.conditions.iter().filter_map(|c| Some(Condition { item: *copies.get(&c.item)?, ..c.clone() })).collect();
        let indexes: Vec<Index> =
            of.indexes.iter().filter_map(|x| Some(Index { item: *copies.get(&x.item)?, ..x.clone() })).collect();

        let to = &mut self.p.items[id];
        to.children = from.children.iter().map(|c| copies[c]).collect();
        to.type_of = Some((program, source));
        // The USAGE of a group around it does not count, and the SIGN only for
        // the item itself, not for what is in it.
        to.usage = from.usage;
        to.usage_bytes = from.usage_bytes;
        to.picture = to.picture.take().or(from.picture);
        to.occurs = to.occurs.or(from.occurs);
        if to.value_clause.is_none() {
            (to.value_clause, to.value) = (from.value_clause, from.value);
        }
        to.sign = sign;
        to.synchronized = synchronized;
        to.synchronized_itself |= from.synchronized_itself;
        to.utf32 = utf32;
        to.national_group = from.national_group;
        to.bit_group = from.bit_group;
        to.has_conditions |= from.has_conditions;
        to.justified |= from.justified;
        to.blank_when_zero |= from.blank_when_zero;
        // Not for SAME AS.
        to.external |= from.external && from.node.has_child("typedefClause");
        to.incomplete |= from.incomplete;
        to.lacks_clauses |= from.lacks_clauses;

        for item in items {
            if let Some(name) = item.name.clone() {
                self.p.define(&name, Definition::Item(self.p.items.len()));
            }
            self.p.items.push(item);
        }
        for c in conditions {
            self.p.define(&c.name, Definition::Condition(self.p.conditions.len()));
            self.p.conditions.push(c);
        }
        for x in indexes {
            self.p.define(&x.name, Definition::Index(self.p.indexes.len()));
            self.p.indexes.push(x);
        }
    }

    /// Pro*COBOL makes a group of `NAME PIC X(n) VARYING`: NAME-LEN, with
    /// the length of the string, and NAME-ARR, with its text.
    fn varying(&mut self, node: &Rc<Tree>, id: ItemId) {
        let Some(clause) = node.child_named("pictureClause").filter(|c| says(c, "VARYING")) else { return };
        let Some(picture) = self.p.items[id].picture.take() else { return };
        if picture.category != Category::Alphanumeric {
            let text = format!("VARYING needs a picture like X(10), not {}", picture.text);
            self.p.issue(Certainty::Unsure, ids::DATA_VARYING, &clause, text);
            return;
        }
        self.part(&clause, id, "LEN", made_up("S9(4)"), Usage::Binary);
        self.part(&clause, id, "ARR", picture, Usage::Display);
    }

    /// What the Db2 precompiler makes of `NAME USAGE IS SQL TYPE IS ...`, see
    /// "Declaring LOB host variables" in its Application Programming Guide.
    fn sql_type(&mut self, node: &Rc<Tree>, id: ItemId) {
        let Some(clause) = node.child_named("usageClause") else { return };
        let Some(sql) = first_below(&clause, "sqlType") else { return };
        let text = name_of(&sql).replace('(', " ( ").replace(')', " ) ");
        // SQL [TYPE] [IS]: the grammar lets TYPE be left out for the types of OpenESQL.
        let words: Vec<&str> = text.split_whitespace().filter(|w| !matches!(*w, "SQL" | "TYPE" | "IS")).collect();
        // An XML AS CLOB is kept like a CLOB.
        let words = words.strip_prefix(&["XML", "AS"]).unwrap_or(&words);
        let number = || made_up("S9(9)");
        // The precompilers of Micro Focus: OpenESQL, by the option or the directive SQL, and DB2 ECM or OpenESQL for a
        // program in its dialect whose precompiler is not given.
        let of_micro_focus = self.precompiler.open_esql || self.rules.dialect().open_esql_types;
        let of_open_esql = of_micro_focus && !self.precompiler.pro_cobol;
        let level_of_part = if matches!(self.p.items[id].level, 1 | 2 | 77) { 3 } else { 49 };
        match words {
            [name, ..] | [.., name] if name.ends_with("LOCATOR") => {
                self.p.items[id].picture = Some(number());
                self.p.items[id].usage = Usage::NativeBinary;
            }
            ["BLOB-FILE" | "CLOB-FILE" | "DBCLOB-FILE"] => {
                for suffix in ["NAME-LENGTH", "DATA-LENGTH", "FILE-OPTION"] {
                    self.part(&clause, id, suffix, number(), Usage::NativeBinary);
                }
                self.part(&clause, id, "NAME", made_up("X(255)"), Usage::Display);
            }
            [kind @ ("BLOB" | "CLOB" | "DBCLOB" | "BINARY"), "(", length @ .., ")"] if lob_length(length).is_some() => {
                let length = lob_length(length).unwrap_or_default();
                let bytes = made_up(&format!("X({length})"));
                match *kind {
                    "BINARY" => {
                        self.p.items[id].picture = Some(bytes);
                        self.p.items[id].usage = Usage::Display;
                        return;
                    }
                    "DBCLOB" => {
                        self.part(&clause, id, "LENGTH", number(), Usage::NativeBinary);
                        self.part(&clause, id, "DATA", made_up(&format!("G({length})")), Usage::Display1);
                    }
                    _ => {
                        self.part(&clause, id, "LENGTH", number(), Usage::NativeBinary);
                        self.part(&clause, id, "DATA", bytes, Usage::Display);
                    }
                }
            }
            // Neither is a type of Pro*COBOL, whose pseudotypes are SQL-CURSOR, SQL-BLOB and so on.
            ["VARBINARY" | "LONG-VARBINARY" | "ROWID", ..] if self.precompiler.pro_cobol => self.p.gaps.push(sql),
            // The precompiler of Db2 for z/OS makes `49 NAME-LEN PIC S9(4) USAGE BINARY` and `49 NAME-TEXT PIC X(n)`
            // of VARBINARY(n), n up to 32704 (Table 61, Examples of BINARY and VARBINARY variable declarations for
            // COBOL, p. 334 of the Application Programming and SQL Guide of Db2 12 for z/OS, SC27-8845-02).
            ["VARBINARY", "(", length, ")"] if !of_micro_focus && length.parse::<u32>().is_ok_and(|n| (1..=32704).contains(&n)) => {
                self.part_at(&clause, id, "LEN", made_up("S9(4)"), Usage::Binary, 49, None);
                self.part_at(&clause, id, "TEXT", made_up(&format!("X({length})")), Usage::Display, 49, None);
            }
            // OpenESQL (and DB2 ECM): VARBINARY(n) makes `49 NAME-LEN PIC S9(4) COMP-5`, `49 NAME-VAL PIC X(n)` and
            // `49 NAME-TEXT REDEFINES NAME-VAL PIC X(n)` (VARBINARY SQL 型, GUID-B5BE97B5 of Visual COBOL 11.0,
            // poo1742952542995 of 12.0); LONG-VARBINARY(n) `03 NAME-LEN PIC S9(9) COMP-5` and `03 NAME-VAL PIC X(n)`
            // (LONG-VARBINARY SQL 型, GUID-03F56450, pbd1742952543102 of 12.0), which is of OpenESQL only. The examples
            // are at level 01; under an item at level 03 or deeper the items of LONG-VARBINARY and ROWID are at level
            // 49, as a level number is higher than that of the group.
            [kind @ ("VARBINARY" | "LONG-VARBINARY"), "(", length, ")"] if of_micro_focus && length.parse::<u32>().is_ok_and(|n| n > 0) => {
                let bytes = made_up(&format!("X({length})"));
                if *kind == "VARBINARY" {
                    self.part_at(&clause, id, "LEN", made_up("S9(4)"), Usage::NativeBinary, 49, None);
                    let data = self.part_at(&clause, id, "VAL", bytes.clone(), Usage::Display, 49, None);
                    self.part_at(&clause, id, "TEXT", bytes, Usage::Display, 49, Some(data));
                } else {
                    self.part_at(&clause, id, "LEN", number(), Usage::NativeBinary, level_of_part, None);
                    self.part_at(&clause, id, "VAL", bytes, Usage::Display, level_of_part, None);
                }
            }
            // The types of OpenESQL of characters, dates and times (all "OpenESQL only" but TIMESTAMP, "OpenESQL and DB2 ECM
            // only"; Visual COBOL 12.0): CHAR szi1742952543271, CHAR-VARYING vae1742952543366, DATE igx1742952527848, TIME
            // wjt1742952527946, TIMESTAMP ymh1742952528027 and TIMESTAMP-OFFSET jvj1742952544020 are one item.
            [..] if of_open_esql && sql_picture(words).is_some() => {
                self.p.items[id].picture = sql_picture(words);
                self.p.items[id].usage = Usage::Display;
            }
            // LONG-VARCHAR(n) makes `03 NAME-LEN PIC S9(9) COMP-5` and `03 NAME-VAL PIC X(n)` (nlr1742952543465).
            ["LONG-VARCHAR", "(", length, ")"] if of_open_esql && length.parse::<u32>().is_ok_and(|n| n > 0) => {
                self.part_at(&clause, id, "LEN", number(), Usage::NativeBinary, level_of_part, None);
                self.part_at(&clause, id, "VAL", made_up(&format!("X({length})")), Usage::Display, level_of_part, None);
            }
            // The records are groups of COMP-5 items: DATE-RECORD ick1742952543825, TIME-RECORD guj1742952543923,
            // TIMESTAMP-RECORD rkz1742952528124 and TIMESTAMP-OFFSET-RECORD iht1742952544101.
            [kind @ ("DATE-RECORD" | "TIME-RECORD" | "TIMESTAMP-RECORD" | "TIMESTAMP-OFFSET-RECORD")] if of_open_esql => {
                let date = [("YEAR", "S9(4)"), ("MONTH", "9(4)"), ("DAY", "9(4)")];
                let time = [("HOUR", "9(4)"), ("MIN", "9(4)"), ("SEC", "9(4)")];
                let mut parts = Vec::new();
                if *kind != "TIME-RECORD" {
                    parts.extend(date);
                }
                if *kind != "DATE-RECORD" {
                    parts.extend(time);
                }
                if kind.starts_with("TIMESTAMP") {
                    parts.push(("FRAC", "9(9)"));
                }
                if *kind == "TIMESTAMP-OFFSET-RECORD" {
                    parts.extend([("TZ-HOUR", "S9(4)"), ("TZ-MIN", "S9(4)")]);
                }
                for (suffix, picture) in parts {
                    self.part_at(&clause, id, suffix, made_up(picture), Usage::NativeBinary, level_of_part, None);
                }
            }
            // DB2 ECM makes `03 NAME-LEN PIC S9(4) COMP` and `03 NAME-TEXT PIC X(40)` of it; it is "Valid for DB2 ECM
            // but only for DB2 for z/OS servers" (ROWID SQL Type, rno1742952542912, and ROWID Data Type,
            // eqd1742952542107, of Visual COBOL 12.0; GUID-7364F441 and GUID-5960475D of 8.0).
            ["ROWID"] if of_micro_focus => {
                self.part_at(&clause, id, "LEN", made_up("S9(4)"), Usage::Binary, level_of_part, None);
                self.part_at(&clause, id, "TEXT", made_up("X(40)"), Usage::Display, level_of_part, None);
                if self.precompiler.open_esql {
                    let text = "not supported: SQL TYPE IS ROWID with OpenESQL, as it is valid for DB2 ECM only, with servers of DB2 for z/OS (rno1742952542912, eqd1742952542107 of Visual COBOL 12.0)";
                    self.p.refused.push((sql, text.to_string()));
                }
            }
            // ROWID of another precompiler: it makes items whose names we do not know.
            _ => self.p.gaps.push(sql),
        }
    }

    /// Adds an item which a precompiler makes out of the clause of another one.
    fn part(&mut self, clause: &Rc<Tree>, id: ItemId, suffix: &str, picture: Picture, usage: Usage) {
        let level = if self.p.items[id].level < 5 || self.p.items[id].level == 77 { 5 } else { 49 };
        self.part_at(clause, id, suffix, picture, usage, level, None);
    }

    /// As [`Self::part`], at `level`, and redefining `redefines` if it is given; the item made.
    #[allow(clippy::too_many_arguments)]
    fn part_at(&mut self, clause: &Rc<Tree>, id: ItemId, suffix: &str, picture: Picture, usage: Usage, level: u32, redefines: Option<ItemId>) -> ItemId {
        let of = &self.p.items[id];
        let item = DataItem {
            level,
            name: of.name.as_ref().map(|n| format!("{n}-{suffix}")),
            // Not the entry: that is the group's.
            node: clause.clone(),
            name_node: of.name_node.clone(),
            parent: Some(id),
            children: Vec::new(),
            section: of.section,
            file: None,
            picture: Some(picture),
            usage,
            usage_bytes: None,
            sign: None,
            occurs: None,
            redefines,
            renames: None,
            synchronized: false,
            synchronized_itself: false,
            utf32: false,
            national_group: false,
            bit_group: false,
            justified: false,
            blank_when_zero: false,
            global: of.global,
            external: of.external,
            value: None,
            value_clause: None,
            type_of: None,

            points_to: None,
            copy_of: None,
            keeps_constant: false,
            has_conditions: false,
            incomplete: false,
            lacks_clauses: false,
            after_gap: false,
            layout: None,
        };
        let child = self.p.items.len();
        if let Some(name) = item.name.clone() {
            self.p.define(&name, Definition::Item(child));
        }
        self.p.items.push(item);
        self.p.items[id].children.push(child);
        child
    }

    /// Why VALUE of a data item cannot have several literals, FROM or REPEATED, which only BS2000 COBOL has: the page of the dialect
    /// with the format, which has one literal. GnuCOBOL takes such a list after VALUES ARE for a table (measured with cobc 3.2), and
    /// the values are not set here.
    fn several_values(&self, name: String) -> String {
        match self.p.settings.rules.page_of_one_value() {
            Some(page) => format!("the VALUE of {name} has more than the one literal which that of a data item can have ({page})"),
            None => format!("not supported: the VALUE of {name} with several literals, FROM or REPEATED"),
        }
    }

    fn item(&mut self, node: &Rc<Tree>, level: u32, name_node: Option<Rc<Tree>>, parent: Option<ItemId>) -> DataItem {
        let clause = |n: &str| node.child_named(n);
        let mut picture = None;
        if let Some(s) = clause("pictureClause").and_then(|c| first_below(&c, "pictureString")) {
            self.with_lengths_of_items(&text_of(&s));
            let text = crate::picture::string_of(&s, &self.p.pictures, &|n| self.number(n));
            match Picture::parse(&self.with_constants(&text), &self.p.pictures) {
                Ok(pic) => picture = Some(pic),
                Err(e) => {
                    // The refusal of a point which no manual settles is an error, as `run` refuses the program for it.
                    let is_point = cobaltite_rules::unspecified::registry().named_in(&e).is_some();
                    self.p.issue(if is_point { Certainty::Sure } else { Certainty::Unsure }, ids::DATA_PICTURE, &s, e);
                }
            }
        }
        // [MF] "The USAGE IS FLOAT-SHORT clause is equivalent to specifying USAGE IS COMPUTATIONAL-1", and FLOAT-LONG to
        // COMPUTATIONAL-2 (HRLHLHPDF40Q).
        let has_other_names = self.micro_focus_types();
        let usage_name = |operand: &Rc<Tree>| match name_of(operand) {
            u if has_other_names && u == "FLOAT-SHORT" => "COMP-1".to_string(),
            u if has_other_names && u == "FLOAT-LONG" => "COMP-2".to_string(),
            u => u,
        };
        let operand = clause("usageClause").and_then(|c| first_below(&c, "usageOperand")).map(|u| usage_name(&u));
        let (mut own_usage, mut own_bytes) = operand.as_deref().map_or((None, None), |text| {
            let (usage, bytes) = self.usage_and_bytes(text);
            (Some(usage), bytes)
        });
        // COMP1"BINARY": neither cobc 3.2 nor Micro Focus looks at the picture. An item without a USAGE has that of the
        // nearest group with one (RM/COBOL Language Reference 12, p. 141), so COMP-1 of a group is the same for the
        // items in it, which cobc 3.2 has too with -std=acu and -std=rm.
        let of_group = std::iter::successors(parent, |&i| self.p.items[i].parent)
            .find_map(|i| self.p.items[i].node.child_named("usageClause"))
            .filter(|_| operand.is_none())
            .and_then(|c| first_below(&c, "usageOperand"))
            .map(|u| usage_name(&u));
        let is_comp_1 = matches!(operand.as_deref().or(of_group.as_deref()), Some("COMP-1" | "COMPUTATIONAL-1"));
        match self.p.settings.rules.storage.comp_1 {
            Some(cobaltite_rules::Comp1::BinaryShort) if is_comp_1 => {
                // cobc 3.2 takes the picture of an item which is COMP-1 itself, but not of one in a COMP-1 group (measured with
                // -std=default, acu, acu-strict, rm, rm-strict and mf).
                if let Some(c) = clause("pictureClause").filter(|_| operand.is_none()) {
                    let name = name_node.as_ref().map_or_else(|| "FILLER".to_string(), |n| text_of(n));
                    self.p.issue(Certainty::Sure, ids::DATA_PICTURE, &c, format!("{name} cannot have a PICTURE clause, as its group is COMP-1 (cobc 3.2, measured)"));
                }
                own_usage = Some(Usage::Other("BINARY-SHORT SIGNED".into()));
                picture = None;
            }
            Some(cobaltite_rules::Comp1::Comp4Digits) if is_comp_1 => {
                own_usage = Some(Usage::Binary);
                picture = Some(made_up("S9(4)"));
            }
            // RM/COBOL: as COMP-4 of two bytes, signed with or without S (User's Guide 12, pp. 168, 463).
            Some(cobaltite_rules::Comp1::TwoByteBinary) if is_comp_1 => {
                (own_usage, own_bytes) = (Some(Usage::Binary), Some(2));
                if let Some(p) = picture.as_mut() {
                    p.signed = true;
                }
            }
            _ => {}
        }
        // RM/COBOL: a digit in each byte, and a byte for the sign (User's Guide 12, pp. 461-462).
        let is_comp = matches!(operand.as_deref(), Some("COMP" | "COMPUTATIONAL"));
        if is_comp && self.p.settings.rules.storage.comp == Some(cobaltite_rules::Comp::Decimal) {
            own_usage = Some(Usage::Decimal);
        }
        // COMP"UNPACKED" of Micro Focus: the same bytes, as RM/COBOL 12 has them (zms1742952256573, ldo1742952238637).
        if is_comp && self.p.settings.rules.storage.comp == Some(cobaltite_rules::Comp::Unpacked) {
            own_usage = Some(Usage::Unpacked);
        }
        // COMP"DISPLAY" of Micro Focus: COMP is the display representation of the number (HRCDRHCDIR1Z).
        if is_comp && self.p.settings.rules.storage.comp == Some(cobaltite_rules::Comp::Display) {
            own_usage = Some(Usage::Display);
        }
        // COMP"PACKED" of Micro Focus: packed decimal, with a sign nibble after the digits if the item is signed,
        // which is COMP-3; an unsigned one has none, the form of COMP-6, which is not done for COMP
        // (HRCDRHCDIR1Z).
        if is_comp && self.p.settings.rules.storage.comp == Some(cobaltite_rules::Comp::Packed) {
            match picture.as_ref().map(|p| p.signed) {
                Some(true) => own_usage = Some(Usage::Packed),
                signed => {
                    if let Some(c) = clause("usageClause") {
                        let what = if signed.is_some() { "an unsigned COMP item" } else { "USAGE COMP of a group" };
                        self.p.refused.push((c, format!(
                            "not supported: {what} with COMP\"PACKED\": an unsigned packed item has no sign nibble, the form of \
                             COMP-6, which is not done for COMP here (HRCDRHCDIR1Z)"
                        )));
                    }
                }
            }
        }
        // NOPRESERVECASE of Micro Focus: the external name of a PROPERTY without AS is then upper case (HRCDRHCDIRC9),
        // which the names of properties here do not follow. With AS its literal is the external name, as written: the page
        // names only "the name of a PROPERTY specified without an AS clause".
        if !self.p.settings_at(node).preserves_case {
            if let Some(c) = clause("propertyClause").filter(|c| !c.children().iter().any(|t| t.is_node_named("literal"))) {
                self.p.refused.push((c, "not supported: PROPERTY with NOPRESERVECASE, as the external name of the property, \
                    which is then upper case, is not made so here (HRCDRHCDIRC9)".to_string()));
            }
        }
        // COMP2"DECIMAL" (GUID-01D331BD): a digit in each byte, as ACUCOBOL-GT has it.
        let is_comp_2 = matches!(operand.as_deref(), Some("COMP-2" | "COMPUTATIONAL-2"));
        if is_comp_2 && self.p.settings.rules.storage.comp_2 == Some(cobaltite_rules::Comp2::Decimal) {
            own_usage = Some(Usage::Decimal);
        }
        // MS: COMP is DISPLAY, and COMP-0 of a number with a picture no larger than S9(4) is
        // PIC S9(4) COMP, of a larger one DISPLAY with its picture (HRLHLHDMSO01U906 of Visual
        // COBOL 3.0 to 11.0; lhdmso01 of Net Express 5.0). Decimals are not told, so COMP-0
        // stays unknown with them. Five digits are refused below level 19: for level 12 the
        // English pages (lhdmso01 of Net Express 5.0 and Server Express 4.0 SP2) say S9(4), but
        // the Japanese Additional Topics of Server Express 4.0 SP2 (atamso) S9(5), as does its
        // message 1213 (emsynt); of levels 13 to 18 and below 12 no page is here.
        if self.p.settings.ms {
            let number = picture.as_ref().filter(|p| p.category == Category::Numeric && p.scale == 0);
            let level = self.p.settings.rules.level_of_micro_focus();
            match (operand.as_deref(), number.map(|p| p.digits)) {
                (Some("COMP" | "COMPUTATIONAL"), _) => own_usage = Some(Usage::Display),
                (Some("COMP-0" | "COMPUTATIONAL-0"), Some(digits)) if digits <= 4 => {
                    own_usage = Some(Usage::Binary);
                    picture = Some(made_up("S9(4)"));
                }
                (Some("COMP-0" | "COMPUTATIONAL-0"), Some(digits @ 5)) if digits > self.p.settings.rules.dialect().ms_comp_0_digits => {
                    if let Some(c) = clause("usageClause") {
                        self.p.refused.push((c, format!(
                            "not supported: COMP-0 of five digits with MS at level {}, as the books of level 12 do not agree on it: \
                             the English pages (lhdmso01 of Net Express 5.0 and Server Express 4.0 SP2) make it DISPLAY, the Japanese \
                             Additional Topics of Server Express 4.0 SP2 (atamso, and its message 1213) PIC S9(4) COMP; of the other \
                             levels below 19 no such page is here",
                            level.unwrap_or_default()
                        )));
                    }
                }
                (Some("COMP-0" | "COMPUTATIONAL-0"), Some(_)) => own_usage = Some(Usage::Display),
                _ => {}
            }
        }
        let inherited = parent.map(|i| (self.p.items[i].usage.clone(), self.p.items[i].usage_bytes)).filter(|(u, _)| *u != Usage::Display);
        // [MF] An item without a USAGE in a group with one of a number "may be declared with a PICTURE character-string that
        // describes an alphabetic, alphanumeric, alphanumeric-edited or numeric-edited data item" (HRLHLHPDF40Q), which is
        // DISPLAY then. For COMP-5 the same page takes an alphanumeric item of 1 to 8 bytes as a number: that stays.
        let takes_texts = self.p.settings.rules.texts_in_binary_groups == Some(true) && !self.p.settings.acu;
        let category = picture.as_ref().map(|p| p.category);
        let is_no_number = matches!(category, Some(Category::Alphabetic | Category::Alphanumeric | Category::AlphanumericEdited | Category::NumericEdited));
        let inherited = inherited.filter(|(u, _)| match u {
            Usage::Binary | Usage::Packed => !(takes_texts && is_no_number),
            Usage::NativeBinary => !(takes_texts && is_no_number && category != Some(Category::Alphanumeric)),
            _ => true,
        });
        // The number of bytes of the group is for its binary items which do not give one (HRLHLHPDF40Q). In RM/COBOL and with
        // DIALECT"RM" it is for those without a USAGE clause alone, which have it from `inherited` (RM/COBOL Language Reference 12,
        // p. 141; HRLHLHDRMF01U909). Without the rule such an item has no known length (`lacks_bytes_of_group` in layout.rs).
        let goes_to_all = self.p.settings.rules.storage.group_binary_bytes == Some(cobaltite_rules::GroupBytes::BinaryItems);
        if goes_to_all && matches!(own_usage, Some(Usage::Binary | Usage::NativeBinary)) {
            own_bytes = own_bytes.or(inherited.as_ref().and_then(|(_, bytes)| *bytes));
        }
        let national_group = match clause("groupUsageClause") {
            Some(c) => name_of(&c).ends_with("NATIONAL"),
            None => parent.is_some_and(|i| self.p.items[i].national_group),
        };
        // [MF] "USAGE BIT is implied for the subject of the entry", and the groups in it are bit groups (HRLHLHPDF40V).
        let bit_group = match clause("groupUsageClause") {
            Some(c) => name_of(&c).ends_with("BIT") && self.p.settings.rules.has_micro_focus_bits(),
            None => parent.is_some_and(|i| self.p.items[i].bit_group),
        };
        let of_group = if bit_group { Some(Usage::Bit) } else { national_group.then_some(Usage::National) };
        // With the usage, from where that is.
        let usage_bytes = match (&own_usage, &of_group) {
            (Some(_), _) => own_bytes,
            (None, Some(_)) => None,
            (None, None) => inherited.as_ref().and_then(|(_, bytes)| *bytes),
        };
        let usage = own_usage.or(of_group).or(inherited.map(|(usage, _)| usage)).unwrap_or(match picture.as_ref().map(|p| p.category) {
            Some(Category::National) if self.p.settings.n_is_dbcs == Some(true) => Usage::Display1,
            // Under NCHAR an item whose picture has N with B, / or 0 is NCHAR-EDITED,
            // of class NCHAR like PIC N (HRLHLHEDBC0N, HRLHLHEDBC0O).
            Some(Category::NationalEdited) if self.p.settings.nchar && self.p.settings.n_is_dbcs == Some(true) => Usage::Display1,
            Some(Category::National | Category::NationalEdited) => Usage::National,
            Some(Category::Dbcs) => Usage::Display1,
            _ => Usage::Display,
        });
        // COMP-6"2" of Micro Focus: for signed items the format of COMP-3 (HRCDRHCDIR21).
        let usage = match usage {
            Usage::Other(u) => {
                let rules = &self.p.settings.rules;
                let is_signed = picture.as_ref().is_some_and(|p| p.signed && p.is_numeric());
                match rules.storage.usage(&u) {
                    Some(cobaltite_rules::UsageSize::PackedBySign) if is_signed => Usage::Packed,
                    _ => Usage::Other(u),
                }
            }
            usage => usage,
        };
        let sign = clause("signClause")
            .map(|c| Sign { leading: c.has_child("leading"), separate: c.has_child("separate") })
            .or_else(|| parent.and_then(|i| self.p.items[i].sign))
            .or(self.p.pictures.numeric_sign);
        let occurs = clause("occursClause").map(|c| {
            let number = |part: &str| {
                let n = c.child_named("fixed")?.child_named(part)?;
                self.number(&text_of(&n))
            };
            let variable = c.has_child("dependingOn") || c.has_child("dynamic") || c.has_child("any");
            let max = number("max");
            // OCCURS n TIMES DEPENDING ON: from 1; [Fujitsu] OCCURS TO n: from 0 (p. 164 of V12.2).
            let least = if c.child_named("fixed").is_some_and(|f| f.has_child("fromZero")) { 0 } else { 1 };
            let unbounded = c.child_named("fixed").and_then(|f| f.child_named("max")).is_some_and(|m| name_of(&m) == "UNBOUNDED");
            // Without integer-1 "the default value of 1 is assumed" (HRLHLHPDF40F), also before UNBOUNDED.
            let default = (max.is_some() || unbounded).then_some(least);
            Occurs { min: if variable { number("min").or(default) } else { max }, max, variable, unbounded }
        });
        if let Some(c) = clause("bs2000ValueClause") {
            let why = self.several_values(name_node.as_ref().map_or("FILLER".into(), |n| name_of(n)));
            self.p.refused.push((c, why));
        }
        DataItem {
            level,
            name: name_node.as_ref().map(|n| name_of(n)),
            node: node.clone(),
            name_node,
            parent,
            children: Vec::new(),
            section: self.section,
            file: if parent.is_none() { self.file } else { None },
            picture,
            usage,
            usage_bytes,
            sign,
            occurs,
            redefines: None,
            renames: None,
            utf32: match clause("encodingClause") {
                // One for alphanumeric and one for national items.
                Some(c) => all_below(&c, "alphabetName").iter().any(|n| self.p.utf32_alphabets.contains(&name_of(n))),
                None => parent.is_some_and(|i| self.p.items[i].utf32),
            },
            national_group,
            bit_group,
            synchronized: clause("synchronizedClause").is_some()
                || parent.is_some_and(|i| self.p.items[i].synchronized),
            synchronized_itself: clause("synchronizedClause").is_some(),
            justified: clause("justifiedClause").is_some(),
            blank_when_zero: clause("blankWhenZeroClause").is_some(),
            global: clause("globalClause").is_some(),
            external: clause("externalClause").is_some(),
            value: clause("valueClause").map(|v| text_after_keyword(&v)),
            value_clause: clause("valueClause"),
            type_of: None,

            points_to: None,
            copy_of: None,
            keeps_constant: false,
            has_conditions: false,
            incomplete: false,
            lacks_clauses: false,
            after_gap: std::mem::take(&mut self.after_gap) && parent.is_some(),
            layout: None,
        }
    }

    /// The point UDT076: a picture with a comma or a period as its last symbol, spaces, and the period of the entry. By ISO/IEC FCD
    /// 1989:2001, 13.16.38, rule 8 (p. 321), the separator period follows immediately; by its list of changes, item 101 (p. 837),
    /// spaces may precede it. The parser leaves such a string for the standard from 2002 on, for Hitachi, which has its functions, and
    /// for IBM, whose page settles it (Enterprise COBOL 6.4 Language Reference, p. 794).
    fn space_before_the_period(&mut self, division: &Rc<Tree>) {
        if self.p.settings.rules.space_before_period_of_picture_is_told() {
            return;
        }
        for string in all_below(division, "pictureString") {
            let text = crate::picture::string_of(&string, &self.p.pictures, &|n| self.number(n));
            let (what, without) = match (text.strip_suffix(','), text.strip_suffix('.')) {
                (Some(without), _) => ("comma", without),
                (_, Some(without)) => ("period", without),
                _ => continue,
            };
            if !crate::picture::is_before_a_space(&string) {
                continue;
            }
            let place = format!(
                "not supported: the picture {text} with a space between its last symbol and the period of the entry: write PIC {text}. for an item which shows the {what}, or PIC {without}. for one without it"
            );
            match cobaltite_rules::unspecified::registry().decide("UDT076", &self.p.settings.rules.unspecified).noted() {
                Err(refusal) => self.p.issue(Certainty::Sure, ids::DATA_PICTURE, &string, refusal.with(&place)),
                // It belongs to the picture, as the parser and `string_of` have left it.
                Ok("symbol") => {}
                Ok(value) => unreachable!("UDT076 has the value symbol alone: {value}"),
            }
        }
    }

    /// A picture with the values of the constants in it: `X(LEN)`.
    fn with_constants(&self, picture: &str) -> String {
        let mut out = String::new();
        let mut rest = picture;
        while let Some((before, after)) = rest.split_once('(') {
            let Some((count, after)) = after.split_once(')') else { break };
            let number = self.number(count.trim()).filter(|_| count.parse::<u64>().is_err());
            out.push_str(&number.map_or_else(|| format!("{before}({count})"), |n| format!("{before}({n})")));
            rest = after;
        }
        out + rest
    }

    /// The usage of a `usageOperand`, and the number of bytes behind its word (HRLHLHPDF40Q), for which a constant can stand (HRLHLHPDF40R).
    /// What cannot be there stays with its text, and `size_of` says why it has no size.
    fn usage_and_bytes(&self, text: &str) -> (Usage, Option<u64>) {
        let Some(number) = crate::storage::bytes_from_text(text) else { return (Usage::from_text(text), None) };
        // Only Micro Focus (HRLHLHPDF40Q) and RM/COBOL (Language Reference 12, p. 140) have the number of bytes: other dialects
        // keep their text, and `size_of` tells why its size is not known (as before), e.g. IBM BINARY (4).
        let rules = &self.p.settings.rules;
        let mf_or_rm = rules.has_micro_focus_bits() || rules.syntax.as_deref() == Some("RM");
        let has_number_rule = matches!(rules.storage.given_binary_bytes, Some(cobaltite_rules::GivenBytes::Exact | cobaltite_rules::GivenBytes::NextWord));
        if !(mf_or_rm && has_number_rule) {
            return (Usage::Other(text.to_string()), None);
        }
        // COMP is not binary with COMP"DISPLAY", "PACKED" and "UNPACKED", which DIALECT"RM" sets too, nor with MS, where it is DISPLAY
        // (HRCDRHCDIR1Z, HRLHLHDMSO01U906): then it cannot have the number (COBCH1804).
        let is_comp = ["COMP", "COMPUTATIONAL"].contains(&text.split('(').next().unwrap_or_default().trim());
        let is_binary = !self.p.settings.ms && matches!(rules.storage.comp, None | Some(cobaltite_rules::Comp::Binary));
        let word = text.split('(').next().unwrap_or_default().trim();
        // A literal or a constant of level 78 or of a directive gives an integer (HRLHLHPDF40R): a value outside 1 to 16 is
        // the number of bytes, as a literal is, and is refused by COBCH1803; a name which is no integer stays its text.
        let resolved = match number.trim().parse::<i128>() {
            Ok(_) => Some(number.trim().to_string()),
            Err(_) => {
                let name = number.trim().to_uppercase();
                let own = self.p.constants.iter().rfind(|c| c.name == name);
                own.map(|c| c.value.clone()).or_else(|| self.constant_around(&name))
            }
        };
        let integer = resolved.as_deref().map(str::trim).and_then(|v| {
            if v.parse::<i128>().is_ok() || crate::storage::is_integer_text(v) { Some(v.to_string()) } else { None }
        });
        let integer = integer.or_else(|| resolved.as_deref().and_then(|v| self.hexadecimal_number(v.trim())).map(|n| n.to_string()));
        match integer {
            Some(n) if n.parse::<i128>().is_ok_and(|n| (1..=16).contains(&n)) && (is_binary || !is_comp) => {
                (Usage::from_text(text), n.parse().ok())
            }
            Some(n) => (Usage::Other(format!("{word} ({n})")), None),
            None => (Usage::Other(text.to_string()), None),
        }
    }

    /// An integer literal, or a constant for one.
    fn number(&self, text: &str) -> Option<u64> {
        text.parse().ok().or_else(|| {
            let name = text.to_uppercase();
            let own = self.p.constants.iter().rfind(|c| c.name == name);
            let value = own.map(|c| c.value.clone()).or_else(|| self.constant_around(&name))?;
            integer_value(&self.p.settings, &value)
        })
    }

    /// The value of the constant of the name in the nearest program around which has one that this one can use.
    fn constant_around(&self, name: &str) -> Option<String> {
        // A constant of a class, object or factory is seen by its methods as its items are.
        let global = |p: &Program| p.constants.iter().rfind(|c| (c.global || p.is_object) && c.name == name).map(|c| c.value.clone());
        std::iter::successors(self.p.parent, |&i| self.before[i].parent).find_map(|i| global(&self.before[i]))
    }

    /// [MF] The same for the value of a level 78 (HRLHLHCLANU909).
    fn constant_of_level_78_around(&self, name: &str) -> Option<String> {
        self.rules.forbids_constants_which_change().then(|| self.constant_around(name))?
    }

    fn hexadecimal_number(&self, text: &str) -> Option<u64> {
        let settings = &self.p.settings;
        (settings.rules.dialect().z_and_h_literals && !settings.acu).then(|| hexadecimal(text))?
    }

    fn condition(&mut self, node: &Rc<Tree>, name_node: Option<Rc<Tree>>) {
        let Some(item) = self.last else {
            let certainty = self.certainty();
            self.p.issue(certainty, ids::DATA_NO_CONDITION_ITEM, node, "level 88 without an item to apply to".into());
            return;
        };
        let Some(name_node) = name_node else { return };
        // Micro Focus: no subordinate item, 66 and 88 included, after an item with USAGE and the
        // name of a type (HRLHLHPDF40Q).
        if self.micro_focus_types() && self.p.items[item].type_of.is_some() {
            let name = name_of(&name_node);
            let text = format!("{name} cannot be in {}, which gets all that is in it by {}", name_of_item(&self.p.items[item]), typed_by(&self.p.items[item].node));
            self.p.issue(Certainty::Sure, ids::TYPES_REFUSED, node, text);
            return;
        }
        let name = name_of(&name_node);
        let values = node.child_named("valueClause").map(|v| text_after_keyword(&v)).unwrap_or_default();
        self.p.items[item].has_conditions = true;
        self.p.conditions.push(Condition { name: name.clone(), node: node.clone(), name_node, item, values });
        self.p.define(&name, Definition::Condition(self.p.conditions.len() - 1));
    }

    /// The redefined item is an earlier one with the same parent.
    fn redefines(&mut self, clause: &Rc<Tree>, id: ItemId) {
        let Some(name_node) = first_below(clause, "dataName") else { return };
        let name = name_of(&name_node);
        let (parent, section) = (self.p.items[id].parent, self.p.items[id].section);
        let target = (0..id).rev().find(|&i| {
            let item = &self.p.items[i];
            item.parent == parent && item.section == section && item.level != 66 && item.name.as_ref() == Some(&name)
        });
        if target.is_none() {
            let text = format!("{name} is not an earlier item at this level, so it cannot be redefined");
            let certainty = self.certainty();
            self.p.issue(certainty, ids::DATA_REDEFINES, &name_node, text);
        }
        self.p.items[id].redefines = target;
        self.resolved(&name_node, name, target);
    }

    /// RENAMES refers to items in the same record.
    fn renames(&mut self, node: &Rc<Tree>, id: ItemId) -> Option<(ItemId, ItemId)> {
        let record = self.p.items[id].parent?;
        let mut found = Vec::new();
        for n in all_below(&node.child_named("renamesClause")?, "qualifiedDataName") {
            let name_node = n.child_named("dataName")?;
            let name = name_of(&name_node);
            let qualifiers: Vec<String> =
                n.child_named("qualifier").map(|q| crate::syntax::qualifier_names(&q).iter().map(|d| name_of(d)).collect()).unwrap_or_default();
            let is_record = self.p.items[record].name.as_ref() == Some(&name) && qualifiers.is_empty();
            if is_record && self.rules.rename_records != Some(false) {
                if self.rules.rename_records.is_none() {
                    let text = format!("{name} is a whole record, which not all compilers can rename");
                    self.p.issue(Certainty::Unsure, ids::DATA_RENAMES_RECORD, &name_node, text);
                }
                self.resolved(&name_node, name, Some(record));
                found.push(record);
                continue;
            }
            // [MF] "A 66 level entry may rename another 66 level entry" (HRLHLHPDF40L), one before it, in the releases whose
            // book has that sentence.
            let is_allowed = self.p.settings.rules.renames_of_renames == Some(true);
            let target = (record + 1..id).find(|&i| {
                let item = &self.p.items[i];
                item.name.as_ref() == Some(&name)
                    && (item.level != 66 || is_allowed)
                    && self.p.record_of(i) == record
                    && resolve::qualifies(&self.p.containers(i), &qualifiers)
            });
            if target.is_none() {
                let certainty = self.certainty();
                let is_renaming = |i: ItemId| self.p.items[i].level == 66 && self.p.items[i].name.as_ref() == Some(&name) && self.p.record_of(i) == record;
                let text = match (record + 1..id).any(is_renaming) {
                    true => format!("{name} is a level 66 itself, which another one cannot rename here (HRLHLHPDF40L, rule types.renames-of-renames)"),
                    false => format!("{name} is not in this record, so it cannot be renamed"),
                };
                self.p.issue(certainty, ids::DATA_RENAMES, &name_node, text);
            }
            self.resolved(&name_node, name, target);
            found.push(target?);
        }
        // What a level 66 stands for is what it renames.
        let renamed = |i: ItemId| match self.p.items[i].level {
            66 => self.p.items[i].renames,
            _ => Some((i, i)),
        };
        Some((renamed(*found.first()?)?.0, renamed(*found.last()?)?.1))
    }

    fn resolved(&mut self, node: &Rc<Tree>, name: String, target: Option<ItemId>) {
        let outcome = match target {
            // The program's id is filled in by the resolver.
            Some(i) => Outcome::Resolved(Target { program: usize::MAX, definition: Definition::Item(i) }),
            None => Outcome::Undefined,
        };
        self.p.references.push(Reference { name, qualifiers: Vec::new(), node: node.clone(), outcome });
    }
}

pub(crate) fn name_of_item(item: &DataItem) -> &str {
    item.name.as_deref().unwrap_or("FILLER")
}

/// The clause which makes an item like another one: `TYPE S`.
fn typed_by(entry: &Rc<Tree>) -> String {
    let clause = ["typeNameTypeClause", "sameAsClause"].iter().find_map(|c| entry.child_named(c));
    let usage = || entry.children_named("usageClause").iter().find(|u| first_below(u, "typedefName").is_some()).cloned();
    clause.or_else(usage).map(|c| text_of(&c).to_uppercase()).unwrap_or_default()
}

/// What is in a group, from the outside to the inside.
fn collect(p: &Program, id: ItemId, out: &mut Vec<ItemId>) {
    for &c in &p.items[id].children {
        out.push(c);
        collect(p, c, out);
    }
}

/// The picture of the types of OpenESQL which are one item of characters, by the words after `SQL TYPE IS`.
fn sql_picture(words: &[&str]) -> Option<Picture> {
    let length = match words {
        ["CHAR" | "CHAR-VARYING", "(", n, ")"] => n.parse::<u32>().ok().filter(|&n| n > 0)?,
        ["DATE"] => 10,
        ["TIME"] => 8,
        ["TIMESTAMP"] => 29,
        ["TIMESTAMP-OFFSET"] => 36,
        _ => return None,
    };
    Some(made_up(&format!("X({length})")))
}

/// The picture of an item which is not in the source.
fn made_up(picture: &str) -> Picture {
    Picture::parse(picture, &PictureSettings::default()).expect("a valid picture")
}

/// `40`, `40K` or `40 K`, up to 2G - 1.
fn lob_length(words: &[&str]) -> Option<u64> {
    let text = words.concat();
    let digits = text.trim_end_matches(['K', 'M', 'G']);
    let unit = match &text[digits.len()..] {
        "" => 1,
        "K" => 1 << 10,
        "M" => 1 << 20,
        "G" => 1 << 30,
        _ => return None,
    };
    let length = digits.parse::<u64>().ok()?.checked_mul(unit)?;
    // 2G is meant as the largest one.
    (1..=1 << 31).contains(&length).then(|| length.min((1 << 31) - 1))
}

/// `VALUE IS 1 2` as `1 2`.
fn text_after_keyword(clause: &Tree) -> String {
    let text = text_of(clause);
    let mut rest = text.as_str();
    for words in [["VALUES", "VALUE"], ["ARE", "IS"]] {
        for w in words {
            let Some((head, tail)) = rest.split_at_checked(w.len()) else { continue };
            if head.eq_ignore_ascii_case(w) && tail.starts_with([' ', '"', '\'']) {
                rest = tail.trim_start();
                break;
            }
        }
    }
    rest.to_string()
}

/// The value of a level 78 entry: its literal, or else the text of its expression
/// which could not be worked out. That is no literal, and so is refused where the
/// constant is used.
fn constant_value(clause: &Rc<Tree>) -> String {
    let rest = text_after_keyword(clause);
    match first_below(clause, "literal").map(|l| text_of(&l)) {
        Some(literal) if literal == rest => literal,
        _ => rest,
    }
}

/// `EXEC ORACLE OPTION (name=value) END-EXEC` of Pro*COBOL (G 14-5): the option and its value,
/// in upper case, the full name of an abbreviation ("You can abbreviate the names of options unless
/// the abbreviation is ambiguous", Programmer's Guide 26, 14.3; see
/// [`option_name`](cobaltite_rules::oracle::option_name)); a name which is no option as written; YES
/// or NO for TRUE, FALSE, 1 and 0 of an option which takes YES or NO (26, 14.3; see
/// [`boolean_value`](cobaltite_rules::oracle::boolean_value)). `None` for any other statement.
pub fn oracle_option(exec: &Tree) -> Option<(String, String)> {
    let name = exec.child_named("textName").filter(|_| exec.is_node_named("execTextDataStatement"))?;
    if !name_of(&name).eq_ignore_ascii_case("ORACLE") {
        return None;
    }
    let text: String = exec.child_named("text")?.all_text().split_whitespace().collect::<String>().to_uppercase();
    let (name, value) = text.strip_prefix("OPTION(")?.strip_suffix(')')?.split_once('=')?;
    Some(cobaltite_rules::oracle::inline_option(name, value))
}

/// Refuses the options of [`oracle_option`] in a program, not in those in it, which change what
/// it does or which cannot be inline. "Unless the usage notes say otherwise, the option can be
/// entered on the command line, inline, or from a configuration file" (Pro*COBOL Developer's Guide
/// 26, 14.8). Taken, as they do nothing: those for the listing, for messages, or for how fast it
/// runs, ERRORS, HOLD_CURSOR, LTYPE, MAXLITERAL, MAXOPENCURSORS, RELEASE_CURSOR, SQLCHECK and XREF
/// with a value which their pages allow ([`only_how`](cobaltite_rules::oracle::only_how); RELEASE_CURSOR is followed for prepared
/// statements where the statements are lowered, 10.2, 9-4, 14-26), and
/// what [`other_option`](cobaltite_rules::oracle::other_option) takes, each from the release which
/// has it ([`option_release`](cobaltite_rules::oracle::option_release)). Followed where the statements are
/// lowered: PREFETCH with a value which the guides allow ([`prefetch`](cobaltite_rules::oracle::prefetch)) and
/// MEMFORPREFETCH from 12.1 on ([`memforprefetch`](cobaltite_rules::oracle::memforprefetch)). ORACA=YES and NO are followed
/// where the statements are lowered (G 14-24, 14-6). Refused, each with its reason: the options which
/// cannot be inline ([`not_inline`](cobaltite_rules::oracle::not_inline)), the values which
/// `other_option` refuses, OUTLINE, OUTLNPREFIX, RUNOUTLINE and PLAN_RUN other than their defaults
/// (they need SQLCHECK=SEMANTICS, and where an inline SQLCHECK holds is not followed), SELECT_ERROR
/// and DEFINE, whose scope inline is "positional" (26, 14.6; 10.2, 14-7), INCLUDE other than empty, which holds
/// for the EXEC SQL INCLUDE statements after it (19c, 14.7.24, GUID-FEDE115B), and names which are no option.
fn oracle_options(node: &Rc<Tree>, refused: &mut Vec<(Rc<Tree>, String)>, release: u16) {
    use cobaltite_rules::oracle::{memforprefetch, not_inline, only_how, option_release, other_option, prefetch, shown, unknown_option, ONLY_HOW, OPTIONS};
    for c in node.children().into_iter().filter(|c| !is_unit(c)) {
        let Some((name, value)) = oracle_option(&c) else {
            if is_oracle_condition(&c) {
                let text = c.all_text().split_whitespace().collect::<Vec<_>>().join(" ");
                refused.push((c, format!("not supported: {text}, as only that on a line of its own is followed")));
            } else {
                oracle_options(&c, refused, release);
            }
            continue;
        };
        let option = shown(&name, &value);
        let why = match name.as_str() {
            _ if ONLY_HOW.contains(&name.as_str()) => only_how(&name, &value, release).err().map(|why| format!("EXEC ORACLE OPTION ({option}): {why}")),
            "ORACA" if matches!(value.as_str(), "YES" | "NO") => None,
            "ORACA" => Some(format!("EXEC ORACLE OPTION ({option}): ORACA={value} is neither YES nor NO (10.2, 14-24)")),
            "SELECT_ERROR" if matches!(value.as_str(), "YES" | "NO") => None,
            "SELECT_ERROR" => Some(format!("EXEC ORACLE OPTION ({option}): SELECT_ERROR={value} is neither YES nor NO (10.2, 14-27)")),
            "COMP5" => Some(format!("EXEC ORACLE OPTION ({option}): {}", cobaltite_rules::oracle::COMP5_INLINE)),
            _ if not_inline(&name).is_some() => {
                let page = not_inline(&name).unwrap_or_default();
                Some(format!("not supported: EXEC ORACLE OPTION ({option}), as Pro*COBOL takes {name} only on its command line or in a configuration file (Pro*COBOL Programmer's Guide {page}): here --precompiler-option, or precompiler-options in a cobaltite.toml"))
            }
            _ => match option_release(&name).filter(|(from, _)| release < *from) {
                Some((from, page)) => Some(format!("not supported: EXEC ORACLE OPTION ({option}), as {name} is only in Pro*COBOL from {}.{} on ({page}), and this is {}.{}", from / 100, from % 100, release / 100, release % 100)),
                None => match name.as_str() {
                    "PREFETCH" => prefetch(&value, release).err().map(|why| format!("not supported: EXEC ORACLE OPTION ({option}), as {why}")),
                    "MEMFORPREFETCH" => memforprefetch(&value, release).err().map(|why| format!("not supported: EXEC ORACLE OPTION ({option}), as {why}")),
                    "OUTLINE" | "RUNOUTLINE" | "PLAN_RUN" | "OUTLNPREFIX" if !matches!(value.as_str(), "NO" | "NONE") => {
                        other_option(&name, &value).and_then(Result::err).map(|why| format!("EXEC ORACLE OPTION ({option}): {why}")).or_else(|| Some(format!("not supported: EXEC ORACLE OPTION ({option}), as OUTLINE, OUTLNPREFIX and RUNOUTLINE need SQLCHECK=SEMANTICS or FULL (Programmer's Guide 26, 14.8.39, 14.8.40, 14.8.52), and so does a plan baseline which PLAN_RUN executes (14.8.44, 14.8.46), and where an inline SQLCHECK holds is not followed; give them on the command line")))
                    }
                    // Inline it is allowed (the asterisk of Table 14-2) and holds for the EXEC SQL
                    // INCLUDE statements after it, which were copied in before the options are read.
                    "INCLUDE" if value.is_empty() => None,
                    "INCLUDE" => Some(format!("not supported: EXEC ORACLE OPTION ({option}), as an inline INCLUDE holds for the EXEC SQL INCLUDE statements after it in the source (Programmer's Guide 26, 14.6; {}), which Cobaltite does not follow: give it on the command line or in the precompiler-options of a cobaltite.toml", cobaltite_rules::oracle::INCLUDE_PAGES)),
                    "DEFINE" => Some(format!("not supported: EXEC ORACLE OPTION ({option}), as an inline option holds for the SQL statements after it in the source, \"positional, not logical\" (Programmer's Guide 26, 14.6; 10.2, 14-7), which Cobaltite follows only for ORACA and SELECT_ERROR; give it on the command line, or use EXEC ORACLE DEFINE on a line of its own")),
                    _ => match other_option(&name, &value) {
                        Some(Ok(())) => None,
                        Some(Err(why)) => Some(format!("EXEC ORACLE OPTION ({option}): {why}")),
                        None if OPTIONS.contains(&name.as_str()) => Some(format!("not supported: EXEC ORACLE OPTION ({option}), as of the options which change what a program does only ORACA and SELECT_ERROR are followed where they stand in the source (Programmer's Guide 26, 14.6; 10.2, 14-7)")),
                        None => Some(format!("EXEC ORACLE OPTION ({option}): {}", unknown_option(&name))),
                    },
                },
            },
        };
        if let Some(why) = why {
            refused.push((c, why));
        }
    }
}

/// The conditional precompilation of Pro*COBOL, which the directives of the source have done
/// (see `ConditionalCompilation`), refused where the precompiler is not that of Oracle, and where
/// it is not known whether a symbol is defined. The symbols taken as not defined are told, per
/// program, as Pro*COBOL may define some which the manual does not name. Each directive is of the
/// program which holds it, or of the first one after it, or of the last one.
fn oracle_conditions(tree: &Rc<Tree>, model: &mut Model) {
    let mut before = Vec::new();
    let mut undefined: Vec<(ProgramId, Rc<Tree>, Vec<String>)> = Vec::new();
    let mut last = None;
    for c in tree.children() {
        if c.is_node_named("directive") {
            before.push(c);
        } else if !is_unit(&c) {
            before.extend(all_below(&c, "directive"));
        } else if let Some(id) = model.programs.iter().position(|p| Rc::ptr_eq(&p.node, &c)) {
            for directive in std::mem::take(&mut before) {
                oracle_condition(&directive, id, model, &mut undefined);
                platform_condition(&directive, id, model);
            }
            for directive in all_below(&c, "directive") {
                let id = program_of(&directive, model).unwrap_or(id);
                oracle_condition(&directive, id, model, &mut undefined);
                platform_condition(&directive, id, model);
            }
            last = Some(id);
        }
    }
    // Those after the last program, where its statements have ended.
    if let Some(id) = last {
        for directive in before {
            oracle_condition(&directive, id, model, &mut undefined);
            platform_condition(&directive, id, model);
        }
    }
    for (id, node, symbols) in undefined {
        let text = format!(
            "EXEC ORACLE IFDEF and IFNDEF take {} as not defined, as neither the program nor --define defines them",
            symbols.join(", ")
        );
        model.programs[id].issues.push(Issue { id: crate::remarks::ORACLE_IFDEF, certainty: Certainty::Remark, text, node });
    }
}

/// See [`oracle_conditions`]: one directive, of the program `id`.
fn oracle_condition(directive: &Rc<Tree>, id: ProgramId, model: &mut Model, undefined: &mut Vec<(ProgramId, Rc<Tree>, Vec<String>)>) {
    let Some(oracle) = directive.child_named("oracle") else { return };
    let text = oracle.all_text().split_whitespace().filter(|w| *w != ".").collect::<Vec<_>>().join(" ");
    let text = text.trim_end_matches('.').to_string();
    let condition = ["ifdef", "ifndef"].iter().find_map(|n| oracle.child_named(n));
    let symbol = condition.as_ref().and_then(|c| c.child_named("symbol")).map(|s| s.all_text().trim().to_uppercase());
    let marked = |mark: &str| condition.as_ref().is_some_and(|c| c.has_child(mark));
    if !model.pro_cobol {
        let why = format!("not supported: {text}, which is of Pro*COBOL, as the precompiler is not that of Oracle");
        model.programs[id].refused.push((directive.clone(), why));
    } else if let Some(symbol) = symbol.as_ref().filter(|_| marked("unclear")) {
        let why = format!(
            "not supported: {text}, as it is not known whether Pro*COBOL defines {symbol} itself where it is installed; \
             give --define {symbol} if it does"
        );
        model.programs[id].refused.push((directive.clone(), why));
    } else if let Some(symbol) = symbol.filter(|_| marked("undefined")) {
        match undefined.iter_mut().find(|(p, _, _)| *p == id) {
            Some((_, _, symbols)) if !symbols.contains(&symbol) => symbols.push(symbol),
            Some(_) => {}
            None => undefined.push((id, directive.clone(), vec![symbol])),
        }
    }
}

/// The characters of an alphanumeric literal of the CURRENCY SIGN clause: what is between the
/// quotes, with double ones for single ones, those of a control literal, which only the grammar of Micro Focus has (alphanumeric too, sDXRGYUoaJHOkfAISrLPSQ
/// of Visual COBOL 12.0), or for a hexadecimal literal its bytes in the encoding
/// of the source (of its file, [`FileEncodings::of`]), which must be given and known.
fn currency_literal(text: &str, encoding: &FileEncoding, odd: OddDigits, rules: &Rules) -> Result<String, String> {
    let upper = text.to_ascii_uppercase();
    // [MF] A DBCS literal cannot be the currency sign (HRLHLHDBCS0P), nor a national one.
    if ["G\"", "G'", "N\"", "N'"].iter().any(|p| upper.starts_with(p)) {
        return Err("as a DBCS literal cannot be one (HRLHLHDBCS0P)".into());
    }
    let quoted = |text: &str| {
        let quote = text.chars().next().filter(|c| matches!(c, '"' | '\''))?;
        let inner = text[1..].strip_suffix(quote)?;
        let pieces: Vec<&str> = inner.split(&format!("{quote}{quote}")).collect();
        (!pieces.iter().any(|p| p.contains(quote))).then(|| pieces.join(&quote.to_string()))
    };
    let not_alphanumeric = || "as it is not an alphanumeric literal".to_string();
    if let Some(hex) = upper.strip_prefix('X') {
        let digits = quoted(hex).ok_or_else(not_alphanumeric)?;
        let bytes = hexadecimal_bytes(&digits, odd).ok_or("as it is not a right hexadecimal literal")?;
        let encoding = match encoding {
            FileEncoding::NotGiven => return Err(format!("as it is not known which characters its bytes are, as {ENCODING_NOT_GIVEN}")),
            FileEncoding::Known(e) => e.as_deref(),
        };
        if let Some(Err(_)) = encoding.map(cobaltite_core::util::check_encoding) {
            let named = encoding.unwrap_or_default().trim();
            return Err(format!("as {named}, the encoding of the source, is no encoding which is known, so that it is not known which characters its bytes are"));
        }
        let text = cobaltite_core::util::decode_bytes_with(&bytes, encoding);
        if text.contains('\u{FFFD}') {
            return Err("as its bytes are not characters in the encoding of the source".into());
        }
        return Ok(text);
    }
    if let Some(control) = text.strip_prefix(['C', 'c']) {
        let characters = control_literal(control).map_err(|why| format!("as it is no control literal: {why}"))?;
        return match control_literal_refused(text, rules) {
            Some(why) => Err(format!("as it is {why}")),
            None => Ok(characters),
        };
    }
    quoted(text).ok_or_else(not_alphanumeric)
}

/// Why a currency symbol cannot be `value`, without PICTURE SYMBOL (literal-6), or by it
/// (literal-7). Lower case letters are those in upper case, as for Micro Focus a currency
/// symbol in lower case is the same as in upper case, and IBM and cobc 3.2 exclude both.
fn currency_symbol(value: &str, whose: CurrencySign, by_picture_symbol: bool) -> Result<(), String> {
    let mut chars = value.chars();
    let (Some(c), None) = (chars.next(), chars.next()) else {
        let how = if by_picture_symbol { "" } else { " without PICTURE SYMBOL" };
        return Err(format!("as it must be one character{how}"));
    };
    let (letters, specials, page) = match whose {
        CurrencySign::Ibm => ("ABCDEGNPRSUVXZ", "+-,.*/;()\"='", "the CURRENCY SIGN clause, p. 129-130 of the Language Reference of Enterprise COBOL 6.4"),
        CurrencySign::GnuCobol => ("ABCDENPRSVXZ", "+-,.*/;()\"='", "as cobc 3.2 refuses it"),
        // C and R are allowed for MF, E, N and G are not, and L only for ANS85.
        CurrencySign::MicroFocus if by_picture_symbol => ("ABDENPSVXZG", "+-,.*/;()\"=", "HRLHLHPDF205"),
        CurrencySign::MicroFocus => ("ABDLPSVXZENG", "+-,.*/;()\"=", "HRLHLHPDF205"),
        // Symbols of pictures for all of them.
        CurrencySign::Other => ("ABDENPSVXZ", "+-,.*/;()\"=", "as it is a symbol of pictures"),
    };
    if c.is_ascii_digit() || c == ' ' || letters.contains(c.to_ascii_uppercase()) || specials.contains(c) {
        let page = if page.starts_with("as ") { page.to_string() } else { format!("by {page}") };
        return Err(format!("as {c:?} cannot be one, {page}"));
    }
    Ok(())
}

/// The encodings in which the files of a parse were read, given to the model, not taken from the thread which
/// analyses (the LSP and `analyze` may analyse elsewhere than they parse).
pub(crate) struct FileEncodings<'a> {
    /// The encoding of each file which was read, as the reader recorded it ([`cobaltite_core::sources::CharCodes`]).
    read: &'a cobaltite_core::sources::SourceBytes,
    /// That of text which was not read from a file ([`crate::Options::encoding`]); `None` where it was not given.
    text: Option<&'a str>,
}

/// The encoding of the file of a node, as [`FileEncodings::of`] gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum FileEncoding {
    /// The encoding is known: its label, `None` for UTF-8.
    Known(Option<String>),
    /// The text was not read from a file and [`crate::Options::encoding`] gives no encoding, so that its bytes are
    /// not known: what needs them is refused, the text is not taken to be UTF-8.
    NotGiven,
}

impl FileEncodings<'_> {
    /// The encoding of the file of a node, in which it was read: UTF-8 for a file which began with the byte order
    /// mark of UTF-8, which overrides SOURCE-ENCODING (GUID-8D8BB85B); that of an `[[override]]` of the project for a
    /// copybook; else that of the sources, as the reader recorded it. For text which was not read, that of
    /// [`crate::Options::encoding`], or [`FileEncoding::NotGiven`] where it gives none.
    fn of(&self, node: &Rc<Tree>) -> FileEncoding {
        let token = node.start_token();
        match token.as_ref().and_then(|t| self.read.of(t.start().resource_name())) {
            Some(codes) => FileEncoding::Known(codes.encoding().map(str::to_string)),
            None => match self.text {
                Some(label) => FileEncoding::Known(Some(label.trim().to_string()).filter(|e| !e.is_empty())),
                None => FileEncoding::NotGiven,
            },
        }
    }
}

/// Why the bytes of a text are not known where its encoding is not given ([`FileEncoding::NotGiven`]).
const ENCODING_NOT_GIVEN: &str = "the encoding of the text, which was not read from a file, is not given";

/// Why `value` cannot be a currency string with PICTURE SYMBOL (literal-6).
fn currency_string(value: &str, whose: CurrencySign, encoding: &FileEncoding) -> Result<(), String> {
    let (excluded, page) = match whose {
        CurrencySign::Ibm => ("+-.,", "the CURRENCY SIGN clause, p. 129-130 of the Language Reference of Enterprise COBOL 6.4"),
        CurrencySign::MicroFocus => ("+-,.*", "HRLHLHPDF205"),
        CurrencySign::GnuCobol => ("+-,.*", "as cobc 3.2 refuses it"),
        CurrencySign::Other => ("+-.,", "as all of them exclude them"),
    };
    let by = |why: String| if page.starts_with("as ") { format!("{why}, {page}") } else { format!("{why}, by {page}") };
    if value.trim_matches(' ').is_empty() && whose != CurrencySign::Ibm {
        return Err(by("as it must have a character which is not a space".into()));
    }
    if value.is_empty() {
        return Err(by("as it must have a character".into()));
    }
    if let Some(c) = value.chars().find(|c| c.is_ascii_digit() || excluded.contains(*c)) {
        return Err(by(format!("as {c:?} cannot be in it")));
    }
    if whose != CurrencySign::MicroFocus {
        return Ok(());
    }
    // The bytes in the encoding of the source, as many however the source had the character: the NEC and IBM
    // duplicates of Shift_JIS, such as ≒ (X'81E0' and X'8790'), have two either way, not the three of UTF-8.
    let encoding = match encoding {
        FileEncoding::Known(e) => e.as_deref(),
        // A character of ASCII has one byte in each encoding which is read (encoded_length); one which is not has
        // as many as its encoding gives it, which is not known.
        FileEncoding::NotGiven => match value.chars().find(|c| !c.is_ascii()) {
            Some(c) => return Err(by(format!("as it is not known how many bytes {c:?} has, as {ENCODING_NOT_GIVEN}, and it can only have 32 bytes"))),
            None if value.len() > 32 => return Err(by("as it can only have 32 bytes".into())),
            None => return Ok(()),
        },
    };
    let mut bytes = 0;
    for c in value.chars() {
        let Some(n) = cobaltite_core::util::encoded_length(c, encoding) else {
            let named = encoding.map(str::trim).filter(|e| !e.is_empty()).unwrap_or("UTF-8");
            let why = if cobaltite_core::util::check_encoding(named).is_err() {
                format!("as {named}, the encoding of the source, is no encoding which is known, so that it is not known how many bytes {c:?} has")
            } else if c == '\u{FFFD}' {
                format!("as it has bytes which are no character of {named}, the encoding of the source, so that it is not known how many bytes it has")
            } else {
                format!("as it is not known how many bytes {c:?} has in {named}, the encoding of the source")
            };
            return Err(by(format!("{why}, and it can only have 32 bytes")));
        };
        bytes += n;
    }
    if bytes > 32 {
        return Err(by("as it can only have 32 bytes".into()));
    }
    Ok(())
}

/// The mark below a directive which conditional compilation gave it (`ConditionalCompilation` in cobaltite-cobol).
fn mark_below(node: &Rc<Tree>, name: &str) -> Option<Rc<Tree>> {
    node.child_named(name).or_else(|| node.children().iter().filter(|c| c.is_node()).find_map(|c| mark_below(c, name)))
}

/// Whether it is a directive which gives different results on Windows and on UNIX, while the platform is not known.
pub fn differs_by_platform(node: &Rc<Tree>) -> bool {
    node.is_node_named("directive") && mark_below(node, "notKnown").is_some()
}

/// Whether it is a directive of which it is not known which of its branches count: it asks for the platform, or for a symbol which
/// Pro*COBOL may define itself.
pub fn is_unclear_condition(node: &Rc<Tree>) -> bool {
    differs_by_platform(node) || node.is_node_named("directive") && mark_below(node, "unclear").is_some()
}

/// A directive of Micro Focus with `__windows` or `__unix`, which it defines by the platform which compiles (HRLHLHCOMP0N,
/// HRLHLHCOMP0K of 9.0), while the platform is not known and the result differs by it (`notKnown`, see
/// `ConditionalCompilation` in cobaltite-cobol): refused, telling how to give it, and which platform was read if it was one alone.
fn platform_condition(directive: &Rc<Tree>, id: ProgramId, model: &mut Model) {
    if let Some((_, why)) = refused_for_platform(directive) {
        model.programs[id].refused.push((directive.clone(), why));
    }
}

/// The first directive of a source whose text is that of one platform, with its refusal, which says what was not read: for who reads the
/// source for another one, and shows nothing of it.
pub(crate) fn read_as_on_one_platform(tree: &Rc<Tree>) -> Option<(Rc<Tree>, String)> {
    let refused = |directive: Rc<Tree>| refused_for_platform(&directive).map(|(branches, why)| (branches, directive, why));
    let first = all_below(tree, "directive").into_iter().find_map(refused);
    first.filter(|(branches, ..)| *branches != cobaltite_parser::Branches::Every).map(|(_, directive, why)| (directive, why))
}

/// Why a directive is refused which differs by the platform, with the branches which were read.
fn refused_for_platform(directive: &Rc<Tree>) -> Option<(cobaltite_parser::Branches, String)> {
    let mark = mark_below(directive, "notKnown")?;
    let text = directive.all_text().split_whitespace().collect::<Vec<_>>().join(" ");
    let is_dollar = directive.has_child("mf");
    // The $ before it is not in the tree.
    let text = if is_dollar && !text.starts_with('$') { format!("${text}") } else { text };
    let of_iso = if is_dollar { "" } else { ", which tell it of $IF, and no page tells whether >>IF knows them" };
    let branches = cobaltite_parser::Branches::of_mark(&mark);
    let read = branches.not_checked();
    let why = format!(
        "not supported: {text}, as Micro Focus defines __windows or __unix by the platform which compiles (HRLHLHCOMP0N, \
         HRLHLHCOMP0K{of_iso}), and it is not known: {}, or give --define __windows or --define __unix{read}",
        cobaltite_rules::Platform::HOW_TO_SET
    );
    Some((branches, why))
}

/// The program which holds `directive`, if it is in one.
fn program_of(directive: &Rc<Tree>, model: &Model) -> Option<ProgramId> {
    let holder = std::iter::successors(directive.parent(), |t| t.parent()).find(|t| is_unit(t))?;
    model.programs.iter().position(|p| Rc::ptr_eq(&p.node, &holder))
}

/// `EXEC ORACLE DEFINE`, `IFDEF`, `IFNDEF`, `ELSE` or `ENDIF` which is a statement, as it is not on
/// a line of its own, and so not a directive (see the Directives grammar).
fn is_oracle_condition(exec: &Tree) -> bool {
    let is_oracle = exec.child_named("textName").filter(|_| exec.is_node_named("execTextDataStatement")).is_some_and(|n| name_of(&n).eq_ignore_ascii_case("ORACLE"));
    let first = exec.child_named("text").and_then(|t| t.all_text().split_whitespace().next().map(str::to_uppercase));
    is_oracle && first.is_some_and(|w| ["DEFINE", "IFDEF", "IFNDEF", "ELSE", "ENDIF"].contains(&w.as_str()))
}
