//! The limits of the window syntax of ACUCOBOL-GT in Micro Focus, with `PREPROCESS"window1"`, for
//! strict mode: "Windowing Restrictions" (ウィンドウ構文の制約事項), BKUIUIWNSYS004 of Visual COBOL 11.0
//! (`reference/micro-focus/visual-cobol-11.0-ja`), the same in uiwnsy of Server Express 4.0 SP2.
//!
//! - "Each of the following statements must appear on a line by itself: DISPLAY WINDOW, DISPLAY BOX,
//!   DISPLAY LINE, CLOSE WINDOW, EXIT PROGRAM" ([`not_alone`]). Nothing but the period, a comma or a
//!   semicolon, comments and the areas outside the program text may share a line with one; it may
//!   take more than one line, as the page has literals continued in "any line which includes a
//!   windowing statement".
//! - "Alphanumeric literals must not be continued over the end of any line which includes a
//!   windowing statement" ([`continued_literals`]).
//! - "The windowing syntax is supported only for fixed format COBOL source" ([`not_fixed`]):
//!   free and variable format are reported. "Column 73 must not be used ..., as this column is always
//!   treated as being set to a space" asks nothing more of fixed format, where column 73 is in the
//!   identification area anyway.
//! - "You should not use COPY REPLACING or REPLACE statements" ([`replacing`]).
//! - "the ANS85 Compiler directive is implied. You must not unset this directive either explicitly
//!   or implicitly": see `Dialect::check`, which follows the directives in their order.

use std::rc::Rc;

use cobaltite_core::data::{Tag, TokenRef};
use cobaltite_core::trees::Tree;

/// The page of these limits.
pub const PAGE: &str = "BKUIUIWNSYS004";

/// The statements which must be alone on their lines: `DISPLAY WINDOW`, `DISPLAY LINE`, `DISPLAY BOX`,
/// `CLOSE WINDOW` and `EXIT PROGRAM`, each with the name of what it is.
fn window_statements(tree: &Rc<Tree>, out: &mut Vec<(Rc<Tree>, &'static str)>) {
    let what = match tree.name() {
        Some("displayStatement") => tree.child_named("displayWindow").map(|w| {
            // The word after DISPLAY.
            let kind = text_of(&w).first().map(|k| k.text().to_ascii_uppercase()).unwrap_or_default();
            match kind.as_str() {
                "LINE" => "DISPLAY LINE",
                "BOX" => "DISPLAY BOX",
                _ => "DISPLAY WINDOW",
            }
        }),
        Some("closeStatement") if tree.has_child("closeWindow") => Some("CLOSE WINDOW"),
        Some("exitStatement") if tree.child_named("endpoint").is_some_and(|e| e.program_text().trim().eq_ignore_ascii_case("PROGRAM")) => Some("EXIT PROGRAM"),
        _ => None,
    };
    if let Some(what) = what {
        out.push((tree.clone(), what));
    }
    for c in tree.children().iter().filter(|c| c.is_node()) {
        window_statements(c, out);
    }
}

/// Whether a token is program text which is not blank and not a comment.
fn is_text(t: &TokenRef) -> bool {
    t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.has_any_tag(&[Tag::COMMENT, Tag::SKIPPED, Tag::COMPILER_DIRECTIVE]) && !t.text().trim().is_empty()
}

/// The text of the tree, from the first token to the last.
fn text_of(tree: &Rc<Tree>) -> Vec<TokenRef> {
    tree.tokens().into_iter().filter(is_text).collect()
}

/// The window statements which share a line with other text.
fn not_alone(tree: &Rc<Tree>, statements: &[(Rc<Tree>, &'static str)]) -> Vec<(TokenRef, String)> {
    let all = text_of(tree);
    let mut found = Vec::new();
    for (statement, what) in statements {
        let own = text_of(statement);
        let (Some(first), Some(last)) = (own.first(), own.last()) else { continue };
        let resource = first.start().resource();
        let (from, to) = (first.start().position_in_file, last.start().position_in_file);
        let lines = first.start().linenumber..=last.end().linenumber;
        let shares = all.iter().any(|t| {
            let at = t.start();
            let inside = at.resource() == resource && (from..=to).contains(&at.position_in_file);
            !inside && at.resource() == resource && lines.contains(&at.linenumber) && !matches!(t.text().trim(), "." | "," | ";")
        });
        if shares {
            found.push((first.clone(), format!("{what} must be on a line by itself")));
        }
    }
    found
}

/// The alphanumeric literals of window statements which are continued over the end of a line.
/// A continued literal is one `alphanumericLiteral` of a part on each line (`str` of
/// CobolPreprocessing.kg).
fn continued_literals(statements: &[(Rc<Tree>, &'static str)]) -> Vec<(TokenRef, String)> {
    let mut found = Vec::new();
    for (statement, what) in statements {
        let mut literals = Vec::new();
        nodes_named(statement, "alphanumericLiteral", &mut literals);
        for literal in literals {
            let parts: Vec<_> = text_of(&literal).into_iter().filter(|t| t.has_tag(Tag::STRING)).collect();
            let (Some(first), Some(last)) = (parts.first(), parts.last()) else { continue };
            if first.start().linenumber != last.end().linenumber {
                found.push((first.clone(), format!("an alphanumeric literal must not be continued over the end of a line with {what}")));
            }
        }
    }
    found
}

fn nodes_named(tree: &Rc<Tree>, name: &str, out: &mut Vec<Rc<Tree>>) {
    if tree.is_node_named(name) {
        out.push(tree.clone());
        return;
    }
    for c in tree.children().iter().filter(|c| c.is_node()) {
        nodes_named(c, name, out);
    }
}

/// The first program text which is not in fixed format.
fn not_fixed(tree: &Rc<Tree>) -> Option<(TokenRef, String)> {
    let t = text_of(tree).into_iter().find(|t| t.has_tag(Tag::FREE) || t.has_tag(Tag::VARIABLE))?;
    let format = if t.has_tag(Tag::FREE) { "free" } else { "variable" };
    Some((t, format!("the window syntax is supported only in fixed format, not in {format} format")))
}

/// `COPY ... REPLACING` and `REPLACE` among what is parsed on its own.
fn replacing(apart: &[Rc<Tree>]) -> Vec<(TokenRef, String)> {
    let mut found = Vec::new();
    for tree in apart {
        let mut statements = Vec::new();
        copy_and_replace(tree, &mut statements);
        for statement in statements {
            if statement.is_node_named("replaceStatement") {
                found.extend(statement.start_token().map(|t| (t, "REPLACE must not be used".to_string())));
            } else if let Some(phrase) = first_named(&statement, "replacing") {
                found.extend(phrase.start_token().map(|t| (t, "COPY REPLACING must not be used".to_string())));
            }
        }
    }
    found
}

/// The first node of this name in a tree, the tree itself too.
fn first_named(tree: &Rc<Tree>, name: &str) -> Option<Rc<Tree>> {
    if tree.is_node_named(name) {
        return Some(tree.clone());
    }
    tree.children().iter().filter(|c| c.is_node()).find_map(|c| first_named(c, name))
}

fn copy_and_replace(tree: &Rc<Tree>, out: &mut Vec<Rc<Tree>>) {
    if tree.is_node_named("copyStatement") || tree.is_node_named("replaceStatement") {
        out.push(tree.clone());
        return;
    }
    for c in tree.children().iter().filter(|c| c.is_node()) {
        copy_and_replace(c, out);
    }
}

/// What the program has against these limits: the token to put each on, and what the window
/// syntax needs.
pub fn objections(tree: &Rc<Tree>, apart: &[Rc<Tree>]) -> Vec<(TokenRef, String)> {
    let mut statements = Vec::new();
    window_statements(tree, &mut statements);
    let mut found = not_fixed(tree).into_iter().collect::<Vec<_>>();
    found.extend(not_alone(tree, &statements));
    found.extend(continued_literals(&statements));
    found.extend(replacing(apart));
    found
}
