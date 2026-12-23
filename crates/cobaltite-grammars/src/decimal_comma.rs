//! Where `DECIMAL-POINT IS COMMA` is in force, read from the source before it is parsed, as the
//! grammar takes numeric literals by it (`decimal` in `CobolPreprocessing.kg`, T0341).
//!
//! - The clause exchanges the functions of comma and period in numeric literals: [MF] Special-Names
//!   paragraph, HRLHLHPDF205 (Enterprise Developer 2.1 to 11.0); ISO/IEC 1989:2002 12.2.6, general
//!   rule 14 (p. 205 of the FCD of 2001); [IBM] Enterprise COBOL 6.4 Language Reference, p. 131.
//! - It applies to the programs which its program contains: "All clauses specified in the
//!   Special-Names paragraph for a source element also apply to source elements contained within
//!   that source element" (HRLHLHPDF205); ISO/IEC 1989:2002 12.2.3, general rule 1 (p. 191). cobc
//!   3.2 reads `1,5` as 1,5 in a contained program and as 1 and 5 in the next program after `END
//!   PROGRAM` (measured 2026-12-23).
//! - A source unit ends with its end marker or with the source, and includes the source units in it;
//!   one which precedes another has an end marker (ISO/IEC 1989:2002 10.2, p. 171, and 10.6.2, syntax
//!   rule 1, p. 176). So a program starts at its `PROGRAM-ID` (or `FUNCTION-ID`, `CLASS-ID`,
//!   `INTERFACE-ID`, `METHOD-ID`), and one which starts before its end marker is contained in it.
//! - Where a program has a COPY which was not expanded (a parse without preprocessing, or a copybook
//!   which was not found) before its data or procedure division, or before its PROGRAM-ID, the clause
//!   may be in it: the decimal point is not known there, nor in the programs which it contains, unless
//!   the clause is in the source.

use cobaltite_core::data::{Data, Tag};
use cobaltite_core::decimal_comma::{CommaBetweenDigits, DecimalComma, DecimalPoint};

use crate::dialects::Dialect;

/// [`decimal_comma`], with what a comma right between two digits is in the dialect (`dialect` or
/// `strict`, whichever is given) where the period is the decimal point, as in `ADD 1,2 TO A`:
///
/// - A comma is a separator only with a space after it ([MF] Separators HRLHLHCLANU904; ISO/IEC
///   1989:2002 8.3.2, p. 83; [IBM] Enterprise COBOL 6.4 Language Reference, Separators, p. 49), so
///   `1,2` is one character-string and no literal: refused.
/// - [MF] In subscripts it is a separator: DPC-IN-SUBSCRIPT (HRCDRHCDIRCG of Visual COBOL 11.0) makes
///   it the decimal point there only with DECIMAL-POINT IS COMMA, so `E(1,2)` has two subscripts
///   otherwise. Without a dialect it is the same, as it was before T0341.
/// - [GnuCOBOL] cobc 3.2 takes it as a separator anywhere: `ADD 1,2 TO A` adds 1 and 2 (measured
///   2026-12-23).
pub fn decimal_comma_of(dialect: Option<Dialect>) -> impl FnOnce(&[Data]) -> DecimalComma {
    let comma_between_digits = match dialect.map(|d| d.name) {
        Some("GC") => CommaBetweenDigits::Separates,
        Some("MF") | None => CommaBetweenDigits::SeparatesSubscripts,
        Some(_) => CommaBetweenDigits::Refused,
    };
    move |source| {
        let mut found = decimal_comma(source);
        found.comma_between_digits = comma_between_digits;
        found
    }
}

/// Where the clause is in force in `source`, the whole stream which the parser reads.
pub fn decimal_comma(source: &[Data]) -> DecimalComma {
    let may_matter = |t: &cobaltite_core::data::TokenRef| {
        let text = t.text();
        text.len() >= 4 && is_text(t) && ["DECIMAL", "COPY"].iter().any(|w| text.to_ascii_uppercase().contains(w))
    };
    if !source.iter().any(|d| d.as_token().is_some_and(may_matter)) {
        return DecimalComma::default();
    }
    let pieces = pieces(source);
    let word = |k: usize| pieces.get(k).map_or("", |(p, _)| p.as_str());

    #[derive(Clone, Copy, PartialEq)]
    enum Own {
        Nothing,
        Comma,
        /// Copies a copybook which was not expanded before its data or procedure division.
        Copied,
    }
    struct Program {
        parent: Option<usize>,
        own: Own,
        /// Before its data or procedure division, where the clause may be.
        in_header: bool,
    }
    let mut programs: Vec<Program> = Vec::new();
    let mut open: Vec<usize> = Vec::new();
    // From which item on which program is in force, in the order of the items.
    let mut starts: Vec<(usize, Option<usize>)> = Vec::new();
    // A copybook outside of every program, which may hold the start of the next one.
    let mut copied_outside = false;
    for (k, (piece, at)) in pieces.iter().enumerate() {
        match piece.as_str() {
            "PROGRAM-ID" | "FUNCTION-ID" | "CLASS-ID" | "INTERFACE-ID" | "METHOD-ID" => {
                let parent = open.last().copied();
                let own = if parent.is_none() && std::mem::take(&mut copied_outside) { Own::Copied } else { Own::Nothing };
                programs.push(Program { parent, own, in_header: true });
                open.push(programs.len() - 1);
                starts.push((*at, Some(programs.len() - 1)));
            }
            "DECIMAL-POINT" if word(k + 1) == "COMMA" || (word(k + 1) == "IS" && word(k + 2) == "COMMA") => {
                let current = match open.last() {
                    Some(&p) => p,
                    // A program without a PROGRAM-ID paragraph, which Micro Focus allows: it starts
                    // after the program before it.
                    None => {
                        programs.push(Program { parent: None, own: Own::Nothing, in_header: true });
                        let p = programs.len() - 1;
                        match starts.last_mut() {
                            Some((_, program @ None)) => *program = Some(p),
                            _ => starts.insert(0, (0, Some(p))),
                        }
                        open.push(p);
                        p
                    }
                };
                programs[current].own = Own::Comma;
            }
            "COPY" => match open.last() {
                Some(&p) if programs[p].in_header && programs[p].own == Own::Nothing => programs[p].own = Own::Copied,
                Some(_) => {}
                None => copied_outside = true,
            },
            "DATA" | "PROCEDURE" if word(k + 1) == "DIVISION" => {
                if let Some(&p) = open.last() {
                    programs[p].in_header = false;
                }
            }
            "END" if matches!(word(k + 1), "PROGRAM" | "FUNCTION" | "CLASS" | "INTERFACE" | "METHOD") => {
                if open.pop().is_some() {
                    starts.push((*at, open.last().copied()));
                }
            }
            _ => {}
        }
    }

    // Parents come before the programs which they contain.
    let mut points: Vec<DecimalPoint> = Vec::with_capacity(programs.len());
    for program in &programs {
        let inherited = program.parent.map(|p| points[p]);
        let point = match (program.own, inherited) {
            (Own::Comma, _) | (_, Some(DecimalPoint::Comma)) => DecimalPoint::Comma,
            (Own::Copied, _) | (_, Some(DecimalPoint::Unknown)) => DecimalPoint::Unknown,
            _ => DecimalPoint::Period,
        };
        points.push(point);
    }
    let mut found = DecimalComma::default();
    let mut next = 0;
    let mut point = DecimalPoint::Period;
    for (i, d) in source.iter().enumerate() {
        while next < starts.len() && starts[next].0 <= i {
            point = starts[next].1.map_or(DecimalPoint::Period, |p| points[p]);
            next += 1;
        }
        if let Some(t) = d.as_token() {
            found.add_token(t, point);
        }
    }
    found
}

fn is_text(t: &cobaltite_core::data::TokenRef) -> bool {
    t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.has_any_tag(&[Tag::COMMENT, Tag::SKIPPED, Tag::COMPILER_DIRECTIVE, Tag::STRING]) && !t.text().trim().is_empty()
}

/// The program text, upper case, with each word in one piece (a word with digits or hyphens is
/// several tokens), and the item where each piece starts.
fn pieces(source: &[Data]) -> Vec<(String, usize)> {
    let mut pieces: Vec<(String, usize)> = Vec::new();
    let mut goes_on = false;
    for (i, d) in source.iter().enumerate() {
        let Some(t) = d.as_token().filter(|t| is_text(t)) else {
            goes_on = false;
            continue;
        };
        let is_word = t.text().chars().all(|c| c.is_alphanumeric() || matches!(c, '-' | '_'));
        match pieces.last_mut() {
            Some((last, _)) if goes_on && is_word => last.push_str(&t.text().to_uppercase()),
            _ => pieces.push((t.text().to_uppercase(), i)),
        }
        goes_on = is_word;
    }
    pieces
}
