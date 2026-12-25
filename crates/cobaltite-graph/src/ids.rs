//! The names of programs in their ids (docs/ai/graph-export/README.md, "Ids"), which the coverage file of `run`
//! uses as well (docs/execution/coverage.md, "The file").

use std::collections::HashMap;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_semantics::{DataItem, Model, Program, Section, Usage};

use crate::source_words;

/// The names of the programs of a model in their ids, in the order of [`Model::programs`]: that of the
/// program which contains it, `/`, and its own ([`own_name`]).
///
/// The second and later programs with one own name in the same program, or at the top of the same
/// source file, are `NAME~n`, the n-th of that name, from 2. Methods have their signature in their name,
/// so this is only for methods with the same signature, which the compilers do not accept, and for
/// programs with one PROGRAM-ID in one file. Programs with one PROGRAM-ID in two files are told apart
/// otherwise (docs/ai/graph-export/README.md).
pub fn program_ids(model: &Model) -> Vec<String> {
    program_ids_sized(model, true)
}

/// [`program_ids`]; `sizes` false where the storage rules are not known (`Source::storage_unknown`, T0436): the
/// size of a group parameter of a method is then not told, `G?` ([`type_of`]).
pub(crate) fn program_ids_sized(model: &Model, sizes: bool) -> Vec<String> {
    let mut ids: Vec<String> = Vec::with_capacity(model.programs.len());
    let mut seen: HashMap<(Option<usize>, String), usize> = HashMap::new();
    for (i, p) in model.programs.iter().enumerate() {
        let own = own_name(p, sizes);
        let n = seen.entry((p.parent, own.clone())).or_insert(0);
        *n += 1;
        let own = if *n > 1 { format!("{own}~{n}") } else { own };
        let id = match p.parent {
            Some(parent) => {
                // The semantics puts a program after the one which contains it.
                let outer = ids.get(parent).unwrap_or_else(|| panic!("program {i} comes before the program {parent} which contains it"));
                format!("{outer}/{own}")
            }
            None => own,
        };
        ids.push(id);
    }
    ids
}

/// The name of a program in its id: its PROGRAM-ID, CLASS-ID and so on, in upper case.
///
/// - The parts of a class which have no name are named by their header: `FACTORY`, `OBJECT`,
///   `CLASS-OBJECT` (Micro Focus, 17.4 "Class-body" of lrooxt in Object COBOL 4.1), and an indexer of
///   Micro Focus `INDEXER`.
/// - A method has its name and its signature, `name(…)` ([`signature`]). A name written as a literal
///   (`METHOD-ID. "show".`) keeps its case: Enterprise COBOL processes it "in a case-sensitive manner"
///   (Enterprise COBOL 6.4 Language Reference, chapter 19, p. 111), and Micro Focus folds the names
///   which a program invokes to lower case only with OOCTRL(+F), for Java (HRLHLHOOXT01).
/// - A program for which none of this gives a name is named by its kind, `PROGRAM`, `METHOD`,
///   `PROPERTY` or `ITERATOR`, so that no id ends with `/`.
/// - `%`, `/`, `~`, `,` and `@` in a name are written `%25`, `%2F`, `%7E`, `%2C` and `%40`: `/` parts the names,
///   `~` comes before the number of a repeated name and `,` parts the parameters of a signature, `@` comes before the unit of a program whose PROGRAM-ID another file has.
pub(crate) fn own_name(p: &Program, sizes: bool) -> String {
    let node = &p.node;
    if node.is_node_named("methodDefinition") {
        let literal = first_named(node, "methodIdParagraph").and_then(|m| m.children().iter().find(|c| c.is_node_named("alphanumericLiteral")).cloned());
        let name = match literal {
            Some(l) => unquoted(&source_words(&l).concat()),
            None if !p.name.trim().is_empty() => p.name.trim().to_uppercase(),
            None => "METHOD".into(),
        };
        return format!("{}({})", escaped(&name), signature(p, sizes).join(","));
    }
    // An iterator of Micro Focus is named by its iteratorName (HRLHLHPDFX14), which the semantics does not take.
    if node.is_node_named("iteratorDefinition") && p.name.trim().is_empty() {
        if let Some(name) = first_named(node, "iteratorName") {
            return escaped(&source_words(&name).concat().to_uppercase());
        }
    }
    // An indexer has no name; the word after INDEXER-ID is its type (GUID-DE841EF9).
    if node.is_node_named("propertyDefinition") && crate::words(node).iter().take(4).any(|w| w.eq_ignore_ascii_case("INDEXER-ID")) {
        return "INDEXER".into();
    }
    if !p.name.trim().is_empty() {
        return escaped(&unquoted(p.name.trim()).to_uppercase());
    }
    let kind = ["factoryDefinition", "instanceDefinition", "classObjectDefinition", "propertyDefinition", "iteratorDefinition"]
        .into_iter()
        .find(|k| node.is_node_named(k));
    match kind {
        Some("factoryDefinition") => "FACTORY".into(),
        Some("instanceDefinition") => "OBJECT".into(),
        Some("classObjectDefinition") => "CLASS-OBJECT".into(),
        Some("propertyDefinition") => "PROPERTY".into(),
        Some("iteratorDefinition") => "ITERATOR".into(),
        _ => "PROGRAM".into(),
    }
}

/// A literal without its quotes.
fn unquoted(text: &str) -> String {
    text.trim().trim_matches(|c| c == '"' || c == '\'').to_string()
}

fn escaped(name: &str) -> String {
    name.replace('%', "%25").replace('/', "%2F").replace('~', "%7E").replace(',', "%2C").replace('@', "%40")
}

/// The parameters of the USING phrase of a method's header, each as `[V:|O:]<type>` (BY VALUE, BY
/// OUTPUT; nothing for BY REFERENCE): the signature of Enterprise COBOL, "the number and types of the
/// formal parameters", without what RETURNING gives, which is no part of it (Enterprise COBOL 6.4
/// Language Reference, "Method signature", p. 111, and "Method overloading", p. 112). So adding,
/// removing or moving another method of the same name does not change the name of this one.
fn signature(p: &Program, sizes: bool) -> Vec<String> {
    let Some(using) = first_named(&p.node, "procedureDivision").and_then(|d| d.child_named("header")).and_then(|h| h.child_named("using")) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for group in using.children().into_iter().filter(|c| c.is_node()) {
        let mode = match group.name() {
            Some("byValue") => "V:",
            Some("byOutput") => "O:",
            Some("params") => "PARAMS:",
            _ => "",
        };
        for a in group.children_named("arg") {
            let data = a.child_named("value").and_then(|v| v.child_named("dataName"));
            let item = data.as_ref().and_then(|d| {
                let name = source_words(d).concat();
                p.items.iter().find(|i| i.section == Section::Linkage && i.parent.is_none() && i.name.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(&name)))
            });
            let ty = match (item, a.child_named("asTypeName")) {
                (_, Some(t)) => t.child_named("typeName").map(|t| source_words(&t).concat().to_uppercase()).unwrap_or_else(|| "?".into()),
                (Some(i), None) => type_of(i, sizes),
                (None, None) => "?".into(),
            };
            out.push(format!("{mode}{}", escaped(&ty)));
        }
    }
    out
}

/// The type of a parameter: its picture, with repeated symbols written `X(3)`, then `:` and its usage
/// unless DISPLAY; a group `G` and its size in bytes, `G?` where that is not known (`sizes` false: the storage rules
/// are not known, T0436; or its layout cannot be told, as with a missing copybook); `[n]` for a table of n.
fn type_of(i: &DataItem, sizes: bool) -> String {
    let mut out = match &i.picture {
        Some(picture) => canonical_picture(&picture.text),
        None if i.is_group() => match (&i.layout, sizes) {
            (Some(l), true) => format!("G{}", l.size),
            _ => "G?".into(),
        },
        None => String::new(),
    };
    let usage = match &i.usage {
        Usage::Display => String::new(),
        Usage::Display1 => "DISPLAY-1".into(),
        Usage::National => "NATIONAL".into(),
        Usage::Binary => "BINARY".into(),
        Usage::NativeBinary => "COMP-5".into(),
        Usage::CompX => "COMP-X".into(),
        Usage::Packed => "PACKED".into(),
        Usage::Float => "COMP-1".into(),
        Usage::Double => "COMP-2".into(),
        Usage::Decimal => "DECIMAL".into(),
        Usage::Unpacked => "UNPACKED".into(),
        Usage::Index => "INDEX".into(),
        Usage::Pointer => "POINTER".into(),
        Usage::ProcedurePointer => "PROCEDURE-POINTER".into(),
        Usage::ObjectReference => "OBJECT".into(),
        Usage::Bit => "BIT".into(),
        Usage::Other(o) => o.to_uppercase(),
    };
    if !usage.is_empty() && !i.is_group() {
        if !out.is_empty() {
            out.push(':');
        }
        out.push_str(&usage);
    }
    if let Some(n) = i.occurs.as_ref().and_then(|o| o.max) {
        out.push_str(&format!("[{n}]"));
    }
    out
}

/// A picture string with each run of one symbol, written out or with a count, as the symbol and the
/// count: `XXX`, `X(3)` and `XX(2)` are all `X(3)`; a symbol once stays as it is.
fn canonical_picture(text: &str) -> String {
    let mut symbols: Vec<(char, u64)> = Vec::new();
    let chars: Vec<char> = text.chars().collect();
    let mut k = 0;
    while k < chars.len() {
        let c = chars[k].to_ascii_uppercase();
        k += 1;
        let mut count = 1;
        if chars.get(k) == Some(&'(') {
            if let Some(end) = chars[k..].iter().position(|&c| c == ')') {
                if let Ok(n) = chars[k + 1..k + end].iter().collect::<String>().trim().parse::<u64>() {
                    count = n;
                    k += end + 1;
                }
            }
        }
        match symbols.last_mut() {
            Some((last, n)) if *last == c => *n += count,
            _ => symbols.push((c, count)),
        }
    }
    symbols.into_iter().map(|(c, n)| if n == 1 { c.to_string() } else { format!("{c}({n})") }).collect()
}

/// The first node with this name below `node`, not `node` itself, in the order of the text.
fn first_named(node: &Rc<Tree>, wanted: &str) -> Option<Rc<Tree>> {
    node.children().iter().find_map(|c| if c.is_node_named(wanted) { Some(c.clone()) } else { first_named(c, wanted) })
}

#[cfg(test)]
mod tests {
    use super::canonical_picture;

    #[test]
    fn pictures_are_written_one_way() {
        assert_eq!(canonical_picture("XXX"), "X(3)");
        assert_eq!(canonical_picture("X(3)"), "X(3)");
        assert_eq!(canonical_picture("XX(2)"), "X(3)");
        assert_eq!(canonical_picture("s9(4)v99"), "S9(4)V9(2)");
        assert_eq!(canonical_picture("X"), "X");
    }
}
