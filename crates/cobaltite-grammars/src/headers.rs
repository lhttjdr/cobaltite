//! The headers which can stand behind the program name, or be swallowed by a comment of the Identification Division: one table for the
//! grammar, which takes them there, and for the analysis, which tells of those in a comment. design/program-structure.md, "A header behind
//! the program name".

/// Of what a header is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Division,
    Section,
    Paragraph,
}

/// A header, by its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    pub name: &'static str,
    pub kind: Kind,
    /// The division which it belongs to, or is of.
    pub division: &'static str,
    /// The node of the grammar for what it begins; empty for a paragraph.
    pub node: &'static str,
}

const IDENTIFICATION: &str = "IDENTIFICATION";
const ENVIRONMENT: &str = "ENVIRONMENT";
const DATA: &str = "DATA";
const PROCEDURE: &str = "PROCEDURE";

const fn division(name: &'static str, node: &'static str) -> Header {
    Header { name, kind: Kind::Division, division: name, node }
}

const fn section(name: &'static str, division: &'static str, node: &'static str) -> Header {
    Header { name, kind: Kind::Section, division, node }
}

const fn paragraph(name: &'static str, division: &'static str) -> Header {
    Header { name, kind: Kind::Paragraph, division, node: "" }
}

/// Not IDENTIFICATION DIVISION: the program is in that division already, so these words are none of its headers.
pub const HEADERS: &[Header] = &[
    division(ENVIRONMENT, "environmentDivision"),
    division(DATA, "dataDivision"),
    division(PROCEDURE, "procedureDivision"),
    section("CONFIGURATION", ENVIRONMENT, "configurationSection"),
    section("INPUT-OUTPUT", ENVIRONMENT, "ioSection"),
    section("OBJECT", ENVIRONMENT, "objectSection"),
    section("EXTERNAL-PROGRAM", ENVIRONMENT, "externalProgramSection"),
    section("FILE", DATA, "fileSection"),
    section("WORKING-STORAGE", DATA, "workingStorageSection"),
    section("LOCAL-STORAGE", DATA, "localStorageSection"),
    section("THREAD-LOCAL-STORAGE", DATA, "threadLocalStorageSection"),
    section("OBJECT-STORAGE", DATA, "objectStorageSection"),
    section("EXTENDED-STORAGE", DATA, "extendedStorageSection"),
    section("BASED-STORAGE", DATA, "basedStorageSection"),
    section("CONSTANT", DATA, "constantSection"),
    section("LINKAGE", DATA, "linkageSection"),
    section("COMMUNICATION", DATA, "communicationSection"),
    section("REPORT", DATA, "reportSection"),
    section("SCREEN", DATA, "screenSection"),
    section("WINDOW", DATA, "windowSection"),
    section("SUBSCHEMA", DATA, "subschemaSection"),
    paragraph("AUTHOR", IDENTIFICATION),
    paragraph("INSTALLATION", IDENTIFICATION),
    paragraph("DATE-WRITTEN", IDENTIFICATION),
    paragraph("DATE-COMPILED", IDENTIFICATION),
    paragraph("DATE-MODIFIED", IDENTIFICATION),
    paragraph("SECURITY", IDENTIFICATION),
    paragraph("REMARKS", IDENTIFICATION),
    paragraph("OPTIONS", IDENTIFICATION),
    paragraph("SOURCE-COMPUTER", ENVIRONMENT),
    paragraph("OBJECT-COMPUTER", ENVIRONMENT),
    paragraph("SPECIAL-NAMES", ENVIRONMENT),
    paragraph("REPOSITORY", ENVIRONMENT),
    paragraph("FILE-CONTROL", ENVIRONMENT),
    paragraph("I-O-CONTROL", ENVIRONMENT),
];

/// How many words [`header_at`] looks at.
pub const WORDS: usize = 3;

/// The header which begins with the first of `words`, which are in capitals. Its whole form is asked, as the words can be those of a
/// comment: `PROCEDURE DIVISION OF THE OLD PROGRAM.` and `AUTHOR JOHN SMITH.` are none. `OPTIONS` is a header only where the dialect
/// has the OPTIONS paragraph (`options_paragraph`: GnuCOBOL and ISO 2002 and later).
pub fn header_at(words: &[&str], options_paragraph: bool) -> Option<Header> {
    let word = |k: usize| words.get(k).copied().unwrap_or_default();
    HEADERS.iter().copied().find(|h| {
        (options_paragraph || h.name != "OPTIONS")
            && h.name == word(0)
            && match h.kind {
                Kind::Division => word(1) == "DIVISION" && (word(2) == "." || h.name == PROCEDURE && matches!(word(2), "USING" | "CHAINING" | "RETURNING")),
                Kind::Section => word(1) == "SECTION" && word(2) == ".",
                Kind::Paragraph => word(1) == ".",
            }
    })
}

impl Header {
    /// `PROCEDURE DIVISION`, `LINKAGE SECTION`, `AUTHOR`.
    pub fn title(&self) -> String {
        match self.kind {
            Kind::Division => format!("{} DIVISION", self.name),
            Kind::Section => format!("{} SECTION", self.name),
            Kind::Paragraph => self.name.to_string(),
        }
    }

    /// Whether the same header, or that of its division, begins with these two words of area A, whatever stands behind them. A program has
    /// each once, so then this one cannot be the header.
    pub(crate) fn is_again(&self, word: &str, next: &str) -> bool {
        // The program is in the Identification Division already.
        let is_division = self.division != IDENTIFICATION && word == self.division && next == "DIVISION";
        is_division
            || word == self.name
                && match self.kind {
                    Kind::Division => false,
                    Kind::Section => next == "SECTION",
                    Kind::Paragraph => next == ".",
                }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str) -> Option<String> {
        let words: Vec<&str> = text.split_whitespace().collect();
        header_at(&words, false).map(|h| h.title())
    }

    /// OPTIONS is a header where the dialect has the OPTIONS paragraph: GnuCOBOL and ISO 2002 and later.
    #[test]
    fn options_is_a_header_only_where_the_dialect_has_the_paragraph() {
        let words = ["OPTIONS", ".", "ARITHMETIC"];
        assert_eq!(header_at(&words, false), None);
        assert_eq!(header_at(&words, true).map(|h| h.title()).as_deref(), Some("OPTIONS"));
        assert_eq!(header_at(&["OPTIONS", "IS", "."], true), None);
    }

    /// Micro Focus: HRLHLHCPRO01U984 to 986 (ED 2.1 en).
    #[test]
    fn a_header_is_asked_for_its_whole_form() {
        for (text, header) in [
            ("PROCEDURE DIVISION .", "PROCEDURE DIVISION"),
            ("PROCEDURE DIVISION USING P", "PROCEDURE DIVISION"),
            ("PROCEDURE DIVISION CHAINING P", "PROCEDURE DIVISION"),
            ("PROCEDURE DIVISION RETURNING P", "PROCEDURE DIVISION"),
            ("DATA DIVISION . SEE", "DATA DIVISION"),
            ("LINKAGE SECTION .", "LINKAGE SECTION"),
            ("SPECIAL-NAMES . NONE", "SPECIAL-NAMES"),
            ("AUTHOR . ME", "AUTHOR"),
        ] {
            assert_eq!(at(text).as_deref(), Some(header), "{text}");
        }
        for text in ["PROCEDURE DIVISION OF THE OLD", "PROCEDURE DIVISION SECTION 5", "PROCEDURE DIVISION", "DATA DIVISION USING P", "DATA IS SMALL", "LINKAGE SECTION OF IT", "AUTHOR JOHN", "IDENTIFICATION DIVISION .", "ID DIVISION .", "THE PROCEDURE DIVISION .", ""] {
            assert_eq!(at(text), None, "{text}");
        }
    }

    /// The headers of the divisions and sections in the grammar and in the table are the same, and each name of a paragraph is a word
    /// of the grammar.
    #[test]
    fn the_table_has_the_headers_of_the_grammar() {
        let grammar = include_str!("../kg/Cobol.kg").replace('\r', "");
        let mut found = std::collections::BTreeSet::from(["PROCEDURE DIVISION".to_string()]);
        for line in grammar.lines().map(|l| l.split('#').next().unwrap()) {
            let Some((_, mut rest)) = line.split_once(" header:").or_else(|| line.split_once("[header:")) else { continue };
            let mut text = String::new();
            // Without the marks, as `%except(MF<5)`.
            while let Some((before, mark)) = rest.split_once('%') {
                text.push_str(before);
                rest = mark.split_once(')').unwrap().1;
            }
            text.push_str(rest);
            let words: Vec<String> = text.split_whitespace().map(|w| w.trim_matches(['(', ')', '\'', '[', ']']).to_string()).filter(|w| !w.is_empty()).collect();
            let [name, what, ..] = words.as_slice() else { panic!("{line}") };
            // Not that of the Identification Division, `(ID | IDENTIFICATION) DIVISION`. The others are those of paragraphs.
            if name != "ID" && matches!(what.as_str(), "SECTION" | "DIVISION") {
                found.insert(format!("{name} {what}"));
            }
        }
        let own: std::collections::BTreeSet<String> = HEADERS.iter().filter(|h| h.kind != Kind::Paragraph).map(Header::title).collect();
        assert_eq!(own, found);
        for h in HEADERS {
            match h.kind {
                Kind::Paragraph => assert!(grammar.split(|c: char| !c.is_alphanumeric() && c != '-').any(|w| w == h.name), "{h:?}"),
                _ => assert!(grammar.contains(&format!("\ndef {} =", h.node)), "{h:?} has no such rule"),
            }
        }
    }
}
