//! The rules of the linter which look at the syntax tree (docs/lint.md, First rules).

use std::rc::Rc;

use cobaltite_core::trees::Tree;

/// `ALTER`. ANSI X3.23-1985 lists it among the obsolete elements (Appendix C), to be deleted from the
/// next standard, and ISO/IEC 1989:2002 has no `ALTER`: GnuCOBOL 3.2 has `alter-statement: obsolete` in
/// `config/cobol85.conf` and `unconformable` in `cobol2002.conf` and `cobol2014.conf`.
pub const ALTER: &str = "lint.flow.alter";
/// `GO TO`, a matter of style.
pub const GO_TO: &str = "lint.flow.go-to";
/// `SELECT *` or `SELECT t.*` whose columns go into host variables: by `INTO`, or by `FETCH` of a cursor.
/// The host variables take the columns by their order, so they no longer match when the columns of the
/// table change. Style. Not in a subquery, as in `EXISTS (SELECT * ...)`, nor in `INSERT ... SELECT *`.
pub const SELECT_STAR: &str = "lint.sql.select-star";
/// `UPDATE` or `DELETE` without `WHERE`, which changes every row. `WHERE CURRENT OF` is a `WHERE`. Style.
pub const NO_WHERE: &str = "lint.sql.no-where";

/// What the rules find in `tree`: the rule, the node and the text, in the order of the source.
pub fn find(tree: &Rc<Tree>) -> Vec<(&'static str, Rc<Tree>, String)> {
    let mut found = Vec::new();
    walk(tree, &mut found);
    found
}

fn walk(node: &Rc<Tree>, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    match node.name().unwrap_or_default() {
        "alterStatement" => found.push((ALTER, node.clone(), "ALTER is obsolete in the standard of 1985 and not in that of 2002".into())),
        "goToStatement" => found.push((GO_TO, node.clone(), "GO TO".into())),
        "sqlStatement" => sql(node, found),
        _ => {}
    }
    for c in node.children() {
        walk(&c, found);
    }
}

/// The statement of `EXEC SQL`, but for its subqueries.
fn sql(node: &Rc<Tree>, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    for c in node.children() {
        match c.name().unwrap_or_default() {
            // Their columns go to no host variable.
            "subquery" | "insertSource" => continue,
            "selectStatement" => {
                let all = c.children_named("selectList").iter().flat_map(|l| l.children()).find(|i| i.is_node_named("allColumns") || i.is_node_named("tableColumns"));
                if let Some(all) = all {
                    found.push((SELECT_STAR, all, "SELECT * into host variables, which no longer match when the columns of the table change".into()));
                }
            }
            "updateStatement" if !c.has_child("where") => found.push((NO_WHERE, c.clone(), "UPDATE without WHERE changes every row of the table".into())),
            "deleteStatement" if !c.has_child("where") => found.push((NO_WHERE, c.clone(), "DELETE without WHERE deletes every row of the table".into())),
            _ => {}
        }
        sql(&c, found);
    }
}
