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
/// and the interface after FOR, so this is only for methods which differ in neither, and for programs with
/// one PROGRAM-ID in one file. Enterprise COBOL does not accept such methods; for Micro Focus no page tells
/// whether two may differ only in the type parameters of a generic method, which are not in the id. Programs with one PROGRAM-ID in two files are told apart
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
///   Micro Focus `INDEXER`. The class initialization code, the PROCEDURE DIVISION of a class of Micro Focus,
///   is `INITIALIZATION` in the class object whose data it sets (11.4.2 of opclap in Server Express 2.0).
/// - A method has its name and its signature, `name(…)` ([`signature`]). A name written as a literal
///   (`METHOD-ID. "show".`) keeps its case: Enterprise COBOL processes it "in a case-sensitive manner"
///   (Enterprise COBOL 6.4 Language Reference, chapter 19, p. 111), and Micro Focus folds the names
///   which a program invokes to lower case only with OOCTRL(+F), for Java (HRLHLHOOXT01).
/// - An indexer or iterator of Micro Focus with parameters has its signature as well, `INDEXER(V:STRING)`: the
///   compiler tells indexers by theirs (COBCH1834 and COBCH1837 name the indexer by its signature).
/// - An operator of Micro Focus is `OPERATOR` with its symbol and signature, `OPERATOR +(V:TYPE C,V:TYPE C)`, and
///   ` RETURNING ` with the type for `IMPLICIT` and `EXPLICIT` (HRLHLHPDFX11).
/// - A method, property or indexer of Micro Focus which implements a member of an interface has ` FOR ` and the
///   interface at the end ([`implemented`]): one class can have a member of one name and signature for each of two
///   interfaces.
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
        return format!("{}({}){}", escaped(&name), signature(p, sizes).join(","), implemented(node, "methodIdParagraph"));
    }
    // An iterator of Micro Focus is named by its iteratorName (HRLHLHPDFX14), which the semantics does not take.
    if node.is_node_named("iteratorDefinition") && p.name.trim().is_empty() {
        if let Some(name) = first_named(node, "iteratorName") {
            return format!("{}{}", escaped(&source_words(&name).concat().to_uppercase()), parameters(p, sizes));
        }
    }
    // An indexer has no name; the word after INDEXER-ID is its type (GUID-DE841EF9).
    if node.is_node_named("propertyDefinition") && crate::words(node).iter().take(4).any(|w| w.eq_ignore_ascii_case("INDEXER-ID")) {
        return format!("INDEXER{}{}", parameters(p, sizes), implemented(node, "propertyIdParagraph"));
    }
    // Two conversions can differ in what they return alone, as "either the formal parameter or the return value must be of the
    // class" (HRLHLHPDFX11).
    if let Some(symbol) = cobaltite_semantics::operator_symbol(node) {
        let returned = Some(()).filter(|_| matches!(symbol.as_str(), "IMPLICIT" | "EXPLICIT")).and_then(|_| returned_type(node));
        let returned = returned.map(|t| format!(" RETURNING {}", escaped(&t))).unwrap_or_default();
        return format!("OPERATOR {}({}){returned}", escaped(&symbol), signature(p, sizes).join(","));
    }
    if !p.name.trim().is_empty() {
        let end = match node.name() {
            Some("propertyDefinition") => implemented(node, "propertyIdParagraph"),
            Some("iteratorDefinition") => parameters(p, sizes),
            _ => String::new(),
        };
        return format!("{}{end}", escaped(&unquoted(p.name.trim()).to_uppercase()));
    }
    if node.is_node_named(cobaltite_semantics::class_body::INITIALIZATION) {
        return "INITIALIZATION".into();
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

/// The type after AS of what the header of an operator returns, in its procedure division or after its symbol.
fn returned_type(node: &Rc<Tree>) -> Option<String> {
    let header = first_named(node, "procedureDivision").and_then(|d| d.child_named("header"));
    let returning = header.and_then(|h| h.child_named("returning")).or_else(|| first_named(node, "operatorIdParagraph"));
    returning.filter(|r| r.has_child("typeName")).map(|r| declared_type(&r))
}

/// The [`signature`] of an indexer or iterator in parentheses, nothing where it has no parameters.
fn parameters(p: &Program, sizes: bool) -> String {
    let types = signature(p, sizes);
    if types.is_empty() { String::new() } else { format!("({})", types.join(",")) }
}

/// ` FOR ` and the interface whose member a method, property or indexer implements, as its header has it; nothing
/// without FOR. The classes of Visual COBOL 12.0 with two of one name and signature: BasicAlarm (Methods,
/// L~sgAzfTLui2B4yRxcgBDA), TwoIndexers (Indexers, hpb6irkJFZ4S1uqBlYGNUQ) and PropertyReadOnly (Properties,
/// dLahgtQ6pP8hqfYP2Yzl2g).
fn implemented(node: &Rc<Tree>, header: &str) -> String {
    let interface = first_named(node, header).and_then(|h| h.child_named("typeSpecifier"));
    interface.map(|t| format!(" FOR {}", escaped(&type_words(&t)))).unwrap_or_default()
}

/// A literal without its quotes.
fn unquoted(text: &str) -> String {
    text.trim().trim_matches(|c| c == '"' || c == '\'').to_string()
}

fn escaped(name: &str) -> String {
    name.replace('%', "%25").replace('/', "%2F").replace('~', "%7E").replace(',', "%2C").replace('@', "%40")
}

/// The parameters of a method, indexer or iterator, those in parentheses after its name and those of the USING phrase of its procedure
/// division header, each as `[V:|O:|PARAMS:]<type>` (BY VALUE, BY OUTPUT, PARAMS; nothing for BY REFERENCE). Without
/// a phrase, one in parentheses is BY VALUE, and one of USING BY REFERENCE, but BY VALUE in an extension method
/// (Method Signature of Visual COBOL 12.0, 7q~YZ3dnYR3rTZvKOxVlJA) and in an indexer or iterator, which "cannot have
/// reference parameters" (COBCH1666). A phrase of USING holds until the next one; in
/// parentheses it is for its own parameter alone, as the same page says there that "each parameter must specify a
/// parameter passing mode before it, otherwise passing mode defaults to by VALUE". This is the signature of Enterprise COBOL, "the number and types of the
/// formal parameters", without what RETURNING gives, which is no part of it (Enterprise COBOL 6.4
/// Language Reference, "Method signature", p. 111, and "Method overloading", p. 112). So adding,
/// removing or moving another method of the same name does not change the name of this one.
fn signature(p: &Program, sizes: bool) -> Vec<String> {
    let mut out = Vec::new();
    let paragraph = match p.node.name() {
        Some("propertyDefinition") => "propertyIdParagraph",
        Some("iteratorDefinition") => "iteratorIdParagraph",
        Some("operatorDefinition") => "operatorIdParagraph",
        _ => "methodIdParagraph",
    };
    let mut is_by_value = matches!(paragraph, "propertyIdParagraph" | "iteratorIdParagraph");
    if let Some(id) = first_named(&p.node, paragraph) {
        is_by_value |= has_word(&id, "EXTENSION");
        for a in id.children_named("formalParameter") {
            let mode = if has_word(&a, "REFERENCE") {
                ""
            } else if has_word(&a, "OUTPUT") {
                "O:"
            } else if has_word(&a, "PARAMS") {
                "PARAMS:"
            } else {
                "V:"
            };
            out.push(format!("{mode}{}", escaped(&declared_type(&a))));
        }
    }
    // The header of an indexer is no procedure division; one below it would be that of an accessor.
    let division = match paragraph {
        "propertyIdParagraph" => p.node.child_named("procedureDivisionHeader"),
        _ => first_named(&p.node, "procedureDivision"),
    };
    let Some(using) = division.and_then(|d| d.child_named("header")).and_then(|h| h.child_named("using")) else {
        return out;
    };
    for group in using.children().into_iter().filter(|c| c.is_node()) {
        let mode = match group.name() {
            Some("byValue") => "V:",
            Some("byOutput") => "O:",
            Some("params") => "PARAMS:",
            Some("byReference") if is_by_value && !has_word(&group, "REFERENCE") => "V:",
            _ => "",
        };
        let parts: Vec<Rc<Tree>> = group.children().into_iter().filter(|c| c.is_node()).collect();
        for (k, a) in parts.iter().enumerate().filter(|(_, a)| a.is_node_named("arg")) {
            let data = a.child_named("value").and_then(|v| v.child_named("dataName"));
            let item = data.as_ref().and_then(|d| {
                let name = source_words(d).concat();
                let is_it = |i: &&DataItem| i.parent.is_none() && i.name.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(&name));
                // [MF] One of another section gets a copy (HRLHLHDPF602).
                p.items.iter().filter(|i| i.section == Section::Linkage).find(is_it).or_else(|| p.items.iter().find(is_it))
            });
            // The grammar has the AS phrase after the parameter, not in it.
            let ty = match (item, parts.get(k + 1).filter(|n| n.is_node_named("asTypeName"))) {
                (_, Some(t)) => declared_type(t),
                (Some(i), None) => type_of(i, sizes),
                (None, None) => "?".into(),
            };
            out.push(format!("{mode}{}", escaped(&ty)));
        }
    }
    out
}

/// Whether `node` has this word itself, not in a node below it, as a name would be.
fn has_word(node: &Rc<Tree>, word: &str) -> bool {
    node.child_tokens().iter().any(|t| t.text().trim().eq_ignore_ascii_case(word))
}

/// The words of a type in upper case, one space between two words and none at a bracket, so that
/// `List[String, Foo]` and `List [ String Foo ]` are one. TYPE stays where it is written: without it the word can be a
/// class-name of the REPOSITORY, which may stand for another type.
fn type_words(name: &Rc<Tree>) -> String {
    let spaced = source_words(name).join(" ").to_uppercase().replace(',', " ").replace('[', " [ ").replace(']', " ] ").replace('?', " ? ");
    let words = spaced.split_whitespace().collect::<Vec<_>>().join(" ");
    words.replace(" [ ", "[").replace(" ]", "]").replace(" ?", "?")
}

/// The type after AS in `node` ([`type_words`]), then a table as `[n]` or `[ANY]` for each dimension of OCCURS, `[]`
/// where it has none (type-specifier, GUID-C37C8AC1).
fn declared_type(node: &Rc<Tree>) -> String {
    let Some(name) = node.child_named("typeName") else { return "?".into() };
    let mut out = type_words(&name);
    let (mut is_table, mut dimensions) = (false, String::new());
    for c in node.children().iter().skip_while(|c| !c.is_node_named("typeName")).skip(1) {
        if let Some(t) = c.token() {
            match t.text().trim().to_uppercase().as_str() {
                "OCCURS" => is_table = true,
                "ANY" if is_table => dimensions.push_str("[ANY]"),
                // The default value of an optional parameter is no part of its type.
                "=" => break,
                _ => {}
            }
        } else if is_table && c.is_node_named("integer") {
            dimensions.push_str(&format!("[{}]", source_words(c).concat()));
        } else {
            break;
        }
    }
    if is_table {
        out.push_str(if dimensions.is_empty() { "[]" } else { &dimensions });
    }
    out
}

/// The type of a parameter without AS: its picture, with repeated symbols written `X(3)`, then `:` and its usage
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
        // With the number of bytes, by which two methods can differ (HRLHLHPDF40Q).
        Usage::Binary => i.usage_bytes.map_or("BINARY".into(), |n| format!("BINARY({n})")),
        Usage::NativeBinary => i.usage_bytes.map_or("COMP-5".into(), |n| format!("COMP-5({n})")),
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
    match i.occurs {
        Some(o) if o.unbounded => out.push_str("[*]"),
        Some(o) => out.extend(o.max.map(|n| format!("[{n}]"))),
        None => {}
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
