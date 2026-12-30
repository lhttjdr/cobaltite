//! Whether a source unit begins in a text, by its words alone: for a text which the grammar does not read to its end.

use cobaltite_core::data::{Data, Tag};

use crate::decimal_comma::pieces;

/// The paragraphs with the name of a source unit: one for each alternative of `sourceUnit` in Cobol.kg.
const NAMES: [&str; 11] = ["PROGRAM-ID", "FUNCTION-ID", "CLASS-ID", "INTERFACE-ID", "METHOD-ID", "DELEGATE-ID", "ENUM-ID", "ITERATOR-ID", "OPERATOR-ID", "VALUETYPE-ID", "ATTRIBUTE-ID"];

/// The divisions. Micro Focus needs neither the Identification Division nor a name (HRLHLHPDF101, HRLHLHPDFX01), so a program can begin
/// with each of them.
const DIVISIONS: [&str; 5] = ["IDENTIFICATION", "ID", "ENVIRONMENT", "DATA", "PROCEDURE"];

/// Whether a source unit begins in `source`: with the header of a division, or the paragraph with its name. It is one only at the start,
/// also behind a sequence number, or behind a period. Elsewhere the word is a data-name or a special register, and in a comment, a
/// literal or from EXEC to END-EXEC it is no word of COBOL.
pub fn begins_unit(source: &[Data]) -> bool {
    let words: Vec<String> = pieces(source).into_iter().map(|(word, _)| word).collect();
    let is_header = |k: usize| DIVISIONS.contains(&words[k].as_str()) && words.get(k + 1).is_some_and(|next| next == "DIVISION");
    let is_name = |k: usize| NAMES.contains(&words[k].as_str());
    // Behind it an EXEC has no end, so that it is not known where COBOL goes on: a name needs its period then, as `T.PROGRAM-ID` is a column.
    let last_end = words.iter().rposition(|w| w == "END-EXEC");
    let (mut can_begin, mut is_other) = (true, false);
    for (k, word) in words.iter().enumerate() {
        is_other |= matches!(word.as_str(), "EXEC" | "EXECUTE");
        let is_unended = is_other && last_end.is_none_or(|end| k > end);
        let is_heading = is_header(k) || is_name(k) && (!is_unended || words.get(k + 1).is_some_and(|next| next == "."));
        if can_begin && (!is_other || is_unended) && is_heading {
            return true;
        }
        is_other &= word != "END-EXEC";
        can_begin = word == "." || can_begin && is_sequence_number(word);
    }
    begins_in_the_margin(source)
}

/// The number of a line in fixed format, where the text is read in free format.
fn is_sequence_number(word: &str) -> bool {
    word.len() == 6 && word.bytes().all(|b| b.is_ascii_digit())
}

/// Whether a heading begins in the sequence number area, so that it was cut: a source in free format which is read in fixed format.
fn begins_in_the_margin(source: &[Data]) -> bool {
    let tokens: Vec<_> = source.iter().filter_map(Data::as_token).collect();
    tokens.chunk_by(|a, b| a.start().linenumber == b.start().linenumber).filter(|line| line[0].has_tag(Tag::SEQUENCE_NUMBER_AREA)).any(|line| {
        let text: String = line.iter().map(|t| t.text().to_uppercase()).collect();
        let mut words = text.split(|c: char| c.is_whitespace() || c == '.').filter(|w| !w.is_empty());
        let first = words.next().unwrap_or_default();
        NAMES.contains(&first) || DIVISIONS.contains(&first) && words.next() == Some("DIVISION")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A kind of source unit which the grammar gets is one here too.
    #[test]
    fn each_source_unit_of_the_grammar_has_its_name_here() {
        let grammar = include_str!("../kg/Cobol.kg").replace('\r', "");
        let rule = |name: &str| {
            let start = grammar.find(&format!("\ndef {name} =")).or_else(|| grammar.find(&format!("\ndef %nokeywords {name} ="))).or_else(|| grammar.find(&format!("\nprivate def {name} ="))).unwrap_or_else(|| panic!("no rule {name}"));
            let text = &grammar[start + 1..];
            text[..text.find("\nend").unwrap()].lines().map(|l| l.split('#').next().unwrap()).collect::<Vec<_>>().join("\n")
        };
        let words = |text: &str| text.split(|c: char| !c.is_alphanumeric() && c != '-').map(str::to_string).collect::<Vec<_>>();
        let units: Vec<String> = words(&rule("sourceUnit")).into_iter().filter(|w| w.ends_with("Definition") || w.ends_with("Prototype")).collect();
        assert!(units.len() >= 14, "{units:?}");
        let mut found = std::collections::BTreeSet::new();
        for unit in units {
            let paragraph = |text: &str| words(text).into_iter().find(|w| w.ends_with("IdParagraph"));
            // That of a method is in a rule of its own.
            let below = || words(&rule(&unit)).into_iter().find(|w| w.ends_with("Identification")).and_then(|w| paragraph(&rule(&w)));
            let paragraph = paragraph(&rule(&unit)).or_else(below).unwrap_or_else(|| panic!("{unit} has no paragraph with a name"));
            found.insert(words(&rule(&paragraph)).into_iter().find(|w| w.ends_with("-ID")).unwrap_or_else(|| panic!("{paragraph} has no name")));
        }
        assert_eq!(found, NAMES.iter().map(|n| n.to_string()).collect());
    }
}
