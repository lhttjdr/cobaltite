//! What the recovery of the ENVIRONMENT DIVISION and of the file and sort description entries
//! skips: their rules end with `-->` to the next paragraph, section or division, or to the
//! period, and the tokens on the way are tagged WATER, as tokens of the rule which skipped them.
//! A clause which the grammar does not know is taken so, without an error.

use std::rc::Rc;

use cobaltite_core::data::Tag;
use cobaltite_core::trees::Tree;

/// The rules which end with such a recovery (Cobol.kg), with what they are in a program.
pub const RECOVERING: &[(&str, &str)] = &[
    ("environmentDivision", "the ENVIRONMENT DIVISION"),
    ("configurationSection", "the CONFIGURATION SECTION"),
    ("sourceComputerParagraph", "SOURCE-COMPUTER"),
    ("objectComputerParagraph", "OBJECT-COMPUTER"),
    ("constraintsParagraph", "CONSTRAINTS"),
    ("classAttributesParagraph", "CLASS-ATTRIBUTES"),
    ("assemblyAttributesParagraph", "ASSEMBLY-ATTRIBUTES"),
    ("specialNamesParagraph", "SPECIAL-NAMES"),
    ("ioSection", "the INPUT-OUTPUT SECTION"),
    ("ioControlParagraph", "I-O-CONTROL"),
    ("fdFileDescriptionEntry", "an FD entry"),
    ("sdFileDescriptionEntry", "an SD entry"),
];

/// A run of tokens which one of those rules skipped.
#[derive(Clone)]
pub struct Skipped {
    /// Its first token.
    pub at: Rc<Tree>,
    /// The rule.
    pub rule: String,
    /// What the rule is in a program.
    pub place: &'static str,
    /// The file of its first token (a copybook, maybe), if known.
    pub file: Option<String>,
    /// The line of its first token.
    pub line: i32,
    /// Its tokens, with single spaces.
    pub text: String,
}

/// The runs of tokens which the recovery of the ENVIRONMENT DIVISION and of FD and SD skipped, in
/// the order of the tree.
pub fn skipped(tree: &Rc<Tree>) -> Vec<Skipped> {
    fn walk(node: &Rc<Tree>, out: &mut Vec<Skipped>) {
        let rule = node.name().and_then(|n| RECOVERING.iter().find(|(r, _)| *r == n));
        // Whether the last token was skipped, and whether there was space after it.
        let (mut open, mut space) = (false, false);
        for c in node.children() {
            if c.is_node() {
                open = false;
                walk(&c, out);
                continue;
            }
            let Some(t) = c.token() else { continue };
            // Comments, and the areas outside the program text, are as spaces.
            let is_text = t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.has_any_tag(&[Tag::COMMENT, Tag::SKIPPED]) && !t.text().trim().is_empty();
            if !is_text {
                space = true;
                continue;
            }
            match (rule, t.has_tag(Tag::WATER)) {
                (Some(_), true) if open => {
                    let run = out.last_mut().expect("it is open");
                    if std::mem::take(&mut space) {
                        run.text.push(' ');
                    }
                    run.text.push_str(t.text());
                }
                (Some((rule, place)), true) => {
                    let start = t.start();
                    let file = start.resource_name().map(str::to_string);
                    out.push(Skipped { at: c.clone(), rule: rule.to_string(), place, file, line: start.linenumber, text: t.text().to_string() });
                    open = true;
                }
                _ => open = false,
            }
            space = false;
        }
    }
    let mut out = Vec::new();
    walk(tree, &mut out);
    out
}
