//! Everything which comes out of a parse, as text.

use std::fmt::Write;
use std::rc::Rc;

use cobaltite_core::data::{Replaced, TokenRef};
use cobaltite_core::trees::Tree;
use cobaltite_parser::ParseResults;

pub fn dump(r: &ParseResults) -> String {
    let mut s = String::new();
    writeln!(s, "valid {} at {} in {:?}", r.valid, r.final_position, r.final_rule_stack).unwrap();
    writeln!(s, "{:?} {} {}", r.line_counts, r.preprocessed_directives, r.sql_includes).unwrap();
    writeln!(s, "problems {:?}", r.preprocessing_problems).unwrap();
    for (kind, messages) in [("error", &r.errors), ("warning", &r.warnings)] {
        for m in messages {
            writeln!(s, "{kind} {:?}: {}", m.token, m.text).unwrap();
        }
    }
    for u in &r.dialect_uses {
        writeln!(s, "use {} of {} {:?} {:?} {:?}", u.mark, u.mark.rule, u.first, u.last, u.within).unwrap();
    }
    if let Some(tree) = &r.tree {
        dump_tree(&mut s, tree, 0);
    }
    for t in r.tokens.iter().flatten() {
        dump_token(&mut s, t);
    }
    for (at, tree) in &r.token_trees {
        writeln!(s, "tree at {at}").unwrap();
        dump_tree(&mut s, tree, 0);
    }
    s
}

fn dump_tree(s: &mut String, tree: &Rc<Tree>, depth: usize) {
    write!(s, "{depth} ").unwrap();
    match tree.token() {
        Some(t) => dump_token(s, t),
        None => writeln!(s, "{tree} {:?}", tree.access()).unwrap(),
    }
    for child in tree.children() {
        dump_tree(s, &child, depth + 1);
    }
}

fn dump_token(s: &mut String, t: &TokenRef) {
    write!(s, "{t} skipped {}", t.is_skipped()).unwrap();
    for r in t.ranges() {
        write!(s, " {}({})-{}({})", r.start, r.start.column(), r.end, r.end.column()).unwrap();
        write!(s, "@{}-{}", r.start.position_in_file, r.end.position_in_file).unwrap();
    }
    let mut replaced: Option<&Rc<Replaced>> = t.replaced();
    while let Some(r) = replaced {
        write!(s, " for {}-{}", r.start, r.end).unwrap();
        replaced = r.context.as_ref();
    }
    s.push('\n');
}
