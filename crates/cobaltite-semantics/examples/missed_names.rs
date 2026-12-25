//! Looks for names which the semantic model overlooks: words in the source
//! which are the name of a data item, but neither declare nor refer to one.
//!
//! Reads lines `FORMAT<tab>file` from standard input, and prints for each such
//! word the nodes of the syntax tree it is in, the word, the file and line.

use std::collections::HashSet;
use std::io::BufRead;
use std::path::Path;
use std::rc::Rc;

use cobaltite_core::data::Tag;
use cobaltite_core::trees::Tree;
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::*;

/// Where names stand for something else.
const ELSEWHERE: &[&str] = &[
    "sourceUnit", "identificationDivision", "programName", "levelNumber", "pictureClause", "procedureName", "sectionName",
    "paragraphName", "functionName", "fileName", "copyStatement", "replaceStatement", "alphanumericLiteral",
    "mnemonicName", "className", "sqlStatement", "command", "fieldName", "optionName",
];

struct Finder<'a> {
    known: &'a HashSet<*const Tree>,
    names: HashSet<String>,
    file: &'a str,
}

impl Finder<'_> {
    fn walk(&self, node: &Rc<Tree>, path: &mut Vec<String>) {
        let mut words = String::new();
        for c in node.children() {
            if let Some(t) = c.token() {
                let counts = t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.has_any_tag(&[Tag::COMMENT, Tag::SKIPPED]);
                words.push_str(if counts { t.text() } else { " " });
                if self.known.contains(&Rc::as_ptr(&c)) {
                    words.clear();
                }
                continue;
            }
            words.push(' ');
            let name = c.name().unwrap_or_default().to_string();
            if self.known.contains(&Rc::as_ptr(&c)) || ELSEWHERE.contains(&name.as_str()) {
                continue;
            }
            path.push(name);
            self.walk(&c, path);
            path.pop();
        }
        let is_name = |c: char| c.is_alphanumeric() || matches!(c, '-' | '_');
        for w in words.split(|c| !is_name(c)).map(|w| w.to_uppercase()).filter(|w| self.names.contains(w)) {
            let from = path.len().saturating_sub(5);
            println!("{}\t{w}\t{}:{}", path[from..].join(">"), self.file, node.line());
        }
    }
}

fn main() {
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        let Some((format, file)) = line.split_once('\t') else { continue };
        let Some(format) = SourceFormat::from_name(format) else { continue };
        let folder = Path::new(file).parent().unwrap_or(Path::new(".")).to_path_buf();
        let config = ParserConfig { format, preprocessing: true, copybook_paths: vec![folder], ..Default::default() };
        let Ok(results) = CobolParser::new(config).expect("a grammar").parse_file(Path::new(file)) else { continue };
        let Some(tree) = results.tree.filter(|_| results.valid) else { continue };
        // As `cobaltite check` gives them: the encoding of each file as it was read, and that of the program file
        // (COBALTITE_ENCODING, else UTF-8; UTF-8 with a byte order mark, GUID-8D8BB85B).
        let encoding = cobaltite_core::util::program_encoding(Path::new(file), &cobaltite_core::util::source_encoding().unwrap_or_else(|| "UTF-8".into()));
        let options = Options { source_bytes: std::sync::Arc::new(results.source_bytes.clone()), encoding: Some(encoding), ..Options::of(Dialect::MicroFocus) };
        let model = analyze(&tree, options);
        // Of all, as a program's node has those of the programs in it.
        let mut known: HashSet<*const Tree> = HashSet::new();
        for p in &model.programs {
            known.extend(p.references.iter().map(|r| Rc::as_ptr(&r.node)));
            known.extend(p.items.iter().filter_map(|i| i.name_node.as_ref()).map(Rc::as_ptr));
            known.extend(p.conditions.iter().map(|c| Rc::as_ptr(&c.name_node)));
        }
        for p in &model.programs {
            let names = p.items.iter().filter_map(|i| i.name.clone());
            let names = names.chain(p.conditions.iter().map(|c| c.name.clone())).collect();
            Finder { known: &known, names, file }.walk(&p.node, &mut Vec::new());
        }
    }
}
