//! What the options of Pro*COBOL ask of a program: where its host variables are declared.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::data::{Tag, TokenRef};
use cobaltite_core::trees::Tree;
use cobaltite_rules::oracle::{Mode, OracleOptions};
pub(crate) use cobaltite_rules::pro_cobol_text::{Change, How, SourceStatements, Unread, AGAINST_REPLACE_OF_COPYBOOK};
use cobaltite_rules::unspecified::{registry, Decision};

use crate::storage::{SqlPseudo, Usage};
use crate::syntax::all_below;
use crate::{Category, Certainty, Definition, ItemId, Model, Outcome, Program};

/// The items of the program which are in a Declare Section: after `EXEC SQL BEGIN DECLARE
/// SECTION` and before `END DECLARE SECTION`, with the items in them.
pub fn in_declare_section(p: &Program) -> HashSet<ItemId> {
    let entries: HashMap<*const Tree, ItemId> =
        p.items.iter().enumerate().filter(|(_, i)| !i.is_varying_part()).map(|(id, i)| (Rc::as_ptr(&i.node), id)).collect();
    let mut found = HashSet::new();
    let mut inside = false;
    let mut stack = vec![p.node.clone()];
    while let Some(node) = stack.pop() {
        if node.is_node_named("declareSectionStatement") {
            inside = node.start_token().is_some_and(|t| t.text().eq_ignore_ascii_case("BEGIN"));
            continue;
        }
        if inside {
            if let Some(&id) = entries.get(&Rc::as_ptr(&node)) {
                found.insert(id);
            }
        }
        stack.extend(node.children().into_iter().rev());
    }
    // The items in those, and NAME-LEN and NAME-ARR of PIC X VARYING.
    for id in 0..p.items.len() {
        if !found.contains(&id) && std::iter::successors(p.items[id].parent, |&i| p.items[i].parent).any(|i| found.contains(&i)) {
            found.insert(id);
        }
    }
    found
}

/// With DECLARE_SECTION=YES, Pro*COBOL takes only items declared in a Declare Section as host
/// variables (Pro*COBOL Programmer's Guide 10.2, 2-15): the program is refused where it uses
/// another one in an SQL statement.
pub(crate) fn check_declare_sections(model: &mut Model, options: &OracleOptions) {
    if !options.declare_section {
        return;
    }
    let declared: Vec<HashSet<ItemId>> = model.programs.iter().map(in_declare_section).collect();
    for p in &mut model.programs {
        let mut wrong = Vec::new();
        for r in &p.references {
            let Outcome::Resolved(t) = &r.outcome else { continue };
            let Definition::Item(item) = t.definition else { continue };
            if is_host_variable(&r.node) && !declared[t.program].contains(&item) {
                wrong.push((r.node.clone(), r.name.clone()));
            }
        }
        for (node, name) in wrong {
            let why = format!(
                "not supported: the host variable {name}, which is not declared in a Declare Section, while DECLARE_SECTION=YES \
                 (Pro*COBOL Programmer's Guide 10.2, 2-15)"
            );
            p.refused.push((node, why));
        }
        // "If DECLARE_SECTION=TRUE then you must have a Declare Section and you must place
        // EXEC SQL VAR statements in the Declare Section" (Pro*COBOL Programmer's Guide 10.2, 4-34).
        let mut inside = false;
        let mut stack = vec![p.node.clone()];
        while let Some(node) = stack.pop() {
            if node.is_node_named("declareSectionStatement") {
                inside = node.start_token().is_some_and(|t| t.text().eq_ignore_ascii_case("BEGIN"));
                continue;
            }
            if node.is_node_named("execSQLStatement") && !inside {
                if let Some(v) = crate::syntax::first_below(&node, "varStatement") {
                    let text = crate::syntax::text_of(&v);
                    let why = format!(
                        "not supported: {text}, as with DECLARE_SECTION=YES EXEC SQL VAR has to be in a Declare Section \
                         (Pro*COBOL Programmer's Guide 10.2, 4-34)"
                    );
                    p.refused.push((node.clone(), why));
                }
            }
            stack.extend(node.children().into_iter().rev());
        }
    }
}

/// Whether a name in a statement of SQL is a host variable. A parameter of WHENEVER ... DO CALL is none: the precompiler writes it
/// into a CALL of COBOL (Programmer's Guide 10.2, 8-12 and 8-13).
pub(crate) fn is_host_variable(name: &Tree) -> bool {
    name.ancestor("execSQLStatement").is_some() && name.ancestor("doCall").is_none()
}

/// Host variables which Pro*COBOL does not see, or not whole: an item used in an SQL statement (also as an
/// indicator) whose entry, or the entry of an item in it or of a group which holds it, is in a
/// copybook of COPY or in part, also of one in a member of EXEC SQL INCLUDE. "Copy statements are not parsed by
/// Pro*COBOL. Therefore, files included with the COPY command should not contain definitions of Host
/// variables" (Programmer's Guide 26, 2.2.8, GUID-0499C071; 9.0 to 23 the same, 10.2, 2-10); 8.1.5 and
/// 8.1.6: "Copy statements are not supported by Pro*COBOL" (8.1.6, 2-14); 8.0.5: "only INCLUDEd files
/// are precompiled" (2-12). That holds with DECLARE_SECTION=YES and NO alike: the precompiler does not
/// read the entry either way. Items of a copybook which no SQL statement uses stay the compiler's.
///
/// Where the whole definition is in the program and only VALUE, the period or nothing is of the COPY, no page tells: the point USQ140.
/// Nor does one where REPLACE changes the text of an entry of the program: the point USR013.
pub(crate) fn refuse_host_variables_in_copybooks(model: &mut Model) {
    let mut found = Vec::new();
    for (id, p) in model.programs.iter().enumerate() {
        for r in &p.references {
            let Outcome::Resolved(t) = &r.outcome else { continue };
            let Definition::Item(item) = t.definition else { continue };
            if !is_host_variable(&r.node) {
                continue;
            }
            let unread = unread_of(model, t.program, item);
            // What the page forbids goes before what no page tells; of that each point is asked.
            let first = |is: &dyn Fn(How) -> bool| unread.iter().find(|(_, u)| is(u.how));
            let told = match first(&|h| !matches!(h, How::Goes | How::Rewritten)) {
                Some(forbidden) => vec![forbidden],
                None => [How::Goes, How::Rewritten].into_iter().filter_map(|how| first(&|h| h == how)).collect(),
            };
            found.extend(told.into_iter().map(|(other, u)| (id, r.node.clone(), said_of_unread(&r.name, other.as_deref(), u), u.how)));
        }
    }
    for (id, node, why, how) in found {
        let p = &mut model.programs[id];
        let decision = match how {
            How::Goes => registry().decide("USQ140", &p.settings.rules.unspecified),
            How::Rewritten => registry().decide("USR013", &p.settings.rules.unspecified),
            How::Copied | How::Written | How::Partly | How::ByCopybook => {
                p.refused.push((node, why));
                continue;
            }
        };
        if let Err(refusal) = decision.noted() {
            p.refused.push((node, refusal.with(&why)));
        }
    }
}

/// Host variables described with JUSTIFIED, which Pro*COBOL refuses up to release 11.2: "JUSTIFIED clause not allowed for host variable
/// ... A variable declared with a JUSTIFIED clause was used in a SQL statement or embedded PL/SQL block" (PCB-00214, Database Error
/// Messages 8.0.5 to 11.2). From 12.1 on it "non longer returns PCB-S-00214" (release notes of 12.1, bug 9266470), and the messages of
/// 1.8 do not have it (Oracle7 Server Messages 7.3, chapter 4).
///
/// The clause is that of the item's own entry; what an item has of a type or by SAME AS is written elsewhere. EXEC SQL VAR and ARRAYLEN
/// use no value of the item; the query of a cursor is sent by OPEN, which does not name its host variables. The name of a descriptor of
/// ANSI dynamic SQL "is a host variable" (Programmer's Guide 11.2, 10-2), with its colon; an SQLDA is none: a name behind DESCRIPTOR
/// without a colon, which is the node `descriptorName` itself, and in DESCRIBE ... INTO one with a colon too. An entry is told once in a
/// source, and not where it is refused already, as Pro*COBOL does not read the clause then.
pub(crate) fn refuse_justified_host_variables(model: &mut Model, options: &OracleOptions) {
    // 8.0.5 is 800.
    if !(800..1201).contains(&options.release) {
        return;
    }
    let item_of = |r: &crate::Reference| match &r.outcome {
        Outcome::Resolved(t) => match t.definition {
            Definition::Item(item) => Some((t.program, item)),
            _ => None,
        },
        _ => None,
    };
    let is_below = |node: &Tree, names: &[&str]| names.iter().any(|n| node.ancestor(n).is_some());
    // `:G.A` uses A: G, a reference of its own, only tells which.
    let is_qualifier = |node: &Rc<Tree>| {
        let name = node.parent().filter(|p| ["hostParameterName", "bareHostParameterName"].iter().any(|n| p.is_node_named(n)));
        name.is_some_and(|p| p.children_named("identifier").last().is_some_and(|last| !Rc::ptr_eq(last, node)))
    };
    let is_sqlda = |node: &Tree| node.is_node_named("descriptorName") || is_below(node, &["describeOracle", "describeInto"]);
    // The items to which EXEC SQL VAR gives a type, with the program in which it is: there, and in those within it, a group among them is
    // one value. VAR with CONVBUFSZ alone gives none.
    let gives_type = |r: &crate::Reference| r.node.ancestor("varStatement").is_some_and(|v| crate::syntax::first_below(&v, "externalDataType").is_some());
    let typed: HashSet<(usize, (usize, ItemId))> =
        model.programs.iter().enumerate().flat_map(|(id, p)| p.references.iter().filter(|r| gives_type(r) && !is_qualifier(&r.node)).filter_map(item_of).map(move |i| (id, i))).collect();
    let mut told: HashSet<(usize, ItemId)> = HashSet::new();
    let mut found = Vec::new();
    for (id, p) in model.programs.iter().enumerate() {
        for r in p.references.iter().filter(|r| is_host_variable(&r.node) && !is_qualifier(&r.node) && !is_below(&r.node, &["varStatement", "arraylenStatement"]) && !is_sqlda(&r.node)) {
            let Some((at, used)) = item_of(r) else { continue };
            let items = &model.programs[at].items;
            let has_type = |item: ItemId| std::iter::successors(Some(id), |&i| model.programs[i].parent).any(|i| typed.contains(&(i, (at, item))));
            let within = if has_type(used) { Vec::new() } else { values_of_group(items, used, options) };
            // A VARCHAR of two items of level 49 is one value; the clause is at its text.
            let with_text = |value: ItemId| std::iter::once(value).chain(text_of_varchar(&model.programs[at], value, options).filter(|_| !has_type(value)));
            for item in std::iter::once(used).chain(within).flat_map(with_text) {
                let is_justified = items[item].copy_of.is_none() && items[item].node.has_child("justifiedClause");
                if is_justified && !told.contains(&(at, item)) && !is_refused_unread(model, id, at, item) {
                    told.insert((at, item));
                    found.push((id, r.node.clone(), said_of_justified(items, item, (item != used).then_some(used), &statement_word(&r.node), options)));
                }
            }
        }
    }
    for (id, node, why) in found {
        model.programs[id].refused.push((node, why));
    }
}

/// The items one level below a group which are host variables of their own where the group is one: "the semantics of substituting the
/// group item with elementary items" (Programmer's Guide 11.2, 4-17), but not one which redefines another (2-13), and none of a VARCHAR,
/// whose two items are one value (4-21, 14-31).
fn values_of_group(items: &[crate::DataItem], group: ItemId, options: &OracleOptions) -> Vec<ItemId> {
    let children = &items[group].children;
    let is_varchar = match children[..] {
        [length, text] => {
            let both = |is: &dyn Fn(&crate::DataItem) -> bool| is(&items[length]) && is(&items[text]);
            both(&|i| i.is_varying_part()) || implicit_varchar(items, group, options).is_some()
        }
        _ => false,
    };
    children.iter().copied().filter(|&c| !is_varchar && items[c].redefines.is_none()).collect()
}

/// The length and the text of a group which is a VARCHAR by its two items of level 49: "nn data-name-1", nn from 01 to 48, only with
/// VARCHAR=YES (Programmer's Guide 11.2, 4-21, 14-31).
fn implicit_varchar(items: &[crate::DataItem], group: ItemId, options: &OracleOptions) -> Option<(ItemId, ItemId)> {
    match items[group].children[..] {
        [length, text] if options.varchar && items[group].level <= 48 && items[length].level == 49 && items[text].level == 49 => Some((length, text)),
        _ => None,
    }
}

/// The text of an [`implicit_varchar`] which the lowering takes as one but for JUSTIFIED: a length which is an integer, also USAGE INDEX and
/// SQL-CONTEXT, which are none for [`Program::is_number`], and a text of `PIC X` or `PIC A` which is no number, neither with OCCURS. Another is refused in every release, and so would be the group which the
/// message of PCB-00214 says to write.
fn text_of_varchar(program: &Program, group: ItemId, options: &OracleOptions) -> Option<ItemId> {
    let (length, text) = implicit_varchar(&program.items, group, options)?;
    let (l, t) = (&program.items[length], &program.items[text]);
    // The two usages of which `kind_with_any_characters` of the lowering makes an integer without asking `is_number`.
    let is_kept_as_integer = l.usage == Usage::Index || l.usage.sql_pseudo() == Some(SqlPseudo::Context);
    let is_integer = is_kept_as_integer
        || program.is_number(length)
            && !matches!(l.usage, Usage::Float | Usage::Double)
            && !l.blank_when_zero
            && l.picture.as_ref().is_none_or(|p| p.category != Category::ExternalFloat && p.scale == 0);
    let is_text = t.picture.as_ref().is_some_and(|p| matches!(p.category, Category::Alphanumeric | Category::Alphabetic)) && !program.is_number(text);
    (is_integer && is_text && l.occurs.is_none() && t.occurs.is_none()).then_some(text)
}

/// The first word of the statement of SQL in which a name is, in capitals: `EXECUTE` for a block, `DECLARE` for the query of a cursor.
/// `AT :db` and `FOR :n` stand before it.
fn statement_word(name: &Tree) -> String {
    let Some(exec) = name.ancestor("execSQLStatement") else { return "SQL".into() };
    let before: HashSet<*const cobaltite_core::data::Token> =
        ["atDatabase", "arrayRows"].iter().flat_map(|n| all_below(&exec, n)).flat_map(|n| n.tokens_after_preprocessing()).map(|t| Rc::as_ptr(&t)).collect();
    let words = exec.tokens_after_preprocessing();
    let mut words = words.iter().filter(|t| !t.has_tag(Tag::COMMENT) && !before.contains(&Rc::as_ptr(t))).map(|t| t.text().to_uppercase()).filter(|w| !w.trim().is_empty());
    words.find(|w| w != "EXEC" && w != "SQL").unwrap_or_else(|| "SQL".into())
}

/// Whether [`refuse_host_variables_in_copybooks`] refuses this item of `program` where the program `user` has it in a statement.
fn is_refused_unread(model: &Model, user: usize, program: usize, item: ItemId) -> bool {
    let policy = &model.programs[user].settings.rules.unspecified;
    unread_of(model, program, item).iter().any(|(_, u)| match u.how {
        How::Goes => matches!(registry().decide("USQ140", policy), Decision::Refuse(_)),
        How::Rewritten => matches!(registry().decide("USR013", policy), Decision::Refuse(_)),
        How::Copied | How::Written | How::Partly | How::ByCopybook => true,
    })
}

/// Why a host variable with JUSTIFIED is refused in this statement; `by_group`: the group which the statement names, if it is not the
/// item itself. What to do for a group is one for all: the COBOL REDEFINES clause gives a host variable (Programmer's Guide 11.2, 2-13).
fn said_of_justified(items: &[crate::DataItem], item: ItemId, by_group: Option<ItemId>, statement: &str, options: &OracleOptions) -> String {
    let (version, book) = book_of_pcb_00214(options);
    let name_of = |i: ItemId| items[i].name.as_deref().unwrap_or("FILLER");
    let name = name_of(item);
    let whole = items[item].parent.map_or_else(|| name.to_string(), |g| format!("{name} OF {}", name_of(g)));
    let what_to_do = match by_group {
        Some(group) => format!(
            "describe the storage of {} a second time without JUSTIFIED (REDEFINES; for a table or a record of a file see \
             docs/using/input/sqlca.md#justified-groups), and use that group in the SQL statement",
            name_of(group)
        ),
        None => format!(
            "use an item of its own without the clause in the SQL statement; MOVE {name} to it before a statement which reads it, and after one \
             which fills it MOVE its text to {name}, if there is a row and no NULL (docs/using/input/sqlca.md#justified-host-variables)"
        ),
    };
    format!(
        "{whole} cannot be a host variable of Pro*COBOL {version} in {statement}, as it is described with JUSTIFIED (PCB-00214, {book}; allowed from \
         12.1 on): {what_to_do}"
    )
}

/// The name of a release from 8.0.5 to 11.2, and the book which has PCB-00214 for it. Those of 10.1 and 11.1 do not have the number, but the
/// books before and after them do.
fn book_of_pcb_00214(options: &OracleOptions) -> (String, String) {
    let (major, minor) = (options.release / 100, options.release % 100);
    let version = match options.third_number {
        0 => format!("{major}.{minor}"),
        third => format!("{major}.{minor}.{third}"),
    };
    let book = match options.release {
        1001 => "Database Error Messages 9.2 and 10.2, before and after it".to_string(),
        1101 => "Database Error Messages 10.2 and 11.2, before and after it".to_string(),
        _ => format!("Database Error Messages {version}"),
    };
    (version, book)
}

/// What Pro*COBOL does not read of all that describes an item, each with the name of the entry if it is not that of the item: the
/// item, the groups which hold it, the items in it, for a level 66 those which it renames (all from the first to the last), the item
/// or type of SAME AS, TYPE and USAGE with what is in it, and the level 78 in its PICTURE or OCCURS. A level 66 or 88 below the item
/// is another name of what is there already or of a value; an item which it redefines describes only its place.
pub(crate) fn unread_of(model: &Model, program: usize, item: ItemId) -> Vec<(Option<String>, Unread)> {
    let is_in = |of: &Program, i: ItemId, group: ItemId| std::iter::successors(Some(i), |&j| of.items[j].parent).any(|j| j == group);
    let mut found = Vec::new();
    let mut seen: HashSet<(usize, ItemId)> = HashSet::new();
    let of = &model.programs[program];
    let mut next: Vec<(usize, ItemId)> = std::iter::successors(Some(item), |&i| of.items[i].parent).map(|i| (program, i)).collect();
    let above = next.clone();
    let renamed = of.items[item].renames;
    let below = |program: usize, group: ItemId| {
        let of = &model.programs[program];
        (0..of.items.len()).filter(move |&i| i != group && of.items[i].renames.is_none() && is_in(of, i, group)).map(move |i| (program, i))
    };
    next.extend(below(program, item));
    if let Some((from, to)) = of.items[item].renames {
        next.extend((from..of.items.len()).filter(|&i| i <= to || is_in(of, i, to)).filter(|&i| of.items[i].renames.is_none()).map(|i| (program, i)));
    }
    let mut sizes = Vec::new();
    let mut at = 0;
    while let Some(&(program, i)) = next.get(at) {
        at += 1;
        if !seen.insert((program, i)) {
            continue;
        }
        let of = &model.programs[program];
        let name = (i != item || program != next[0].0).then(|| of.items[i].name.clone().unwrap_or_else(|| "FILLER".into()));
        let entry = &of.items[i].node;
        found.extend(model.copies.unread(entry).into_iter().chain(model.copies.rewritten(entry)).map(|u| (name.clone(), u)));
        if renamed.is_none_or(|(_, last)| i == last || i == item) {
            found.extend(entries_changed(model, program, i, i == item || !above.contains(&(program, i)), above.contains(&(program, i))).into_iter().map(|u| (name.clone(), u)));
        }
        if let Some((of_type, kind)) = of.items[i].type_of {
            next.push((of_type, kind));
            next.extend(below(of_type, kind));
        }
        sizes.extend(names_of_sizes(model, program, i, true));
    }
    found.extend(unread_constants(model, sizes).into_iter().map(|(name, u)| (Some(name), u)));
    found
}

/// The changes of REPLACE by which other entries belong to an item than those which are written: it took or changed an entry in it, or
/// behind it with a higher level-number (`below`), or a group which held it (`above`). One for each kind of statement.
///
/// An entry which REPLACE writes into the item is one of those in it, and is asked for itself.
fn entries_changed(model: &Model, program: usize, item: ItemId, below: bool, above: bool) -> Vec<Unread> {
    let items = &model.programs[program].items;
    let place = |i: ItemId| model.copies.words_of(&items[i].node);
    let Some((from, to)) = place(item) else { return Vec::new() };
    let is_in = |i: ItemId, group: ItemId| std::iter::successors(items[i].parent, |&j| items[j].parent).any(|j| j == group);
    let level_of = |level: u32| if level == 77 { 1 } else { level };
    let level = level_of(items[item].level);
    // Up to the next entry which is not in it, or the end of its section.
    let next = (0..items.len()).filter(|&i| i != item && !is_in(i, item) && items[i].renames.is_none()).filter_map(place).map(|(at, _)| at).filter(|&at| at >= to).min();
    let end = next.into_iter().chain(model.copies.next_header(to)).min().unwrap_or(usize::MAX);
    let levels = |c: &Change| c.levels().into_iter().filter(|l| !matches!(l, 66 | 78 | 88)).map(level_of).collect::<Vec<u32>>();
    let mut found: Vec<Unread> = Vec::new();
    let mut take = |c: &Change| found.extend(Some(c.unread()).filter(|u| found.iter().all(|f| f.how != u.how)));
    'below: for change in model.copies.changes().iter().filter(|c| below && from < c.at && c.at <= end) {
        for l in levels(change) {
            if l <= level {
                break 'below;
            }
            take(change);
        }
    }
    if above && level > 1 {
        // From the group which holds it, or else from the entry before it.
        let begin = match items[item].parent {
            Some(group) => place(group).map(|(at, _)| at),
            None => (0..items.len()).filter_map(place).map(|(at, _)| at).filter(|&at| at < from).max(),
        };
        let begin = begin.unwrap_or(0);
        model.copies.changes().iter().filter(|c| begin < c.at && c.at <= from && levels(c).iter().any(|l| *l < level)).for_each(take);
    }
    found
}

/// The names in the PICTURE of an item which can be constants, and with `occurs` those in its OCCURS, with the program.
fn names_of_sizes(model: &Model, program: usize, item: ItemId, occurs: bool) -> Vec<(usize, String)> {
    let node = &model.programs[program].items[item].node;
    let text = |clause: &str| -> String { all_below(node, clause).iter().flat_map(|c| c.tokens_after_preprocessing()).map(|t| t.text().to_uppercase()).collect() };
    // In a PICTURE a name stands in parentheses, as in `X(MAX-LEN)`: the X before them is a symbol.
    let picture = text("pictureClause");
    let mut names: Vec<String> = picture.split('(').skip(1).filter_map(|p| p.split(')').next()).flat_map(words_of).collect();
    if occurs {
        names.extend(words_of(&text("occursClause")));
    }
    names.into_iter().map(|n| (program, n)).collect()
}

/// The words of a text in which a name can be.
fn words_of(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric() && c != '-' && c != '_').filter(|w| !w.is_empty()).map(str::to_uppercase).collect()
}

/// What Pro*COBOL does not read of the level 78 with these names, of the program or GLOBAL of one around it: their entries, those of the
/// constants which their values name, and so on, each with its name. One walk, in which each constant is looked at once.
///
/// Of an item after LENGTH OF, SIZE OF or START OF only its own entry and those of the items in it are asked, not what describes these:
/// no type, no constant of a PICTURE, no group above. So the walk never comes back to an item.
fn unread_constants(model: &Model, names: Vec<(usize, String)>) -> Vec<(String, Unread)> {
    let mut found = Vec::new();
    let mut seen: HashSet<(usize, String)> = HashSet::new();
    let mut next = std::collections::VecDeque::from(names);
    while let Some((program, name)) = next.pop_front() {
        let around = std::iter::successors(Some(program), |&p| model.programs[p].parent);
        let Some((at, constant)) = around.flat_map(|p| model.programs[p].constants.iter().map(move |c| (p, c))).find(|(p, c)| c.name.eq_ignore_ascii_case(&name) && (*p == program || c.global)) else {
            continue;
        };
        if !seen.insert((at, name)) {
            continue;
        }
        let unread: Vec<Unread> = model.copies.unread(&constant.node).into_iter().chain(model.copies.rewritten(&constant.node)).collect();
        if !unread.is_empty() {
            found.extend(unread.into_iter().map(|u| (constant.name.clone(), u)));
            continue;
        }
        // `78 MAX-LEN VALUE BASE-LEN + 1.`, `78 MAX-LEN VALUE LENGTH OF A OF G.`; a literal is no name.
        let is_literal = |t: &TokenRef| t.has_tag(Tag::STRING);
        let text: String = constant.node.tokens_after_preprocessing().iter().filter(|t| !t.has_tag(Tag::COMMENT)).map(|t| if is_literal(t) { "0" } else { t.text() }.to_string()).collect();
        let mut words = words_of(&text).into_iter().peekable();
        while let Some(word) = words.next() {
            if !matches!(word.as_str(), "LENGTH" | "SIZE" | "START") {
                next.push_back((at, word));
                continue;
            }
            words.next_if(|w| w == "OF");
            let Some(mut reference) = words.next() else { break };
            while let Some(of) = words.next_if(|w| w == "OF" || w == "IN") {
                reference = format!("{reference} {of} {}", words.next().unwrap_or_default());
            }
            let of = &model.programs[at];
            let Some(item) = crate::constant_expressions::item_named(of, &reference) else { continue };
            let is_in = |i: ItemId| std::iter::successors(Some(i), |&j| of.items[j].parent).any(|j| j == item);
            for i in (0..of.items.len()).filter(|&i| i == item || of.items[i].renames.is_none() && is_in(i)) {
                let entry = &of.items[i].node;
                let unread = model.copies.unread(entry).filter(|u| u.how != How::Goes).into_iter().chain(model.copies.rewritten_but_value(entry));
                let unread = unread.chain(if i == item { entries_changed(model, at, i, true, false) } else { Vec::new() });
                found.extend(unread.map(|u| (of.items[i].name.clone().unwrap_or_else(|| "FILLER".into()), u)));
            }
        }
    }
    found
}

/// Why a host variable is refused of which Pro*COBOL does not read all; `other`: the group which holds it or the item in it whose
/// entry that is, if it is not its own.
fn said_of_unread(name: &str, other: Option<&str>, unread: &Unread) -> String {
    let at = unread.place();
    if matches!(unread.how, How::Rewritten | How::ByCopybook) {
        let entry = match (unread.is_of_entries, other) {
            (true, None) => format!("of which REPLACE changes the entries, at {at}"),
            (true, Some(o)) => format!("as REPLACE changes the entries of {o}, at {at}"),
            (false, None) => format!("whose entry is changed by REPLACE, at {at}"),
            (false, Some(o)) => format!("as the entry of {o} is changed by REPLACE, at {at}"),
        };
        return match unread.how {
            How::ByCopybook => format!(
                "not supported: the host variable {name}, {entry}, which Pro*COBOL does not read: \"Copy statements are not parsed by Pro*COBOL\" \
                 (Programmer's Guide 26, 2.2.8, GUID-0499C071; 10.2, 2-10); {AGAINST_REPLACE_OF_COPYBOOK}"
            ),
            _ => format!(
                "not supported: the host variable {name}, {entry}, and no page tells whether Pro*COBOL reads it before or \
                 after that; write the text as it is to be, or end the REPLACE before it with REPLACE OFF"
            ),
        };
    }
    let entry = other.map_or("whose entry".to_string(), |o| format!("as the entry of {o}"));
    let word = || unread.copied_word();
    let how = match unread.how {
        How::Copied if other.is_none() => format!("declared in a copybook of COPY ({})", word()),
        How::Copied => format!("{entry} is in a copybook of COPY ({})", word()),
        How::Written => format!("{entry} is written by {at}"),
        How::Partly => format!("{entry} is partly in {at}"),
        How::Goes | How::Rewritten | How::ByCopybook => format!("{entry} has its definition in the program and goes on in {at}"),
    };
    let open = if unread.how == How::Goes { format!(", and no page tells whether it then takes {name}") } else { String::new() };
    format!(
        "not supported: the host variable {name}, {how}, which Pro*COBOL does not read{open}: \
         \"Copy statements are not parsed by Pro*COBOL. Therefore, files included with the COPY command should not contain \
         definitions of Host variables\" (Programmer's Guide 26, 2.2.8, GUID-0499C071; 10.2, 2-10); write the whole of it, \
         with the groups which hold it, the items in it and what else describes it, in the program or in a member of EXEC SQL INCLUDE"
    )
}

/// Why a statement of SQL with `q'...'` or `nq'...'` is refused, with or without strict mode.
pub const Q_QUOTES: &str = "not supported: q'...' and nq'...' in EXEC SQL. \
     No guide says how the precompiler reads them: they are not in the Programmer's Guides of Pro*COBOL \
     1.8 and 8.0.5 to 26 (PDF and HTML, English and Japanese), their release notes and Getting Started, \
     nor in the Pro*C/C++ Programmer's Guide 19, searched for q'[, q'{, q'(, q'<, q'!, nq', \
     \"quoting mechanism\" and \"alternative quoting\". \
     PL/SQL has them from 10.1 (2-6 of the PL/SQL User's Guide and Reference 10.1).";

/// The statements of SQL with a literal `q'...'` or `nq'...'`: Q or NQ right before a quote. The
/// tokens of a COBOL source split such a literal at each quote of the text in it, so what follows
/// is not to be relied on; the statement is refused, not read. Those of a nested program are its own.
pub(crate) fn refuse_q_quotes(model: &mut Model) {
    let programs: HashSet<*const Tree> = model.programs.iter().map(|p| Rc::as_ptr(&p.node)).collect();
    for p in &mut model.programs {
        let mut found = Vec::new();
        let mut stack = vec![p.node.clone()];
        while let Some(node) = stack.pop() {
            if !Rc::ptr_eq(&node, &p.node) && programs.contains(&Rc::as_ptr(&node)) {
                continue;
            }
            if node.is_node_named("execSQLStatement") {
                if node.tokens().windows(2).any(|w| is_q_quote(&w[0], &w[1])) {
                    found.push(node);
                }
                continue;
            }
            stack.extend(node.children().into_iter().rev());
        }
        p.refused.extend(found.into_iter().map(|n| (n, Q_QUOTES.to_string())));
    }
}

/// Whether a word Q or NQ is right before a string in apostrophes, with nothing between.
fn is_q_quote(word: &TokenRef, string: &TokenRef) -> bool {
    matches!(word.text().to_ascii_uppercase().as_str(), "Q" | "NQ")
        && string.has_tag(Tag::STRING)
        && string.text().starts_with('\'')
        && i32::try_from(word.len()).is_ok_and(|n| word.start().position_in_file + n == string.start().position_in_file)
}

/// The paragraph of a WHENEVER which an SQL statement can go to after it: its name, whether it is
/// performed (DO PERFORM), the condition, and the `hostLabel` of the WHENEVER.
pub(crate) type WheneverTarget = (String, bool, String, Rc<Tree>);

/// The paragraphs which each SQL statement can go to after it because of a WHENEVER, by the
/// pointer of the statement, with whether it performs them (DO PERFORM) and the condition. Pro*COBOL's WHENEVER
/// holds to the end of the source file, across program units (Pro*COBOL Programmer's Guide
/// 10.2, 8-15, E-69).
pub(crate) fn whenevers(tree: &Rc<Tree>) -> HashMap<*const Tree, Vec<WheneverTarget>> {
    type Out = HashMap<*const Tree, Vec<WheneverTarget>>;
    fn walk(node: &Rc<Tree>, now: &mut HashMap<String, Option<(String, bool, Rc<Tree>)>>, out: &mut Out) {
        for c in node.children() {
            if c.is_node_named("execSQLStatement") {
                let text = crate::syntax::text_of(&c).to_uppercase();
                let words: Vec<&str> = text.split(|c: char| c.is_whitespace() || c == ':').filter(|w| !w.is_empty()).collect();
                match words.get(2..).unwrap_or_default() {
                    ["WHENEVER", rest @ ..] => {
                        // PERFORM without DO: WHENEVER of OpenESQL (Visual COBOL 11.0).
                        let is_action = |w: &&&str| matches!(**w, "GO" | "GOTO" | "CONTINUE" | "STOP" | "DO" | "PERFORM");
                        let condition = rest.iter().take_while(|w| !is_action(w)).copied().collect::<Vec<_>>().join(" ");
                        // NOTFOUND of Pro*COBOL (G E-68).
                        let condition = if condition == "NOTFOUND" { "NOT FOUND".to_string() } else { condition };
                        let action = rest.iter().find(is_action).copied();
                        let performs = (action == Some("DO") && rest.contains(&"PERFORM")) || action == Some("PERFORM");
                        // STOP and DO CALL go to no paragraph.
                        let label = c.descendant(&["sqlStatement", "wheneverStatement"]).and_then(|w| w.child_named("hostLabel"));
                        let value = if matches!(action, Some("GO" | "GOTO")) || performs {
                            label.map(|l| (crate::syntax::text_of(&l).trim().to_uppercase(), performs, l))
                        } else {
                            None
                        };
                        now.insert(condition, value);
                    }
                    _ => {
                        let mut targets: Vec<WheneverTarget> = now
                            .iter()
                            .filter_map(|(c, v)| v.as_ref().map(|(l, p, node)| (l.clone(), *p, c.clone(), node.clone())))
                            .collect();
                        targets.sort_by(|a, b| (&a.0, a.1, &a.2).cmp(&(&b.0, b.1, &b.2)));
                        out.insert(Rc::as_ptr(&c), targets);
                    }
                }
                continue;
            }
            walk(&c, now, out);
        }
    }
    let mut out = HashMap::new();
    walk(tree, &mut HashMap::new(), &mut out);
    out
}

/// Why a WHENEVER of Pro*COBOL whose paragraph is not in the program of a statement in its scope is
/// refused before the run. Pro*COBOL generates a plain PERFORM or GO TO there: DO PERFORM "transfers control
/// to a COBOL section or paragraph" (Programmer's Guide 26, GUID-97E271FE; 19c 8.3.8.8, 8-14), GOTO "branches to the
/// specified paragraph or section" (GUID-3BA38460; 8.3.8.9, 8-14), and "the usual
/// rules for PERFORMing a paragraph or section apply" (GUID-CA276F71; 19c 8.3.9.1, 8-15). Pro*COBOL has no
/// message for an unknown label (Error Messages 9.2 and 11.2, PCB), so the COBOL compiler reports it: COBCH0348
/// "Procedure name ... undeclared" (Visual COBOL 12.0 Messages, ovb1742952362934; SE 4.0 SP2 emsynt 0348), and
/// a serious error is one for which "the compiler will not generate code unless corrected" (SE 4.0 SP2
/// emsynt). An option to defer the refusal to the run was considered and rejected (user, 2026-12-22): no
/// compiler accepts such a program.
pub fn missing_whenever_target(name: &str, performs: bool) -> String {
    let how = if performs {
        "WHENEVER ... DO PERFORM is a PERFORM of a section or paragraph of this program, to which \"the usual rules \
         for PERFORMing a paragraph or section apply\" (Pro*COBOL Programmer's Guide 26, GUID-CA276F71)"
    } else {
        "WHENEVER ... GOTO \"branches to the specified paragraph or section\" of this program (Pro*COBOL Programmer's Guide \
         26, GUID-3BA38460)"
    };
    format!(
        "{name} is not defined: {how}, and the COBOL compiler refuses a procedure name which is not declared \
         (COBCH0348, Visual COBOL 12.0 Messages, ovb1742952362934) as a serious error, for which it generates no \
         code; define the section or paragraph {name} in this program"
    )
}

/// The SQL statements which only tell the precompiler something: nothing is executed for them, so no
/// WHENEVER acts after them. cobaltite_ir skips them; [`whenever_acts_after`] uses the same list.
pub const DECLARATIONS: [&str; 8] = [
    "wheneverStatement",
    "declareCursorStatement",
    "declareTableStatement",
    "declareSectionStatement",
    "declareDatabaseStatement",
    "declareStatementStatement",
    "varStatement",
    "arraylenStatement",
];

/// Whether the statement of an `sqlStatement` is one of [`DECLARATIONS`].
pub fn is_declaration(statement: &Tree) -> bool {
    DECLARATIONS.iter().any(|n| statement.is_node_named(n))
}

/// Whether a WHENEVER in effect acts after this EXEC SQL statement of the procedure division, as
/// cobaltite_ir lowers it: not after [`DECLARATIONS`], nor after CONTEXT USE, which is a directive that
/// only names the runtime context (Pro*COBOL Programmer's Guide 10.2, 12-6, E-15).
pub fn whenever_acts_after(exec: &Tree) -> bool {
    let Some(sql) = exec.child_named("sqlStatement") else { return false };
    // As cobaltite_ir finds it: the first part which is a node, other than AT, a directive or empty text.
    let is_part = |c: &Rc<Tree>| c.is_node() && !["atDatabase", "directive"].iter().any(|n| c.is_node_named(n)) && !(c.is_node_named("unknown") && crate::syntax::text_of(c).is_empty());
    let statement = sql.children().into_iter().find(is_part);
    statement.is_some_and(|s| !is_declaration(&s) && !s.has_child("contextUse"))
}

/// `check` reports what the run refuses (cobaltite_ir): a WHENEVER ... DO PERFORM or GOTO whose paragraph
/// is not in the program of an SQL statement in its scope, once for each program and WHENEVER, at its label
/// as the run does, with the text of [`missing_whenever_target`] (Programmer's Guide 26, GUID-CA276F71,
/// GUID-3BA38460; COBCH0348, ovb1742952362934). Without a statement in its scope there is no PERFORM
/// (12.2, 8-14), and nothing is reported.
pub(crate) fn check_whenever_targets(model: &mut Model, all: &HashMap<*const Tree, Vec<WheneverTarget>>) {
    let programs: HashSet<*const Tree> = model.programs.iter().map(|p| Rc::as_ptr(&p.node)).collect();
    for p in &mut model.programs {
        let mut reported = HashSet::new();
        let mut found = Vec::new();
        let mut stack = vec![p.node.clone()];
        while let Some(node) = stack.pop() {
            let is_other = !Rc::ptr_eq(&node, &p.node) && programs.contains(&Rc::as_ptr(&node));
            // Only statements of the procedure division are executed (cobaltite_ir), as BEGIN DECLARE SECTION is not.
            if is_other || ["identificationDivision", "environmentDivision", "dataDivision"].iter().any(|d| node.is_node_named(d)) {
                continue;
            }
            if node.is_node_named("execSQLStatement") {
                let acts = whenever_acts_after(&node);
                for (label, performs, _, at) in all.get(&Rc::as_ptr(&node)).into_iter().flatten().filter(|_| acts) {
                    if !p.procedures.iter().any(|x| x.name == *label) && reported.insert(Rc::as_ptr(at)) {
                        found.push((at.clone(), missing_whenever_target(label, *performs)));
                    }
                }
                continue;
            }
            stack.extend(node.children().into_iter().rev());
        }
        // As for other names (resolve.rs): with text which was not understood it may be there.
        let complete = p.gaps.is_empty();
        for (node, text) in found {
            let (certainty, text) = if complete {
                (Certainty::Sure, text)
            } else {
                (Certainty::Unsure, format!("{text} (it may be in a copybook or other text which was not understood)"))
            };
            p.issue(certainty, crate::ids::NAMES_NO_PROCEDURE, &node, text);
        }
    }
}

/// With NESTED=YES, the default, the SQLCA which EXEC SQL INCLUDE gives is GLOBAL, so that the
/// programs in the one which includes it have it too; "This also applies to SQLDA and ORACA"
/// (Pro*COBOL Programmer's Guide 10.2, 2-17, 14-23). Such a record is one which comes from a file
/// other than the source of its program, whose name starts with its own: SQLCA, ORACA, SQLDA.
/// One which the program declares itself is as it is written.
pub(crate) fn included_areas(model: &mut Model, options: &OracleOptions) {
    if !options.nested {
        return;
    }
    let file = |node: &Tree| node.start_position().and_then(|p| p.resource().cloned());
    for p in &mut model.programs {
        let own = file(&p.node);
        for item in p.items.iter_mut().filter(|i| i.parent.is_none()) {
            let Some(name) = item.name.as_deref().filter(|n| ["SQLCA", "ORACA", "SQLDA"].contains(n)) else { continue };
            let Some(from) = file(&item.node).filter(|f| Some(f) != own.as_ref()) else { continue };
            let stem = std::path::Path::new(&*from).file_name().map(|f| f.to_string_lossy().to_uppercase()).unwrap_or_default();
            if stem.starts_with(name) {
                item.global = true;
            }
        }
    }
}

/// COMP5=YES: "All COMP data items (if they are potential host variables) are converted to COMP-5" and "All data items
/// generated by the precompiler will be declared as COMP-5" (Getting Started for Windows 10.2, A96113-04, 2-2), the NAME-LEN
/// of VARYING. COMP-4 (README of 11.1, E05740-04, 453141) and BINARY (Visual COBOL 12.0, znh1742952511316) are converted
/// too. So the program is compiled as if they were written COMP-5, in each section:
///
/// - with DECLARE_SECTION=NO each declaration can be a host variable, with YES only one in a Declare Section (Programmer's
///   Guide 26, 14.8.12, 2.3.2; 10.2, 2-14; of this conversion the same: wsr1742952511382);
/// - the NAME-LEN of VARYING also outside a Declare Section, as the sentence on what the precompiler generates has no limit;
/// - not an item whose USAGE is written in a copybook of COPY or in its REPLACING: "Copy statements are not parsed by Pro*COBOL" (26,
///   2.2.8, GUID-0499C071);
/// - what SQLLIB writes is the point UDT053: the SQLCA, the ORACA, and outside a Declare Section the SQLCODE which is a status
///   variable (10.2, Table 8-5 on 8-28) and the descriptors of dynamic SQL Method 4 (Figure 11-1). "all COMP, BINARY or COMP-4
///   data items" (wsr1742952511382) has them, but "If you are using the comp5=yes Oracle directive, you must set the COBSQL
///   directive MAKESYN to convert the COMP items in the SQLCA to COMP-5" (cpe1742952510998) leaves them. They are COMP-5 where the
///   point is accepted; else they stay COMP, and [`refuse_bytes_of_areas`] refuses a program which uses their bytes. With COBSQL,
///   of which that page is, they stay COMP.
///
/// The point USQ141: the precompiler changes the entry which it reads. So it is asked where it does not read all of the entry with the
/// USAGE, of the entry of the item below it, or of a level 78 in its PICTURE; also for VARYING, whose NAME-LEN it makes. An item which
/// begins in a copybook takes the USAGE of its group. That a group above is not read is no question here, only for a host variable.
/// Where REPLACE changes the text of one of these entries in the program, it is the point USR013.
///
/// Refused: a scaled item, of which the pages do not say the same, and one which is COMP in the source but has another
/// USAGE by a directive or a number of bytes.
///
/// The result has, for each program, the items of which the point decides.
pub(crate) fn native_binaries(model: &mut Model, options: &OracleOptions) -> Vec<HashSet<ItemId>> {
    let mut open: Vec<HashSet<ItemId>> = vec![HashSet::new(); model.programs.len()];
    if !options.comp5 {
        return open;
    }
    // What is not read of the level 78 in the PICTURE of each item.
    let constants: Vec<HashMap<ItemId, Vec<(String, Unread)>>> = (0..model.programs.len())
        .map(|p| (0..model.programs[p].items.len()).map(|i| (i, unread_constants(model, names_of_sizes(model, p, i, false)))).filter(|(_, c)| !c.is_empty()).collect())
        .collect();
    for ((p, open), constants) in model.programs.iter_mut().zip(&mut open).zip(&constants) {
        let declared = in_declare_section(p);
        let outside = |id: ItemId| options.declare_section && !declared.contains(&id);
        let is_native = matches!(registry().decide("UDT053", &p.settings.rules.unspecified), Decision::Accept { .. });
        let is_in = |id: ItemId, group: ItemId| std::iter::successors(Some(id), |&i| p.items[i].parent).any(|i| i == group);
        let named = |name: &str| p.items.iter().position(|i| i.parent.is_none() && i.name.as_deref() == Some(name));
        // With MODE=ORACLE and ANSI13 the status is only in the SQLCA (10.2, 2-20); ASSUME_SQLCODE: Table 8-6 on 8-29.
        let status = named("SQLCODE").filter(|&code| {
            let is_state = outside(code) && named("SQLSTATE").is_some_and(|state| !outside(state));
            matches!(options.mode, Mode::Ansi | Mode::Ansi14) && (options.assume_sqlcode || !is_state)
        });
        // The descriptors: the groups with SQLDNUM and SQLDFND, whatever their names, such as SELDSC and BNDDSC.
        let all = |name: &'static str| p.items.iter().enumerate().filter(move |(_, i)| i.name.as_deref() == Some(name)).map(|(id, _)| id);
        let descriptors = all("SQLDNUM").filter_map(|n| std::iter::successors(p.items[n].parent, |&i| p.items[i].parent).find(|&g| all("SQLDFND").any(|f| is_in(f, g))));
        let areas: Vec<ItemId> = [named("SQLCA"), named("ORACA")].into_iter().flatten().collect();
        let of_sqllib: Vec<ItemId> = status.into_iter().chain(descriptors).collect();
        let mut native: Vec<ItemId> = Vec::new();
        // The items with such a USAGE of which Pro*COBOL does not read what it would change or need, why, and how it is not
        // read: `Goes` stands for all which are of a COPY.
        let mut partly: Vec<(ItemId, String, How)> = Vec::new();
        let (mut scaled, mut other): (Option<ItemId>, Option<ItemId>) = (None, None);
        for (id, item) in p.items.iter().enumerate().filter(|(_, i)| i.renames.is_none()) {
            let up = || std::iter::successors(Some(id), |&i| p.items[i].parent);
            // Where its USAGE is written: at the item, or at the nearest group which has one.
            let clause = match item.is_varying_part() {
                // Its node is the PICTURE clause; the entry is that of the item with VARYING.
                true => item.parent.map(|v| (v, item.node.clone())).filter(|_| item.usage == Usage::Binary),
                false => up().find_map(|i| Some((i, p.items[i].node.child_named("usageClause")?))).filter(|(_, c)| {
                    let operand = crate::syntax::first_below(c, "usageOperand").map(|u| crate::syntax::name_of(&u)).unwrap_or_default();
                    let word = operand.split('(').next().unwrap_or_default().trim();
                    matches!(word, "COMP" | "COMPUTATIONAL" | "COMP-4" | "COMPUTATIONAL-4" | "BINARY")
                }),
            };
            let Some((written, _)) = clause.filter(|(_, c)| !model.copies.begin(c)) else { continue };
            // An item in a Declare Section is a host variable, but the SQLCA and the ORACA have their own sentence there too.
            let in_area = !item.is_varying_part() && up().any(|i| areas.contains(&i) || of_sqllib.contains(&i) && !declared.contains(&id));
            if (outside(id) && !item.is_varying_part() && !in_area) || (in_area && p.settings.cobsql.is_some()) {
                continue;
            }
            if item.usage == Usage::NativeBinary {
                // MAKESYN "COMP-5" = "COMP" has made it COMP-5 already.
            } else if item.usage != Usage::Binary || item.usage_bytes.is_some() {
                other.get_or_insert(id);
            } else if item.picture.as_ref().is_some_and(|picture| picture.scale != 0) {
                scaled.get_or_insert(id);
            } else {
                if in_area {
                    open.insert(id);
                }
                if !in_area {
                    let of_entry = |i: ItemId| model.copies.unread(&p.items[i].node).map(|u| (i, u));
                    let own = of_entry(id).filter(|_| !item.is_varying_part());
                    // An item which begins in a copybook takes the USAGE of its group, whose entry is changed.
                    let is_of_copybook = own.as_ref().is_some_and(|(_, u)| matches!(u.how, How::Copied | How::Written));
                    // The PICTURE of a length is that of the item with VARYING.
                    let described = if item.is_varying_part() { written } else { id };
                    let is_replace = |u: &Unread| matches!(u.how, How::Rewritten | How::ByCopybook);
                    let named = || constants.get(&described).filter(|_| !is_of_copybook).into_iter().flatten();
                    let copied = match of_entry(written).or(own.filter(|_| !is_of_copybook)) {
                        Some((i, u)) => Some((i, format!("whose entry is partly in {}", u.place()), How::Goes)),
                        None => named().find(|(_, u)| !is_replace(u)).map(|(name, u)| (described, format!("whose PICTURE needs {name}, which is in {}", u.place()), How::Goes)),
                    };
                    // REPLACE over the text of the program, but for a VALUE, which changes neither the size nor the USAGE.
                    let changed = |i: ItemId| model.copies.rewritten_but_value(&p.items[i].node).into_iter().map(move |u| (i, format!("whose entry is changed by REPLACE, at {}", u.place()), u.how));
                    let own = changed(id).filter(|_| !item.is_varying_part());
                    let needed = named().filter(|(_, u)| is_replace(u));
                    let needed = needed.map(|(name, u)| (described, format!("whose PICTURE needs {name}, whose entry is changed by REPLACE, at {}", u.place()), u.how));
                    let rewritten: Vec<_> = changed(written).chain(own).chain(needed).collect();
                    for doubt in copied.into_iter().chain(rewritten) {
                        // One for each item and kind.
                        if !partly.iter().any(|(j, _, how)| (doubt.0, doubt.2) == (*j, *how)) {
                            partly.push(doubt);
                        }
                    }
                }
                if !in_area || is_native {
                    native.push(id);
                }
            }
        }
        for id in native {
            p.items[id].usage = Usage::NativeBinary;
        }
        let name = |id: ItemId| p.items[id].name.clone().unwrap_or_else(|| "FILLER".into());
        let mut refused = Vec::new();
        if let Some(id) = scaled {
            refused.push((p.items[id].node.clone(), format!(
                "not supported: {}, a scaled item of USAGE COMP, COMP-4 or BINARY, with COMP5=YES of Pro*COBOL, which converts \"All COMP data items (if they are \
                 potential host variables)\" to COMP-5 (Getting Started for Windows 10.2, A96113-04, 2-2): such a number is none, as \"scaled binary numbers are not \
                 supported\" (Programmer's Guide 10.2, 4-13), but Micro Focus writes that Oracle converts \"all COMP, BINARY or COMP-4 data items\" (Visual COBOL 12.0, \
                 wsr1742952511382); declare it COMP-5, or in a copybook of COPY, which Pro*COBOL does not read",
                name(id)
            )));
        }
        if let Some(id) = other {
            refused.push((p.items[id].node.clone(), format!(
                "not supported: {}, whose USAGE COMP, COMP-4 or BINARY a directive or a number of bytes makes another one, with COMP5=YES of Pro*COBOL, which converts \
                 COMP to COMP-5 (Getting Started for Windows 10.2, A96113-04, 2-2), as no page tells what it writes for such an item",
                name(id)
            )));
        }
        const CONVERTS: &str = "with COMP5=YES of Pro*COBOL, which converts \"All COMP data items (if they are potential host variables)\" to COMP-5 (Getting Started \
             for Windows 10.2, A96113-04, 2-2), or \"all COMP, BINARY or COMP-4 data items\" (Visual COBOL 12.0, wsr1742952511382)";
        const BEFORE_OR_AFTER: &str = "no page tells whether it reads the entry before or after REPLACE; write the entry as it is to be, or end the REPLACE before it with REPLACE OFF";
        const NOT_PARSED: &str = "it does not parse COPY (Programmer's Guide 26, 2.2.8, GUID-0499C071)";
        for (id, why, how) in partly {
            let kind = if p.items[id].children.iter().any(|&c| p.items[c].is_varying_part()) { "an item with VARYING, which has a binary length, and" } else { "a binary item" };
            let open = match how {
                How::Rewritten => BEFORE_OR_AFTER.to_string(),
                How::ByCopybook => format!("{NOT_PARSED}, and so does not see a REPLACE statement there; {AGAINST_REPLACE_OF_COPYBOOK}"),
                _ => format!("{NOT_PARSED}, and no page tells whether it changes an entry of which it does not read all; write the whole of it in the program or in a member of EXEC SQL INCLUDE"),
            };
            let place = format!("not supported: {}, {kind} {why}, {CONVERTS}: {open}, or declare the item COMP-5", name(id));
            let decision = match how {
                How::Rewritten => registry().decide("USR013", &p.settings.rules.unspecified),
                How::ByCopybook => {
                    refused.push((p.items[id].node.clone(), place));
                    continue;
                }
                _ => registry().decide("USQ141", &p.settings.rules.unspecified),
            };
            if let Err(refusal) = decision.noted() {
                refused.push((p.items[id].node.clone(), refusal.with(&place)));
            }
        }
        // A binary USAGE which REPLACE takes away: the item has another one now, or is not there.
        for change in binary_taken(&model.copies, p, options.declare_section) {
            let unread = change.unread();
            let what = format!("not supported: a binary item, whose USAGE is changed by REPLACE, at {}, {CONVERTS}", unread.place());
            let node = data_division(p).unwrap_or_else(|| p.node.clone());
            if unread.how == How::ByCopybook {
                refused.push((node, format!("{what}: {NOT_PARSED}, and so does not see a REPLACE statement there; {AGAINST_REPLACE_OF_COPYBOOK}")));
            } else if let Err(refusal) = registry().decide("USR013", &p.settings.rules.unspecified).noted() {
                refused.push((node, refusal.with(&format!("{what}: {BEFORE_OR_AFTER}"))));
            }
        }
        p.refused.extend(refused);
    }
    open
}

/// The data division of the program itself, not of one in it.
fn data_division(p: &Program) -> Option<Rc<Tree>> {
    p.node.child_named("dataDivision").or_else(|| p.node.child_named("programDefinition")?.child_named("dataDivision"))
}

/// The changes of REPLACE in the data division of a program by which a binary USAGE is not there any more which COMP5=YES converts in the
/// text as it is written; with `declared` only those in a Declare Section. Not one which writes a binary USAGE, whose item is asked for
/// itself, nor COMP-5 for the USAGE alone, which gives COMP-5 either way.
fn binary_taken<'a>(copies: &'a SourceStatements, p: &Program, declared: bool) -> Vec<&'a Change> {
    let Some(division) = data_division(p) else { return Vec::new() };
    let is_binary = |w: &String| matches!(w.trim_end_matches('.'), "COMP" | "COMPUTATIONAL" | "COMP-4" | "COMPUTATIONAL-4" | "BINARY");
    let usage = |words: &[String]| words.iter().map(|w| w.trim_end_matches('.').to_string()).filter(|w| !matches!(w.as_str(), "" | "USAGE" | "IS")).collect::<Vec<_>>();
    let mut sections = Vec::new();
    for statement in all_below(&division, "declareSectionStatement") {
        let begins = statement.start_token().is_some_and(|t| t.text().eq_ignore_ascii_case("BEGIN"));
        sections.extend(copies.words_of(&statement).map(|(at, _)| (at, begins)));
    }
    let is_declared = |c: &Change| sections.iter().rev().find(|(at, _)| *at < c.at).is_some_and(|(_, begins)| *begins);
    let taken = |c: &&Change| {
        let to_native = matches!((&usage(&c.taken)[..], &usage(&c.gives)[..]), ([_], [n]) if matches!(n.as_str(), "COMP-5" | "COMPUTATIONAL-5"));
        c.taken.iter().any(is_binary) && !c.gives.iter().any(is_binary) && !to_native
    };
    let Some((from, to)) = copies.words_of(&division) else { return Vec::new() };
    copies.changes().iter().filter(|c| from < c.at && c.at <= to).filter(taken).filter(|c| !declared || is_declared(c)).collect()
}

/// The point UDT053, where the bytes of the items `open` count, those which [`native_binaries`] gives for each program: a group
/// which holds one, also in CALL, a redefinition, a reference modification, an argument of CALL and the like, a record of a
/// file, and an EXTERNAL one, and as a parameter of WHENEVER ... DO CALL. What uses only their values, such as `IF SQLCODE = 0`, gives the same in COMP and in COMP-5.
pub(crate) fn refuse_bytes_of_areas(model: &mut Model, open: &[HashSet<ItemId>]) {
    if open.iter().all(|o| o.is_empty()) {
        return;
    }
    for id in 0..model.programs.len() {
        let Some((node, what)) = first_use_of_bytes(model, id, open) else { continue };
        let p = &mut model.programs[id];
        let place = format!(
            "not supported: {what}, as no page settles whether COMP5=YES of Pro*COBOL makes the COMP items which SQLLIB writes (SQLCA, ORACA, SQLDA, SQLCODE) COMP-5, \
             in another order of the bytes (Visual COBOL 12.0, wsr1742952511382 and cpe1742952510998); their values can be used; include sqlca5.cob, oraca5.cob or \
             sqlda5.cob, whose items are COMP-5, declare the items COMP-5, or set the directive MAKESYN \"COMP-5\" = \"COMP\""
        );
        if let Err(refusal) = registry().decide("UDT053", &p.settings.rules.unspecified).noted() {
            p.refused.push((node, refusal.with(&place)));
        }
    }
}

/// The first place of a program where the bytes of an item of `open` count, and what is used there.
fn first_use_of_bytes(model: &Model, id: usize, open: &[HashSet<ItemId>]) -> Option<(Rc<Tree>, String)> {
    let p = &model.programs[id];
    let name = |program: usize, item: ItemId| model.programs[program].items[item].name.clone().unwrap_or_else(|| "FILLER".into());
    // The first of the items which redefine each other.
    let first = |program: usize, item: ItemId| std::iter::successors(Some(item), |&i| model.programs[program].items[i].redefines).last().unwrap_or(item);
    // The items of `open` and the groups which hold one, by program, and those again by the first of their redefinitions.
    let held: Vec<HashSet<ItemId>> = open.iter().enumerate().map(|(program, o)| o.iter().flat_map(|&i| with_groups(model, program, i)).collect()).collect();
    let mut places: HashMap<(usize, ItemId), Vec<ItemId>> = HashMap::new();
    for (program, items) in held.iter().enumerate() {
        for &i in items {
            places.entry((program, first(program, i))).or_default().push(i);
        }
    }
    let holds = |program: usize, item: ItemId| held[program].contains(&item);
    // Other programs see the bytes of such a record, whatever this one does.
    for (item, i) in p.items.iter().enumerate().filter(|(_, i)| i.parent.is_none()) {
        if (i.external || i.file.is_some() || i.section == crate::Section::File) && holds(id, item) {
            let kind = if i.external { "the EXTERNAL record" } else { "the record of a file" };
            return Some((i.node.clone(), format!("{kind} {}", name(id, item))));
        }
    }
    // Whether an item is a redefinition of one which holds one of `open`, is redefined by such a one, or renames one (level 66).
    let overlays = |program: usize, item: ItemId| match model.programs[program].items[item].renames {
        Some((from, _)) => with_groups(model, program, from).any(|i| holds(program, i)),
        None => with_groups(model, program, item).any(|i| places.get(&(program, first(program, i))).is_some_and(|others| others.iter().any(|&o| o != i))),
    };
    let of = |r: &crate::Reference| match &r.outcome {
        Outcome::Resolved(t) => match t.definition {
            Definition::Item(item) => Some((t.program, item)),
            Definition::Condition(c) => Some((t.program, model.programs[t.program].conditions[c].item)),
            _ => None,
        },
        _ => None,
    };
    let is_group = |(program, item): (usize, ItemId)| model.programs[program].items[item].is_group();
    // Where a group takes the bytes of an elementary item as they are: the other side of its MOVE, relation or EVALUATE.
    let beside: HashSet<Side> = p.references.iter().filter(|r| of(r).is_some_and(is_group)).filter_map(|r| sides(&r.node)).map(|(_, other)| other).collect();
    for r in &p.references {
        let Some((program, item)) = of(r) else { continue };
        if r.node.ancestor("procedureDivision").is_none() || r.node.ancestor("qualifier").is_some() || crate::uses::measures(&r.node) || in_length_function(&r.node) || in_length_of_cics(&r.node) {
            continue;
        }
        let used = || Some((r.node.clone(), format!("the bytes of {}", name(program, item))));
        if overlays(program, item) {
            return used();
        }
        if !holds(program, item) || is_host_variable(&r.node) {
            continue;
        }
        // A parameter of WHENEVER ... DO CALL, as an argument of CALL.
        if r.node.ancestor("doCall").is_some() {
            return used();
        }
        let modified = r.node.ancestor("identifier_format2").is_some_and(|i| i.has_child("referenceModifier")) && !is_inner_of(&r.node, "identifier_format2");
        let with_group = || sides(&r.node).is_some_and(|(side, _)| beside.contains(&side));
        let by_bytes = match is_group((program, item)) {
            true => !keeps_values(&r.node),
            false => modified || passes_bytes(&r.node) || with_group(),
        };
        if by_bytes {
            return used();
        }
    }
    None
}

/// An item and the groups which hold it.
fn with_groups(model: &Model, program: usize, item: ItemId) -> impl Iterator<Item = ItemId> + '_ {
    std::iter::successors(Some(item), move |&i| model.programs[program].items[i].parent)
}

/// The nodes in which a name is not the operand itself.
const INNER: [&str; 5] = ["subscript", "qualifiedSubscript", "plainSubscript", "referenceModifier", "qualifier"];

/// Whether a name is only a qualifier, or in a subscript or a reference modification of the operand.
fn is_inner(node: &Tree) -> bool {
    INNER.iter().any(|n| node.ancestor(n).is_some())
}

/// The same, for what is between the name and the nearest node `outer` around it.
pub(crate) fn is_inner_of(node: &Rc<Tree>, outer: &str) -> bool {
    std::iter::successors(node.parent(), |n| n.parent()).take_while(|n| !n.is_node_named(outer)).any(|n| INNER.iter().any(|i| n.is_node_named(i)))
}

/// Whether a name is an argument of FUNCTION LENGTH or BYTE-LENGTH, which COMP and COMP-5 give the same.
fn in_length_function(node: &Rc<Tree>) -> bool {
    [("function", 1), ("functionWithoutKeyword", 0)].iter().any(|&(kind, at)| {
        node.ancestor(kind).is_some_and(|f| {
            let words = f.tokens_after_preprocessing();
            let name = words.iter().filter(|t| crate::syntax::counts(t)).nth(at);
            name.is_some_and(|t| ["LENGTH", "BYTE-LENGTH"].iter().any(|w| t.text().eq_ignore_ascii_case(w)))
        })
    })
}

/// Whether a name is an argument of a routine of SQLLIB, which takes the items as SQLLIB writes them.
fn for_sqllib(node: &Rc<Tree>) -> bool {
    const ROUTINES: [&str; 7] = ["SQLADR", "SQLNUL", "SQLPRC", "SQLPR2", "SQLGLM", "SQLGLS", "SQLROWIDGET"];
    let called = own(node, "callStatement").and_then(|c| c.child_named("programName")).map(|n| crate::syntax::text_of(&n));
    called.is_some_and(|c| ROUTINES.iter().any(|r| c.trim_matches(['"', '\'']).eq_ignore_ascii_case(r)))
}

/// Whether a statement on a group works on the values of the items in it, or gives the same in COMP and in COMP-5: INITIALIZE,
/// CORRESPONDING, and MOVE of a figurative constant of one character, which fills it with one byte.
fn keeps_values(node: &Rc<Tree>) -> bool {
    if is_inner(node) {
        return false;
    }
    if for_sqllib(node) || own(node, "initializeStatement").is_some() {
        return true;
    }
    if ["moveStatement", "addStatement", "subtractStatement"].iter().any(|s| own(node, s).is_some_and(|s| s.has_child("corresponding"))) {
        return true;
    }
    const FILLS: [&str; 10] = ["LOW-VALUE", "LOW-VALUES", "HIGH-VALUE", "HIGH-VALUES", "SPACE", "SPACES", "ZERO", "ZEROS", "ZEROES", "NULLS"];
    let sent = own(node, "moveStatement").and_then(|m| m.child_named("literal")).map(|l| crate::syntax::text_of(&l).to_uppercase());
    sent.is_some_and(|s| FILLS.contains(&s.strip_prefix("ALL ").unwrap_or(&s).trim()))
}

/// Whether the bytes of an elementary item are passed on: in CALL, CHAIN and INVOKE, in the header of the procedure division
/// and in ENTRY, by its address, from or to a record, and to a preprocessor other than that of SQL.
fn passes_bytes(node: &Rc<Tree>) -> bool {
    if is_inner(node) || node.ancestor("arithmeticExpression").is_some() || own(node, "programName").is_some() || for_sqllib(node) {
        return false;
    }
    const PLACES: [&str; 14] = [
        "callStatement", "chainStatement", "invokeStatement", "entryStatement", "header", "addressOf", "dataAddressIdentifier", "writeStatement", "rewriteStatement",
        "releaseStatement", "readStatement", "returnStatement", "execCICSStatement", "execDLIStatement",
    ];
    // The statement of the name itself, not one around it, such as a READ with the name in its AT END.
    PLACES.iter().any(|p| own(node, p).is_some())
}

/// Whether a name is in LENGTH OF, or LENGTH, as the value of an option of EXEC CICS, whose words are no nodes of COBOL.
fn in_length_of_cics(node: &Rc<Tree>) -> bool {
    own(node, "execCICSStatement").is_some() && own(node, "value").is_some_and(|v| crate::syntax::text_of(&v).to_uppercase().starts_with("LENGTH "))
}

/// One side of a MOVE, a relation or an EVALUATE: the node, for EVALUATE the number of the subject, and which side it is.
type Side = (*const Tree, usize, bool);

/// The side on which a name is an operand, and the side of what it is moved to or from, or compared with.
fn sides(node: &Rc<Tree>) -> Option<(Side, Side)> {
    if is_inner(node) {
        return None;
    }
    if let Some(at) = own(node, "moveStatement") {
        let sent = own(node, "sending").is_some();
        let at = Some(at).filter(|m| !m.has_child("corresponding")).map(|m| Rc::as_ptr(&m))?;
        return Some(((at, 0, sent), (at, 0, !sent)));
    }
    // A relation has its operands on one side, as it can have more than two (A = B OR C).
    if let Some(at) = own(node, "relationCondition").map(|r| Rc::as_ptr(&r)) {
        return Some(((at, 0, false), (at, 0, false)));
    }
    // The first subject of EVALUATE is compared with the first object of each WHEN, and so on.
    let at = own(node, "evaluateStatement")?;
    let number = |of: &Tree, kind: &str, part: &Rc<Tree>| of.children_named(kind).iter().position(|c| Rc::ptr_eq(c, part));
    let (number, is_subject) = match own(node, "when") {
        Some(when) => (number(&when, "object", &own(node, "object")?)?, false),
        None => (number(&at, "subject", &own(node, "subject")?)?, true),
    };
    let at = Rc::as_ptr(&at);
    Some(((at, number, is_subject), (at, number, !is_subject)))
}

/// The node `name` around another one, in the same statement.
fn own(node: &Rc<Tree>, name: &str) -> Option<Rc<Tree>> {
    std::iter::successors(node.parent(), |n| n.parent()).take_while(|n| !n.is_node_named("statement")).find(|n| n.is_node_named(name))
}

/// "Mixing simple host variables with host tables in the VALUES clause of an INSERT, UPDATE, or
/// DELETE statement causes only the first element of any host table to be processed because
/// simple host variables are treated as host tables of dimension one and Pro*COBOL always uses the
/// smallest declared dimension. You receive a warning when this occurs" (Pro*COBOL Programmer's
/// Guide 10.2, 7-10). Only INSERT has a VALUES clause.
pub(crate) fn warn_of_mixed_values(model: &mut Model) {
    // Whether an item gives tables, and whether it gives scalars: an element of a table is one of
    // a table, and a structure gives what its items give.
    fn kinds(model: &Model, program: usize, item: ItemId) -> (bool, bool) {
        let items = &model.programs[program].items;
        let mut up = Some(item);
        while let Some(i) = up {
            if items[i].occurs.is_some() {
                return (true, false);
            }
            up = items[i].parent;
        }
        fn down(items: &[crate::DataItem], i: ItemId) -> (bool, bool) {
            if items[i].occurs.is_some() {
                return (true, false);
            }
            if items[i].children.is_empty() {
                return (false, true);
            }
            items[i].children.iter().map(|&c| down(items, c)).fold((false, false), |a, b| (a.0 || b.0, a.1 || b.1))
        }
        down(items, item)
    }
    for id in 0..model.programs.len() {
        let mut found: Vec<(Rc<Tree>, bool, bool)> = Vec::new();
        for r in &model.programs[id].references {
            let Outcome::Resolved(t) = &r.outcome else { continue };
            let Definition::Item(item) = t.definition else { continue };
            let Some(values) = ["insertValues", "insertMoreRows", "insertSet"].iter().find_map(|n| r.node.ancestor(n)) else { continue };
            // All rows are of one execution.
            let values = values.ancestor("insertSource").and_then(|s| ["insertValues", "insertSet"].iter().find_map(|n| s.child_named(n))).unwrap_or(values);
            if values.ancestor("execSQLStatement").is_none() {
                continue;
            }
            let (table, scalar) = kinds(model, t.program, item);
            match found.iter_mut().find(|(v, ..)| Rc::ptr_eq(v, &values)) {
                Some(f) => (f.1, f.2) = (f.1 || table, f.2 || scalar),
                None => found.push((values, table, scalar)),
            }
        }
        for (values, _, _) in found.into_iter().filter(|(_, table, scalar)| *table && *scalar) {
            let clause = if values.is_node_named("insertSet") { "SET" } else { "VALUES" };
            let text = format!("only the first element of the host tables in {clause} is used, as the host variables which are not tables count as tables of one element (Pro*COBOL Programmer's Guide 10.2, 7-10)");
            model.programs[id].issue(crate::Certainty::Remark, crate::remarks::VALUES_FIRST_ELEMENT, &values, text);
        }
    }
}

/// A literal in FOR, `FOR 25 INSERT`: "the following statement is illegal" (Pro*COBOL Programmer's Guide 10.2, 7-13), and the
/// syntax of each statement has "FOR { :host_integer | integer }" from 8.1 on (E-23, E-30, E-34, E-40, E-53, E-64). It is executed. The
/// release 8.0 has it nowhere, and its FOR with a literal is refused where the statement is executed. FOR with a descriptor has a literal
/// in 10-7, and nothing against it.
pub(crate) fn warn_of_literals_in_for(model: &mut Model, release: u16) {
    if release < 801 {
        return;
    }
    const OF_ROWS: [&str; 6] = ["insertStatement", "updateStatement", "deleteStatement", "executeStatement", "fetchStatement", "openStatement"];
    // A nested program is in the node of the one around it, which comes before it: each statement is of the innermost.
    let mut seen = HashSet::new();
    for program in model.programs.iter_mut().rev() {
        let mut found = Vec::new();
        for exec in all_below(&program.node, "execSQLStatement").into_iter().filter(|e| seen.insert(Rc::as_ptr(e))) {
            let of_rows = OF_ROWS.iter().flat_map(|n| all_below(&exec, n)).filter(|s| all_below(s, "descriptorName").is_empty());
            found.extend(of_rows.filter_map(|s| s.child_named("arrayRows")?.child_named("numericLiteral")));
        }
        for literal in found {
            let number = crate::syntax::text_of(&literal);
            let text = format!("FOR {number} has a literal, which the guide calls illegal in one place and has in the syntax of the statement in another (Pro*COBOL Programmer's Guide 10.2, 7-13, E-40); a host variable is right by both");
            program.issue(Certainty::Remark, crate::remarks::FOR_LITERAL, &literal, text);
        }
    }
}
