//! [MF] What COBSQL, with Pro*COBOL, does not take in a program with PREPROCESS(cobsql) (see
//! `cobaltite_rules::cobsql`). Pages of Visual COBOL 12.0 for Visual Studio. Refused: the format FREE (CSQL-F-047,
//! zak1742952538582); what Pro*COBOL 8 rejects outside copybooks: pointers, level-88 items, external-form items,
//! the Local-Storage and Thread-Local-Storage Sections (Oracle 8 and Rocket COBOL, usv1742952511467); in the Data
//! Division, `*>` comments and SQL statements without a period (Migration and Development, wsr1742952511382); an
//! embedded SQL statement with a comment in columns 73-80 and no period, after which Pro*COBOL comments out the
//! next line (COBSQL (Known Issues), qzy1742952329320); and a `cobsql.dir`, which COBSQL reads from the current
//! folder or COBDIR (vpw1742952351254) and which is not read here. Also items of USAGE COMP, COMP-4 and BINARY, which
//! COBSQL converts to COMP-5 as no two pages tell alike, NOMAKESYN and KEEPCOMP, and the bytes of the SQLCA, ORACA and
//! SQLDA. Every other program with the directive runs as one of Pro*COBOL with the options between END-C and ENDP.

use std::rc::Rc;

use cobaltite_core::data::{Tag, TokenRef};
use cobaltite_core::trees::Tree;
use cobaltite_rules::directives::Directives;
use cobaltite_rules::unspecified::registry;

use crate::syntax::{all_below, counts};
use crate::{Model, Section, Usage};

pub(crate) fn refuse(model: &mut Model, tree: &Rc<Tree>, directives: &Directives) {
    if !model.programs.iter().any(|p| p.settings.cobsql.is_some()) {
        return;
    }
    // The text of the source itself, not of a file which it brings in.
    let main: Option<Rc<str>> = tree.tokens_after_preprocessing().first().and_then(|t| t.start().resource().cloned());
    let is_main = |t: &TokenRef| t.start().resource() == main.as_ref();
    // Only the text of copybooks which COPY (or -INC and ++INCLUDE) brought in: Pro*COBOL opens the files of EXEC SQL
    // INCLUDE itself, so what is in them is not exempt (usv1742952511467: "copybooks which are not opened by
    // Pro*COBOL"). The preprocessing notes the file of each such statement (`Tree::copybook`); EXEC SQL INCLUDE
    // notes none.
    let mut books = Vec::new();
    copybooks(tree, &mut books);
    // The names of files may be written differently (relative, with ./): the same file on disk, or else the same path.
    let same = |b: &std::path::Path, r: &std::path::Path| match (b.canonicalize(), r.canonicalize()) {
        (Ok(b), Ok(r)) => b == r,
        _ => b == r,
    };
    let copied = |node: &Rc<Tree>| node.start_token().is_some_and(|t| t.start().resource().is_some_and(|r| books.iter().any(|b| same(b, std::path::Path::new(&**r)))));
    let dir = directives.folders.iter().map(|f| f.join("cobsql.dir")).find(|f| f.is_file());
    // All tokens of the source, comments too.
    let all = tree.tokens();
    for p in model.programs.iter_mut().filter(|p| p.settings.cobsql.is_some()) {
        let mut refused: Vec<(Rc<Tree>, String)> = Vec::new();
        let mut once = |node: &Rc<Tree>, what: &str, page: &str| {
            if !refused.iter().any(|(_, w)| w.contains(what)) {
                refused.push((node.clone(), format!("not supported with PREPROCESS(cobsql): {what} ({page})")));
            }
        };
        const PRO_COBOL_8: &str = "outside a copybook, as Pro*COBOL 8 and later reject it";
        // COBSQL converts binary items to COMP-5 (MAKESYN, "COMP-5"="COMP", which COBSQL provides, Pro*COBOL 26ai
        // F.1), but the pages do not agree which: COMP and COMP-4 of Working-Storage (fcx1742952535182), all COMP,
        // BINARY and COMP-4 items with DECLARE_SECTION=NO (wsr1742952511382), BINARY too with comp5=yes
        // (znh1742952511316). They all speak only of COMP, COMP-4 and BINARY, whose byte order then changes (Pro*COBOL
        // 26ai F.1.2), so a program with such an item is refused, in any section and in copybooks too. The SQLCA,
        // ORACA and SQLDA of the precompiler are converted alike; their fields are read by value, see below.
        let area = |mut id: usize| {
            while let Some(up) = p.items[id].parent {
                id = up;
            }
            p.items[id].name.as_deref().is_some_and(|n| ["SQLCA", "ORACA", "SQLDA"].iter().any(|a| n.eq_ignore_ascii_case(a)))
        };
        if let Some(item) = p.items.iter().enumerate().find(|(id, i)| i.usage == Usage::Binary && i.usage_bytes.is_none() && !area(*id)).map(|(_, i)| i) {
            once(&item.node, "an item of USAGE COMP, COMP-4 or BINARY, which COBSQL converts to COMP-5 in a way that its pages do not tell alike", "fcx1742952535182, wsr1742952511382, znh1742952511316");
        }
        // Of an item with a number of bytes, as COMP (4), none of these pages says whether it is one of them: the point USQ144. With
        // `unguaranteed` it stays as it is, the highest byte first.
        let sized = p.items.iter().enumerate().find(|(id, i)| i.usage == Usage::Binary && i.children.is_empty() && i.usage_bytes.is_some() && !area(*id));
        let sized = sized.and_then(|(id, item)| {
            let refusal = registry().decide("USQ144", &p.settings.rules.unspecified).noted().err()?;
            let text = format!(
                "not supported with PREPROCESS(cobsql): {}, an item of USAGE {}, as no page tells whether COBSQL converts an item with a number of \
                 bytes to COMP-5 (fcx1742952535182, wsr1742952511382); write COMP-5 ({})",
                item.name.as_deref().unwrap_or("FILLER"),
                p.usage_text(id),
                item.usage_bytes.unwrap_or_default()
            );
            Some((item.node.clone(), refusal.with(&text)))
        });
        // NOMAKESYN and KEEPCOMP leave COMP items as they are, which Oracle then reads in another byte order on x86
        // (wsr1742952511382, vue1742952535100).
        if let Some(c) = p.settings.cobsql.as_ref().filter(|c| c.keepcomp || c.makesyn == Some(false)) {
            let which = if c.keepcomp { "KEEPCOMP" } else { "NOMAKESYN" };
            once(&p.node, &format!("{which}, with which COMP items reach Oracle in another byte order on x86"), "wsr1742952511382, vue1742952535100");
        }
        for item in p.items.iter().filter(|i| !copied(&i.node)) {
            if matches!(item.usage, Usage::Pointer | Usage::ProcedurePointer) {
                once(&item.node, &format!("a pointer item {PRO_COBOL_8}"), "usv1742952511467");
            }
            if item.section == Section::LocalStorage {
                once(&item.node, &format!("the Local-Storage Section {PRO_COBOL_8}"), "usv1742952511467");
            }
        }
        // "Constants in a Value clause" (usv1742952511467): names of constants (level 78, or of a directive) in a VALUE
        // clause. Literals cannot be meant, as the programs of Oracle's guides give VALUE literals to host variables.
        for item in p.items.iter().filter(|i| !copied(&i.node)) {
            let Some(clause) = &item.value_clause else { continue };
            let named = clause.tokens_after_preprocessing().iter().any(|t| p.constants.iter().any(|c| c.name.eq_ignore_ascii_case(t.text())));
            if named {
                once(clause, &format!("a constant in a VALUE clause {PRO_COBOL_8}"), "usv1742952511467");
            }
        }
        // As the page does not tell which constants it means (docs/evidence/sql.md, mf-cobsql), the definitions of
        // constants (level 78) are refused too, outside copybooks: for either reading.
        if let Some(c) = p.constants.iter().find(|c| !c.by_directive && !copied(&c.node)) {
            once(&c.node, &format!("a constant of level 78 {PRO_COBOL_8}, as \"constants in a Value clause\" may mean it"), "usv1742952511467");
        }
        for c in p.conditions.iter().filter(|c| !copied(&c.node)) {
            once(&c.node, &format!("a level-88 item {PRO_COBOL_8}"), "usv1742952511467");
        }
        for (name, what) in [("localStorageSection", "the Local-Storage Section"), ("threadLocalStorageSection", "the Thread-Local-Storage Section"), ("externalFormClause", "an external-form item")] {
            if let Some(node) = all_below(&p.node, name).into_iter().find(|n| !copied(n)) {
                once(&node, &format!("{what} {PRO_COBOL_8}"), "usv1742952511467");
            }
        }
        if p.parent.is_none() {
            let tokens = p.node.tokens_after_preprocessing();
            // The SQLCA and ORACA of Oracle hold COMP items, which COBSQL converts (SE 4.0 SP2 dbcsql.htm; Pro*COBOL 26ai
            // F.1.2): the values of their fields are the same, their bytes are not. No page gives a SQLCA of COMP-5 for
            // COBSQL which could be taken instead. So, outside SQL statements, each item of them which holds a binary
            // item, the areas themselves too, is refused where its bytes are used (MOVE SQLCA, DISPLAY SQLERRM,
            // REDEFINES, reference modification); binary fields read by value (SQLCODE OF SQLCA, SQLERRD(3)) and the
            // other fields are not. A COPY of them is no use of their bytes. The SQLDA of dynamic SQL method 4 is
            // refused wherever it is named.
            let holding: Vec<String> = (0..p.items.len())
                .filter(|&id| area(id) && !p.items[id].children.is_empty() && holds_binary(&p.items, id))
                .filter_map(|id| p.items[id].name.as_ref().map(|n| n.to_ascii_uppercase()))
                .collect();
            let inside: Vec<i32> = all_below(&p.node, "execSQLStatement").iter().flat_map(|e| e.tokens_after_preprocessing()).map(|t| t.start().position_in_file).collect();
            let words: Vec<&TokenRef> = tokens.iter().filter(|t| counts(t)).collect();
            for (i, t) in words.iter().enumerate() {
                let word = t.text().to_ascii_uppercase();
                let before = i.checked_sub(1).map(|b| words[b].text().to_ascii_uppercase()).unwrap_or_default();
                let at = || p.node.find(*t).unwrap_or_else(|| p.node.clone());
                if word == "SQLDA" {
                    once(&at(), "the SQLDA, whose binary items COBSQL converts", "SE 4.0 SP2 dbcsql.htm");
                } else if holding.contains(&word) && !inside.contains(&t.start().position_in_file) && !["OF", "IN", "COPY"].contains(&before.as_str()) && !before.chars().all(|c| c.is_ascii_digit()) {
                    once(&at(), &format!("the bytes of {word}, which holds binary items that COBSQL converts to COMP-5; its binary fields can be read by value"), "SE 4.0 SP2 dbcsql.htm, Pro*COBOL 26ai F.1.2");
                }
            }
            if let Some(t) = tokens.iter().find(|t| counts(t) && t.has_tag(Tag::FREE)) {
                let at = p.node.find(t).unwrap_or_else(|| p.node.clone());
                once(&at, "the format FREE, as COBSQL with Pro*COBOL takes only FIXED, VARIABLE and TERMINAL (CSQL-F-047)", "zak1742952538582");
            }
            for division in all_below(&p.node, "dataDivision") {
                let tokens = division.tokens_after_preprocessing();
                // Comments are not always in the node of the division: those of the lines from its first to its last.
                let first = division.start_position().map_or(i32::MAX, |p| p.linenumber);
                let last = division.end_position().map_or(0, |p| p.linenumber);
                let comment = all.iter().enumerate().any(|(i, t)| {
                    is_main(t) && !t.has_tag(Tag::IDENTIFICATION_AREA)
                        && (first..=last).contains(&t.start().linenumber)
                        && (t.text().trim_start().starts_with("*>") || (t.text() == "*" && all.get(i + 1).is_some_and(|n| n.text().starts_with('>'))))
                });
                if comment {
                    once(&division, "a comment which starts with *> in the Data Division", "wsr1742952511382");
                }
                for exec in all_below(&division, "execSQLStatement").into_iter().filter(|e| !copied(e)) {
                    if !ends_with_period(&exec, &tokens) {
                        once(&exec, "an SQL statement without a period after it in the Data Division", "wsr1742952511382");
                    }
                }
            }
            for exec in all_below(&p.node, "execSQLStatement").into_iter().filter(|e| !copied(e)) {
                let lines: Vec<i32> = exec.tokens_after_preprocessing().iter().filter(|t| is_main(t)).map(|t| t.start().linenumber).collect();
                let commented = tokens.iter().any(|t| is_main(t) && t.has_tag(Tag::IDENTIFICATION_AREA) && !t.text().trim().is_empty() && lines.contains(&t.start().linenumber));
                if commented && !ends_with_period(&exec, &tokens) {
                    once(&exec, "an embedded SQL statement with text in columns 73-80 and no period after it, as Pro*COBOL then comments out the next line (CSQL-W-040)", "qzy1742952329320");
                }
            }
            if let Some(dir) = &dir {
                once(&p.node, &format!("{}, which COBSQL reads and which is not read here", dir.display()), "vpw1742952351254");
            }
        }
        p.refused.extend(sized);
        p.refused.extend(refused);
    }
}

/// Whether the next token of program text after the statement is a period.
fn ends_with_period(exec: &Rc<Tree>, tokens: &[TokenRef]) -> bool {
    let own = exec.tokens_after_preprocessing();
    let Some(last) = own.iter().rev().find(|t| counts(t)) else { return false };
    if last.text() == "." {
        return true;
    }
    let same = |t: &TokenRef| t.start().position_in_file == last.start().position_in_file && t.start().resource() == last.start().resource();
    let Some(at) = tokens.iter().position(same) else { return false };
    tokens[at + 1..].iter().find(|t| counts(t)).is_some_and(|t| t.text() == ".")
}

/// The files of the COPY statements (and -INC, ++INCLUDE) which the preprocessing applied, in a tree.
fn copybooks(node: &Rc<Tree>, out: &mut Vec<std::path::PathBuf>) {
    if node.is_applied() {
        out.extend(node.copybook().map(std::path::Path::to_path_buf));
    }
    for c in node.children() {
        copybooks(&c, out);
    }
}

/// Whether an item, or one in it, is of USAGE COMP, COMP-4 or BINARY.
fn holds_binary(items: &[crate::DataItem], id: usize) -> bool {
    items[id].usage == Usage::Binary || items[id].children.iter().any(|&c| holds_binary(items, c))
}
