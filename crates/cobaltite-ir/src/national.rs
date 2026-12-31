//! Items and literals with national characters, in UTF-16, and with DBCS
//! characters. National ones only of IBM: cobc 3.2 puts characters of one byte into its
//! national items, and of Micro Focus it is not known. DBCS ones of IBM, and of Micro Focus
//! with the directive DBCS when the code page is known (see [`Lowerer::micro_focus_dbcs`]).

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_core::util::DoubleByteCode;
use cobaltite_runtime::{expanded_picture, national, DbcsForm, Editing, NcharCode, Number, Signs, Repr, SignPlace};
use cobaltite_semantics::{self as sem, Category, Usage};

use crate::lower::Lowerer;
use crate::operands::{unquoted, Value};
use crate::syntax::{error, text_of, unsupported, Result};
use crate::*;

/// The code page of UTF-8, for NATIONAL-OF and DISPLAY-OF.
const UTF_8: i128 = 1208;

/// [MF] What a value lowered where a DBCS literal can be is (`value_or_dbcs_literal`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DbcsLiteral {
    /// No DBCS literal.
    No,
    /// A DBCS literal: G"...", N"...", or the value of a level 88 of an item of class DBCS or NCHAR.
    Literal,
    /// A quoted literal of DBCS characters only, which `old_nchar_literal` takes for an NCHAR literal up to level 15
    /// (AMC white paper "Visual COBOL アプリケーション互換性ガイド", 6.1 item 2).
    Quoted,
    /// No DBCS literal, but a boolean one, `B"1010"`, or the value of a level 88 of a bit data item: see `bits.rs`.
    Boolean,
    /// No DBCS literal, but a `B"1010"` which is a number (BINLIT, GUID-9B910ADC), whose size as characters no page tells:
    /// see `binary_number`.
    Binary,
}

impl DbcsLiteral {
    pub(crate) fn is(self) -> bool {
        matches!(self, DbcsLiteral::Literal | DbcsLiteral::Quoted)
    }
}

impl From<bool> for DbcsLiteral {
    fn from(is: bool) -> Self {
        if is { DbcsLiteral::Literal } else { DbcsLiteral::No }
    }
}

impl Operand {
    /// Whether it has characters in UTF-16, also those of a number.
    pub fn is_national(&self) -> bool {
        match self {
            Operand::Item(p) => p.kind.is_national(),
            Operand::National(_) | Operand::Figurative(Figurative::AllNational(_)) => true,
            Operand::Function(f) => f.is_national,
            _ => false,
        }
    }

    pub(crate) fn is_dbcs(&self) -> bool {
        matches!(self, Operand::Item(p) if matches!(*p.kind, Kind::Dbcs(..)))
    }

    /// The DBCS space of an item of Micro Focus with DBCS characters.
    pub(crate) fn dbcs_space(&self) -> Option<[u8; 2]> {
        match self {
            Operand::Item(p) => match *p.kind {
                Kind::Dbcs(space, ..) => space,
                _ => None,
            },
            _ => None,
        }
    }
}

impl Lowerer<'_> {
    /// Whether JSON and XML statements and their registers are those of Micro Focus.
    pub(crate) fn markup_of_micro_focus(&self) -> bool {
        self.dialect().json_and_xml_of_micro_focus
    }

    /// What follows from the dialect in whose syntax the program is written.
    pub(crate) fn dialect(&self) -> &'static cobaltite_rules::of_dialect::OfDialect {
        self.program.settings.rules.dialect()
    }

    /// Refuses `what` for all but IBM. The dialects whose manuals tell what national items are, but by
    /// an option or a platform which the rules of Cobaltite do not have, are refused with that option and
    /// its page; those which have no national items say so (docs/dialects/compatibility/execution.md, "National and DBCS
    /// items of other dialects"). They come first, as their rules for executing programs may be borrowed.
    pub fn needs_national(&self, what: &str, node: &Tree) -> Result<()> {
        let syntax = self.program.settings.rules.syntax.as_deref().unwrap_or_default();
        if let Some(why) = other_dialect_national(self.program.settings.rules.dialect_for_texts()) {
            return error(node, format!("not supported: {what}, {why}"));
        }
        if self.rules.is_limited() {
            return Ok(());
        }
        let why = match () {
            _ if self.rules.is_exact() => "cobc 3.2 has not finished them".to_string(),
            // See "National and DBCS items of Micro Focus" in docs/dialects/compatibility/national-dbcs.md.
            _ if self.program.settings.rules.dialect_for_texts().0 == "MF" => "the manuals of Micro Focus do not tell how they are displayed, compared or converted from other \
                 classes, and their bytes depend on the code page of the locale and the byte order of the machine"
                .to_string(),
            _ => format!("no manual in reference/ tells which encoding {} gives them", if syntax.is_empty() { "this dialect" } else { syntax }),
        };
        error(node, format!("not supported: {what}, as they are only for IBM: {why}"))
    }

    /// Why items with USAGE UTF-8 (`PIC U`) and UTF-8 literals (`U"..."`) are refused. IBM: their encoding is known, UTF-8
    /// of CCSID 1208 whatever CODEPAGE says (Enterprise COBOL 6.4 Language Reference, pp. 7-8; Programming Guide, p. 353),
    /// but the runtime has none of their three forms, nor their moves, comparisons and functions. Micro Focus: they come
    /// with Visual COBOL and Enterprise Developer 6.0, level MF"21" (PICTURE, HRLHLHPDF40G; directive MF, HRCDRHCDIR4E),
    /// and are refused below it as not in that version; from it the rules of their pages (UTF-8 data, GUID-ED574236) are
    /// not executed yet (docs/dialects/compatibility/national-dbcs.md, "National and DBCS items of Micro Focus"; docs/evidence/micro-focus.md#mf-pic-u).
    pub(crate) fn utf8_refused(&self) -> String {
        match self.program.settings.rules.dialect_for_texts().0 {
            "IBM" => "they are in UTF-8, CCSID 1208 (Enterprise COBOL 6.4 Language Reference, pp. 7-8), but are not \
                 executed yet: PIC U(n) reserves 4 bytes a character, padded with UTF-8 blanks (p. 176), PIC U BYTE-LENGTH n \
                 holds n bytes of characters (p. 207) and DYNAMIC LENGTH as many as it is given (p. 195), and the runtime has \
                 none of these items, nor their moves, comparisons and functions"
                .into(),
            "MF" => match self.program.settings.rules.mf_level() {
                Some(level) if level < 21 => format!(
                    "Micro Focus has them from Visual COBOL and Enterprise Developer 6.0, level MF\"21\" (PICTURE, \
                     HRLHLHPDF40G; the levels of the directive MF, HRCDRHCDIR4E), not at level {level}"
                ),
                _ => "Micro Focus has them from Visual COBOL and Enterprise Developer 6.0, level MF\"21\" (HRCDRHCDIR4E), \
                     but they are not executed yet: PIC U(n) reserves 4 bytes a character, padded with x'20' and cut on a \
                     character boundary (GUID-ED574236), PIC U BYTE-LENGTH n exactly n bytes (HRLHLHPDF40G), VALUE converts \
                     alphanumeric literals to UTF-8 (HRLHLHPDF40R), U and UX literals are checked as UTF-8 \
                     (GUID-03D75585), MOVE converts other senders to UTF-8 (HRLHLHPDFA02), a comparison pads with UTF-8 \
                     blanks and ignores the collating sequence (HRLHLHPDF60C), GROUP-USAGE UTF-8 holds only BYTE-LENGTH \
                     items (HRLHLHPDF40V), LENGTH counts characters (HRLHLHPDF70O) and DISPLAY-PICU of 8.0 converts them \
                     for display (GUID-D7ABC936), and the runtime has none of these items, nor their moves, comparisons \
                     and functions"
                    .into(),
            },
            _ => "among the manuals in reference/ only those of IBM Enterprise COBOL 6.4 (Language Reference, pp. 7-8) and \
                 of Micro Focus from Visual COBOL and Enterprise Developer 6.0 (HRLHLHPDF40G) have them"
                .into(),
        }
    }

    /// [MF] The DBCS space of items and literals of class DBCS, or why they are refused. They are those of
    /// the directive DBCS (HRLHLHDBCS01), and PIC N and N literals of class NCHAR with NCHAR"2" (HRCDRHCDIR4J),
    /// whose MOVE from alphanumeric items converts the characters of one byte (HRLHLHEDBC0Y, `nchar_converted`). `n`: PIC N
    /// or an N literal, which DBCS"3" allows (HRCDRHCDIR2I). The space is that of the code page with DBSPACE, X'8140' in
    /// Shift JIS and X'A1A1' in EUC (the space B inserts, HRLHLHEDBC0N), and with NODBSPACE x"2020"
    /// (HRCDRHCDIR2J); NCHAR"2" sets DBSPACE. The code page is that of the source, as Micro Focus takes that of the locale.
    /// DBSPACE is that of the statement or data description being lowered (`sem::Program::dbcs_space_turned`).
    pub(crate) fn micro_focus_dbcs(&self, n: bool) -> std::result::Result<[u8; 2], String> {
        let settings = &self.program.settings;
        // PIC G and G literals are of the directive DBCS (HRCDRHCDIR2I), which NCHAR excludes, also where DBCS"3"
        // is only the default of the platform (HRCDRHCDIR4J).
        if !n && settings.nchar {
            return Err("as PIC G and G literals are of the directive DBCS, and NCHAR and DBCS exclude each other (HRCDRHCDIR4J)".into());
        }
        let level = if n && settings.nchar {
            Ok(3)
        } else {
            settings.dbcs_level_noticed().map(|(level, notice)| {
                if notice.is_some() {
                    *self.dbcs_notice.borrow_mut() = notice;
                }
                level
            })
        };
        match level? {
            // Not given: level 11 on UNIX (`Settings::dbcs_level`).
            0 if settings.dbcs.is_none() => {
                return Err("as NODBCS is in effect, the default on UNIX at level 11 (DBCS and DIALECT\"ANS85\" of cyadir of Server Express 1.0 to 2.2 SP1), \
                            and no page tells what they are then: give DBCS\"3\" in the program"
                    .into())
            }
            0 => return Err("as NODBCS is in effect, and no page tells what they are then (HRCDRHCDIR2I)".into()),
            1 => return Err("as DBCS\"1\" is that of older versions of the compiler, which no page here describes (HRCDRHCDIR2I)".into()),
            2 if n => return Err("as PIC N and N literals of DBCS come with DBCS\"3\" (HRCDRHCDIR2I)".into()),
            _ => {}
        }
        let Some(code) = DoubleByteCode::of_source() else {
            // With a UTF-8 locale the double-byte characters of Micro Focus are not those of Shift JIS: a DBCS space
            // comes out as a space of one byte (white paper MFWPV3-2402-00MFB, p. 4).
            if n && settings.nchar {
                return Err("as the code set of class NCHAR is not known: give the encoding of the source, Shift_JIS or EUC-JP, that of the \
                            locale the program runs in; with a UTF-8 locale a DBCS space comes out as a space of one byte (Rocket white \
                            paper MFWPV3-2402-00MFB, p. 4), and no page tells what class NCHAR then is"
                    .into());
            }
            return Err("as the code page of DBCS characters is not known: give the encoding of the source, Shift_JIS or EUC-JP".into());
        };
        // DBSPACE as at the statement or data description, which a later $SET can turn (HHBUCHCOMP08).
        let dbcs_space = settings.dbcs_space != self.dbcs_space_turned.get();
        Ok(if dbcs_space { code.space() } else { [b' ', b' '] })
    }

    /// [MF] A DBCS literal, `G"..."`, or `N"..."` with NSYMBOL"DBCS" (HRCDRHCDIR8A): its bytes in the code
    /// page of the source, each character two. It can be where an alphanumeric literal can (HRLHLHDBCS01S014);
    /// here in VALUE, MOVE and relation conditions (HRLHLHDBCS0X, HRLHLHDBCS16, HRLHLHDBCS0ZU902), DISPLAY,
    /// STRING, UNSTRING and INSPECT (HRLHLHDBCS19, HRLHLHDBCS1A, HRLHLHDBCS15) and INITIALIZE (HRLHLHDBCS14),
    /// which set `dbcs_literals`.
    fn micro_focus_dbcs_literal(&self, n: bool, quoted: &str, text: &str, node: &Tree) -> Result<Operand> {
        if self.dbcs_literals.get().is_none() {
            return error(node, format!("not supported: the DBCS literal {text} here, only in VALUE, MOVE, relation conditions, EVALUATE, DISPLAY, STOP, STRING, UNSTRING, INSPECT, INITIALIZE, CALL and CANCEL, ASSIGN, LENGTH and BYTE-LENGTH"));
        }
        if let Err(why) = self.micro_focus_dbcs(n) {
            return error(node, format!("not supported: the DBCS literal {text}, {why}"));
        }
        if self.program.settings_at(node).dbcs_sosi {
            return error(node, format!("not supported: the DBCS literal {text} with DBCSSOSI, whose shift-out and shift-in characters are not taken here (HRCDRHCDIR8M)"));
        }
        let code = DoubleByteCode::of_source().expect("is known");
        let Some(content) = unquoted(quoted).flatten().filter(|t| !t.is_empty()) else {
            return error(node, format!("not supported: the literal {text}"));
        };
        // A character which more than one code of two bytes stands for, as ≒ (X'8790' and X'81E0' of
        // Shift_JIS), is a DBCS character in each: the literal has the code of the source, as other
        // literals do (HRLHLHDBCS0ZU902; T0276, T0281), refused where that is not known.
        let encoding = self.source_encoding();
        let two_bytes = |c: char| cobaltite_core::util::encoded_length(c, encoding.as_deref()) == Some(2);
        let encoded = match code.encode(&content) {
            Err(_) if content.chars().all(two_bytes) => Ok(self.bytes_of(&content, node)?),
            other => other,
        };
        let bytes = match encoded {
            Ok(bytes) => bytes,
            // With DBCHECK, the default, syntax error 1048; with NODBCHECK it is not checked, but no page
            // tells what bytes such a literal then has (HRCDRHCDIR2H).
            Err(c) if self.program.settings.dbcs_check => {
                return error(node, format!("{text} is not a DBCS literal, as {c:?} has not two bytes in {code:?}, or more than one sequence of them: with DBCHECK, the default, this is error 1048 (HRCDRHCDIR2H)"));
            }
            Err(c) => {
                return error(node, format!("not supported: the DBCS literal {text} with NODBCHECK, as {c:?} has not two bytes in {code:?}, and no page tells what bytes it then has (HRCDRHCDIR2H)"));
            }
        };
        self.dbcs_literals.set(Some(true));
        Ok(Operand::Text(bytes))
    }

    /// [MF] With the directive NCHAR, up to level 15, that of the products before Visual COBOL, a quoted literal of DBCS
    /// characters only is an NCHAR literal (MF COBOL 3.2, Server Express 4.0 SP2, Net Express 5.0 and 5.1 WP1 lhedbc01.htm
    /// "NCHAR Literals"): "あるバージョンまで" the old products took it as one, a defect fixed in Visual COBOL, which takes
    /// it as alphanumeric (AMC white paper "Visual COBOL アプリケーション互換性ガイド", 2025-12, 6.1 item 2; from 3.0 also
    /// HRLHLHDBCS01S015). It is one where a DBCS literal can be (`dbcs_literals`), so in the VALUE of an NCHAR item, MOVE,
    /// relation conditions, STRING, UNSTRING and INSPECT; elsewhere, as the VALUE of an alphanumeric item, it keeps its
    /// bytes, which are those of the NCHAR literal (an NCHAR literal moved to an alphanumeric item, HRLHLHEDBC0Y G2).
    /// `content` is the literal without its quotation marks; the bytes, or none if it is alphanumeric.
    pub(crate) fn old_nchar_literal(&self, content: &str, node: &Tree) -> Result<Option<Vec<u8>>> {
        if !self.dialect().quoted_nchar_literals || self.rules.is_limited() || !self.program.settings.nchar || self.dbcs_literals.get().is_none() {
            return Ok(None);
        }
        let Some(code) = DoubleByteCode::of_source() else { return Ok(None) };
        // As in `micro_focus_dbcs_literal`: a character with more than one code of two bytes has that of the source.
        let encoding = self.source_encoding();
        let two_bytes = |c: char| cobaltite_core::util::encoded_length(c, encoding.as_deref()) == Some(2);
        let bytes = match code.encode(content) {
            Ok(bytes) => bytes,
            Err(_) if content.chars().all(two_bytes) => self.bytes_of(content, node)?,
            Err(_) => return Ok(None),
        };
        self.dbcs_literals.set(Some(true));
        self.quoted_dbcs_literal.set(true);
        Ok(Some(bytes))
    }

    /// [MF] The VALUE of an item of class NCHAR, which has to be an NCHAR literal (HRLHLHEDBC0P), when it is not an N
    /// literal or SPACE: what is stored, or why it is refused.
    ///
    /// A quoted literal of DBCS characters only is an NCHAR literal up to level 15, the products before Visual COBOL, and
    /// alphanumeric from Visual COBOL 2.1, level 16 (AMC white paper "Visual COBOL アプリケーション互換性ガイド", 6.1 item 2,
    /// which calls the old reading a defect fixed in Visual COBOL; from 3.0 also HRLHLHEDBC01S010 and HRLHLHDBCS01S015). Up
    /// to 15 `old_nchar_literal` has taken it already, so here it is refused. The Japanese HRLHLHEDBC01 of 2.1 to 2.3 Update 2
    /// still says that it is one ("NCHAR 定数", s012, s013), which the later white paper corrects.
    ///
    /// Up to level 18, that of Enterprise Developer and Visual COBOL 2.3 Update 2, ZERO, HIGH-VALUE, LOW-VALUE and QUOTE
    /// are NCHAR literals where only one can be, with the values of their table: the Japanese HRLHLHEDBC01 of Enterprise
    /// Developer 2.1 to 2.3 Update 2 and Visual COBOL 2.3 Update 2, sections "表意定数" (s015) and "表意定数の値" (s016), as
    /// the English manuals before have it (MF COBOL 3.2 "NCHAR Literals", Server Express 4.0 SP2, Net Express 5.0 and 5.1
    /// WP1 lhedbc01.htm); the white paper says nothing of them. The English 2.1 has moved the literals into the DBCS chapter
    /// (HRLHLHEDBC01S010, whose parent is HRLHLHDBCS01) and defines no NCHAR literal; the explicit text wins. With a PROGRAM
    /// COLLATING SEQUENCE the table gives no value for HIGH-VALUE and LOW-VALUE, and with APOST none for QUOTE (its footnote
    /// 2 says only that APOST changes it).
    ///
    /// From 3.0, and for `MF` without a version, the Japanese pages too send the literals of the NCHAR chapter to the DBCS
    /// chapter (HRLHLHEDBC01S010): there a quoted literal is alphanumeric (HRLHLHDBCS01S015) and only SPACE is a DBCS literal
    /// (HRLHLHDBCS01U777), so these are refused.
    ///
    /// `value` is the VALUE as the source has it: only a quoted string is an NCHAR literal by s012, so a hexadecimal
    /// literal, a concatenation expression, whose operands are alphanumeric or national (HRLHLHCLANU014F006), a
    /// constant-name and a symbolic character are refused whatever their bytes.
    pub(crate) fn nchar_value(&self, literal: &Operand, value: &Rc<Tree>, item: &sem::DataItem, code: NcharCode, clause: &Tree) -> Result<Operand> {
        let name = item.name.as_deref().unwrap_or("FILLER");
        let is_dbcs_only = |t: &[u8]| !t.is_empty() && t.len() % 2 == 0 && t.chunks_exact(2).all(|c| code.is_lead(c[0]) && code.is_trail(c[1]));
        let up_to_2_3 = self.dialect().nchar_figurative_constants;
        let old_pages = "the Japanese HRLHLHEDBC01 of Enterprise Developer 2.1 to 2.3 Update 2, \"表意定数\" and \"表意定数の値\" (s015, s016)";
        let text = text_of(value);
        let s012 = "an NCHAR literal is a string of DBCS characters between quotation marks or apostrophes (the Japanese HRLHLHEDBC01 of \
                    Enterprise Developer 2.1 to 2.3 Update 2, \"NCHAR 定数\", s012), which the products before Visual COBOL took so, but Visual COBOL takes a quoted literal as alphanumeric (AMC white \
                    paper \"Visual COBOL アプリケーション互換性ガイド\", 6.1 item 2; HRLHLHEDBC01S010, HRLHLHDBCS01S015)";
        let refused = |what: &str| {
            error(clause, format!("not supported: {text} as the VALUE of {name}, which is of class NCHAR and needs an NCHAR literal (HRLHLHEDBC0P): {what}"))
        };
        // HIGH-VALUE and LOW-VALUE with a PROGRAM COLLATING SEQUENCE, and QUOTE with APOST, are characters too (`literal_text`).
        let word = text.trim().to_uppercase().replace("ALL ", "");
        let is_named = ["QUOTE", "QUOTES", "HIGH-VALUE", "HIGH-VALUES", "LOW-VALUE", "LOW-VALUES"].contains(&word.as_str());
        if matches!(literal, Operand::Figurative(Figurative::Character(_))) && !is_named {
            return refused(&format!(
                "a symbolic character is a character of one byte, and the figurative constants which are NCHAR literals are ZERO, SPACE, \
                 HIGH-VALUE, LOW-VALUE and QUOTE up to 2.3 Update 2 ({old_pages}), and only SPACE from 3.0 (HRLHLHDBCS01U777)"
            ));
        }
        if matches!(literal, Operand::Text(_)) {
            let upper = text.trim().to_uppercase();
            if value.is_node_named("constant") {
                return refused(&format!("a constant-name stands for the literal of its VALUE (GUID-286A88B5), which is not traced here; {s012}"));
            }
            if value.has_child("concatenatedLiteral") {
                return refused(&format!("a concatenation expression joins alphanumeric or national operands (HRLHLHCLANU014F006); {s012}"));
            }
            if upper.starts_with('X') {
                return refused(&format!("a hexadecimal literal is alphanumeric whatever its bytes; {s012}"));
            }
            if !upper.starts_with(['"', '\'']) {
                return refused(s012);
            }
        }
        let shift_jis = matches!(code, NcharCode::ShiftJis);
        match literal {
            Operand::Figurative(f) if up_to_2_3 => {
                let bytes: [u8; 2] = match f {
                    Figurative::Zero if shift_jis => [0x82, 0x4F],
                    Figurative::Zero => [0xA3, 0xB0],
                    Figurative::HighValue => [0xFF, 0xFF],
                    Figurative::LowValue => [0x00, 0x00],
                    Figurative::Quote if shift_jis => [0x81, 0x8D],
                    Figurative::Quote => [0xA1, 0xED],
                    Figurative::Character(_) if word.starts_with("QUOTE") => {
                        return error(
                            clause,
                            format!(
                                "not supported: QUOTE with APOST as the VALUE of {name}, which is of class NCHAR: QUOTE is then an NCHAR literal, \
                                 but its table gives the DBCS quotation mark and says only that APOST changes it, not to what ({old_pages})"
                            ),
                        )
                    }
                    Figurative::Character(_) => {
                        return error(
                            clause,
                            format!(
                                "not supported: {word} as the VALUE of {name}, which is of class NCHAR, in a program with a PROGRAM \
                                 COLLATING SEQUENCE: HIGH-VALUE and LOW-VALUE are then the highest and lowest character of that sequence, for \
                                 which their table gives no DBCS value ({old_pages})"
                            ),
                        )
                    }
                    _ => {
                        return error(
                            clause,
                            format!(
                                "not supported: ALL with a literal as the VALUE of {name}, which is of class NCHAR and needs an NCHAR literal \
                                 (HRLHLHEDBC0P): only ZERO, SPACE, HIGH-VALUE, LOW-VALUE and QUOTE have an NCHAR value ({old_pages})"
                            ),
                        )
                    }
                };
                Ok(Operand::Figurative(Figurative::All(bytes.to_vec())))
            }
            Operand::Text(t) if is_dbcs_only(t) => error(
                clause,
                format!(
                    "not supported: a quoted literal as the VALUE of {name}, which is of class NCHAR and needs an NCHAR literal (HRLHLHEDBC0P): \
                     a quoted literal of DBCS characters only was one in the products before Visual COBOL (Net Express 5.1 WP1 lhedbc01.htm \
                     \"NCHAR Literals\"), a defect fixed in Visual COBOL, where it is alphanumeric (AMC white paper \"Visual COBOL アプリケーション互換性\
                     ガイド\", 6.1 item 2; by item 1 `PIC G(10) VALUE \"あいう\"` then has an alphanumeric literal, at odds with the class of the item), and from 3.0 the literals of the NCHAR chapter are those of the DBCS chapter (HRLHLHEDBC01S010), where \
                     a quoted literal is alphanumeric even with DBCS characters only (HRLHLHDBCS01S015); N\"...\" is an NCHAR literal in every version"
                ),
            ),
            Operand::Figurative(_) => error(
                clause,
                format!(
                    "not supported: {} as the VALUE of {name}, which is of class NCHAR and needs an NCHAR literal (HRLHLHEDBC0P): up to \
                     Enterprise Developer and Visual COBOL 2.3 Update 2 ZERO, HIGH-VALUE, LOW-VALUE and QUOTE are NCHAR literals there \
                     ({old_pages}; Net Express 5.1 WP1 lhedbc01.htm \"Figurative Constants\"), but from 3.0 they are taken from the DBCS \
                     chapter (HRLHLHEDBC01S010), where only SPACE is one (HRLHLHDBCS01U777)",
                    text.trim()
                ),
            ),
            _ => error(
                clause,
                format!(
                    "{name} is of class NCHAR, and its VALUE has to be an NCHAR literal, such as N\"...\", or SPACE (HRLHLHEDBC0P): a literal \
                     with characters of one byte is alphanumeric (lhedbc01.htm \"Mixed Literals\" of Net Express 5.1 WP1, HRLHLHDBCS01S015)"
                ),
            ),
        }
    }

    /// [MF] An item of class NCHAR, with the directive NCHAR (HRCDRHCDIR4J): PIC N, or USAGE NCHAR or JAPANESE,
    /// whose picture has only N, B, / and 0 (HRLHLHEDBC0O). Only N make an NCHAR item, with B, / or 0 an
    /// NCHAR-EDITED one, which puts in a DBCS space, slash or zero (HRLHLHEDBC0N). The code set is that of the
    /// source, Shift JIS or EUC, as Micro Focus takes that of the locale.
    fn nchar_kind(&self, item: &sem::DataItem) -> Result<Kind> {
        let name = item.name.as_deref().unwrap_or("FILLER");
        let no = |what: String| error(&item.node, format!("not supported: {name} {what}"));
        let Some(picture) = &item.picture else { return no("is of class NCHAR, and has no picture".into()) };
        let space = match self.micro_focus_dbcs(true) {
            Ok(space) => space,
            Err(why) => return no(format!("is of class NCHAR, {why}")),
        };
        let (code, dbcs_space, zero, slash) = match DoubleByteCode::of_source().expect("is known") {
            DoubleByteCode::ShiftJis => (NcharCode::ShiftJis, [0x81, 0x40], [0x82, 0x4F], None),
            DoubleByteCode::Euc => (NcharCode::Euc, [0xA1, 0xA1], [0xA3, 0xB0], Some([0xA1, 0xBF])),
        };
        let symbols = expanded_picture(&picture.text).unwrap_or_default();
        if let Some(c) = symbols.iter().find(|c| !matches!(c, 'N' | 'B' | '/' | '0')) {
            return no(format!("is of class NCHAR, and has {c} in its picture, which can only have N, B, / and 0 (HRLHLHEDBC0O)"));
        }
        // USAGE NCHAR or JAPANESE: "BLANK WHEN ZERO cannot be specified" (HRLHLHEDBC0O).
        if item.blank_when_zero {
            return error(&item.node, format!("{name} is of class NCHAR, and cannot have BLANK WHEN ZERO (HRLHLHEDBC0O)"));
        }
        if symbols.iter().all(|&c| c == 'N') {
            return Ok(Kind::Dbcs(Some(space), if item.justified { DbcsForm::Right } else { DbcsForm::Left }, Some(code)));
        }
        if item.justified {
            return error(&item.node, format!("{name} is edited, and cannot be JUSTIFIED"));
        }
        let mut puts = Vec::with_capacity(symbols.len());
        for c in symbols {
            puts.push(match c {
                'N' => None,
                'B' if space == dbcs_space => Some(space),
                'B' => {
                    return no(format!(
                        "is NCHAR-EDITED with B and NODBSPACE: B puts in the DBCS space x\"{:02X}{:02X}\" of the code set (HRLHLHEDBC0N), and with \
                         NODBSPACE the DBCS space is x\"2020\" (HRCDRHCDIR2J); which of them B puts in, no page tells",
                        dbcs_space[0], dbcs_space[1]
                    ))
                }
                '0' => Some(zero),
                '/' => match slash {
                    Some(slash) => Some(slash),
                    None => {
                        return no(
                            "is NCHAR-EDITED with / in Shift JIS: the slash it puts in is printed x\"851E\" in every edition (HRLHLHEDBC0N), which is \
                             no character of Shift JIS, as x\"1E\" cannot end one; the x\"A1BF\" printed for EUC would be x\"815E\" in Shift JIS, but \
                             no page says so"
                                .into(),
                        )
                    }
                },
                _ => unreachable!("checked"),
            });
        }
        Ok(Kind::Dbcs(Some(space), DbcsForm::Edited(puts), Some(code)))
    }

    /// What an item has with USAGE NATIONAL or DISPLAY-1, or with NCHAR USAGE NCHAR or JAPANESE.
    pub fn national_kind(&self, item: &sem::DataItem) -> Result<Kind> {
        let name = item.name.as_deref().unwrap_or("FILLER");
        let no = |what: String| error(&item.node, format!("not supported: {name} {what}"));
        // [MF] With NCHAR, PIC N, and USAGE NCHAR or JAPANESE, make items of class NCHAR (HRLHLHEDBC0N, HRLHLHEDBC0O).
        let is_nchar_usage = is_nchar_usage(&item.usage);
        let has_n = item.picture.as_ref().is_some_and(|p| expanded_picture(&p.text).unwrap_or_default().contains(&'N'));
        if self.program.settings.nchar && self.dialect().dbcs_items && !self.rules.is_limited() && (is_nchar_usage || item.usage == Usage::Display1 && has_n) {
            return self.nchar_kind(item);
        }
        if is_nchar_usage {
            return no(format!("has USAGE {}, of the Micro Focus extensions for DBCS, which the directive NCHAR or JAPANESE turns on (HRLHLHEDBC01, HRCDRHCDIR4J)", usage_name(&item.usage)));
        }
        // Of the directive DBCS: PIC G, and PIC N without USAGE NATIONAL (HRLHLHDBCS0T, HRLHLHDBCS0W).
        if item.usage == Usage::Display1 && self.dialect().dbcs_items && !self.rules.is_limited() {
            let Some(picture) = &item.picture else { return no("has no picture".into()) };
            let space = match self.micro_focus_dbcs(picture.category == Category::National) {
                Ok(space) => space,
                Err(why) => return no(format!("has DBCS characters, {why}")),
            };
            // JUSTIFIED (HRLHLHDBCS0S), and G with B (HRLHLHDBCS0T), which has no N: "G" and "B" in any
            // order make a DBCS-edited item, while only G, or N for MF, make a DBCS one.
            let symbols = expanded_picture(&picture.text).unwrap_or_default();
            let is_edited = symbols.contains(&'B');
            return match picture.category {
                _ if symbols.iter().any(|c| !matches!(c, 'G' | 'N' | 'B')) => {
                    no(format!("has DBCS characters, and {} in its picture, which can only have G, B and N (HRLHLHDBCS0T)", picture.text))
                }
                _ if is_edited && symbols.contains(&'N') => no("has DBCS characters, and B with N, which only G can have (HRLHLHDBCS0T)".into()),
                _ if is_edited && item.justified => error(&item.node, format!("{name} is edited, and cannot be JUSTIFIED")),
                _ if is_edited => Ok(Kind::Dbcs(Some(space), DbcsForm::Edited(symbols.iter().map(|&c| (c == 'B').then_some(space)).collect()), None)),
                Category::Dbcs | Category::National if item.justified => Ok(Kind::Dbcs(Some(space), DbcsForm::Right, None)),
                Category::Dbcs | Category::National => Ok(Kind::Dbcs(Some(space), DbcsForm::Left, None)),
                _ => no("has DBCS characters, and a picture which is not of them".into()),
            };
        }
        self.needs_national(&format!("{name}, and other items with USAGE NATIONAL or DISPLAY-1"), &item.node)?;
        let Some(picture) = &item.picture else { return no("has no picture".into()) };
        let edited = |e: std::result::Result<Editing, String>| e.map(Kind::NationalEdited).or_else(no);
        if item.usage == Usage::Display1 {
            return match picture.category {
                // With PIC N it is the same.
                Category::Dbcs | Category::National if !item.justified && !picture.text.contains('B') => Ok(Kind::Dbcs(None, DbcsForm::Left, None)),
                _ => no("has USAGE DISPLAY-1, and is justified or edited".into()),
            };
        }
        match picture.category {
            Category::National if item.justified => Ok(Kind::RightNational),
            Category::National => Ok(Kind::National),
            Category::NationalEdited if item.justified => error(&item.node, format!("{name} is edited, and cannot be JUSTIFIED")),
            Category::NationalEdited => edited(Editing::text(&picture.text)),
            Category::Numeric if picture.digits > self.rules.max_digits => {
                no(format!("has more than {} digits", self.rules.max_digits))
            }
            Category::NumericEdited | Category::Numeric if item.blank_when_zero || picture.category == Category::NumericEdited => {
                let editing = crate::currency::numeric_editing(self.program, picture, item.blank_when_zero);
                // "If literal-6 is of class alphanumeric, the associated currency symbol may be used only to define a
                // numeric-edited item with usage display" (HRLHLHPDF205): the bytes of such a string are not national.
                // USAGE NATIONAL is for a picture of a national or national-edited item (HRLHLHPDF40Q).
                edited(editing.and_then(|e| match e.currency_string() {
                    Some(s) if !s.is_ascii() => Err("not supported: a currency string which is not ASCII in an item with USAGE NATIONAL (HRLHLHPDF205)".into()),
                    _ => Ok(e),
                }))
            }
            Category::Numeric => {
                let place = match item.sign {
                    Some(s) if s.separate && s.leading => SignPlace::Leading,
                    Some(s) if s.separate => SignPlace::Trailing,
                    _ if picture.signed => {
                        return error(&item.node, format!("{name} has USAGE NATIONAL and a sign, which has to be SEPARATE"));
                    }
                    _ => SignPlace::Last,
                };
                let repr = Repr::National(place);
                Ok(Kind::Number(Number { repr, digits: picture.digits, scale: picture.scale, signed: picture.signed, signs: Signs::Ascii }))
            }
            _ => no(format!("has USAGE NATIONAL with the picture {}", picture.text)),
        }
    }

    /// Whether a place is an alphanumeric group, of which the bytes are taken
    /// as they are. A level 66 of a group is one, as it has all attributes of that (HRLHLHPDF40L; Enterprise COBOL 6.4 Language Reference, p. 257 of the
    /// PDF), by the rule `run.renames-moves`: who asks this asks before whether the rule is known ([`Lowerer::needs_plain_group`]). So is the record of a file which has several, or records of
    /// other lengths.
    pub fn is_plain_group(&self, place: &Place) -> bool {
        if place.part.is_some() || *place.kind != Kind::Text {
            return false;
        }
        if let Some(is_group) = self.result_is_group(place) {
            return is_group;
        }
        place.item.is_none_or(|i| {
            let program = self.owner(place).program;
            crate::moved::is_group_item(program, i, self.rules.renames_move_as_groups) || program.items[i].renames.is_some_and(|(first, last)| first != last)
        })
    }

    /// `N"AB"` and `NX"00410042"`. Others such as `G"AB"` need a code page.
    pub fn national_literal(&self, text: &str, node: &Tree) -> Option<Result<Operand>> {
        let start = text.find(['"', '\''])?;
        let (prefix, quoted) = (text[..start].to_uppercase(), &text[start..]);
        let n_is_dbcs = self.program.settings.n_is_dbcs == Some(true);
        if self.dialect().dbcs_items && !self.rules.is_limited() && (prefix == "G" || prefix == "N" && n_is_dbcs) {
            return Some(self.micro_focus_dbcs_literal(prefix == "N", quoted, text, node));
        }
        match prefix.as_str() {
            "N" if self.program.settings.n_is_dbcs == Some(true) => {
                return Some(error(node, format!("not supported: the DBCS literal {text}, which NSYMBOL(DBCS) makes it, as its code page is not known")));
            }
            "N" | "NX" => {}
            "G" | "GX" => return Some(error(node, format!("not supported: the DBCS literal {text}, as its code page is not known"))),
            "U" | "UX" => return Some(error(node, format!("not supported: the literal {text}, which is for items with USAGE UTF-8: {}", self.utf8_refused()))),
            _ => return None,
        }
        if let Err(e) = self.needs_national(&format!("{text}, and other national literals"), node) {
            return Some(Err(e));
        }
        if self.is_ebcdic() {
            return Some(error(node, crate::ebcdic::not_yet("national literals")));
        }
        let Some(content) = unquoted(quoted).flatten().filter(|t| !t.is_empty()) else {
            return Some(error(node, format!("not supported: the literal {text}")));
        };
        if prefix == "N" {
            // The characters as the source has them; `bytes_of` refuses those whose bytes are not
            // known. Its bytes are in the encoding of the source, which need not be UTF-8.
            if let Err(e) = self.bytes_of(&content, node) {
                return Some(Err(e));
            }
            // [MF] Its value at run time "results from converting the compile-time value ... to its
            // runtime equivalent" (HRLHLHCLANU014F003), and no page names the table: whether the
            // two codes of ≒ (X'8790' and X'81E0' of Shift_JIS), two characters of the source
            // (HRLHLHDBCS0ZU902), become one character or two is not known (T0281).
            let encoding = self.source_encoding();
            let twice = |c: &char| !c.is_ascii() && cobaltite_core::util::encode_with(c.encode_utf8(&mut [0; 4]), encoding.as_deref()).is_err();
            if let Some(c) = content.chars().find(twice) {
                let name = encoding.as_deref().unwrap_or("UTF-8");
                return Some(error(node, format!("not supported: the national literal {text} with the character {c} (U+{:04X}), which more than one code of {name} stands for: the conversion of national literals to their run-time value names no table (HRLHLHCLANU014F003), so that it is not known what the code of the source becomes", u32::from(c))));
            }
            return Some(Ok(Operand::National(national(content.as_bytes()).expect("a str is UTF-8"))));
        }
        let digits: Option<Vec<u8>> = content.chars().map(|c| c.to_digit(16).map(|d| d as u8)).collect();
        Some(match digits {
            Some(d) if d.len() % 4 == 0 => Ok(Operand::National(d.chunks(2).map(|x| x[0] << 4 | x[1]).collect())),
            _ => error(node, format!("{text} is not a hexadecimal literal with 4 digits for each character")),
        })
    }

    /// As [`Lowerer::characters`], also for national characters.
    pub fn characters_with_national(&self, node: &Rc<Tree>) -> Result<Operand> {
        self.characters_with_national_of(self.operand(node)?, node)
    }

    /// The same for an operand which is known already.
    fn characters_with_national_of(&self, operand: Operand, node: &Rc<Tree>) -> Result<Operand> {
        if !operand.is_national() {
            return self.characters_of(operand, node);
        }
        match &operand {
            Operand::Figurative(_) => unsupported(node),
            Operand::Item(p) => match &*p.kind {
                Kind::Number(n) if n.scale != 0 => error(node, format!("{} has to be an integer here", p.name)),
                Kind::Number(n) if n.signed => error(node, format!("not supported: {} here, as it has a sign", p.name)),
                _ => Ok(operand),
            },
            _ => Ok(operand),
        }
    }

    /// STRING and the like need the same usage for all their items and
    /// literals. Figurative constants take that of the others.
    pub fn same_usage<'o>(&self, national: bool, all: impl IntoIterator<Item = &'o Operand>, node: &Tree) -> Result<()> {
        for o in all {
            match o {
                Operand::Figurative(Figurative::Character(_)) if national => return own_order(node),
                Operand::Figurative(_) => {}
                o if o.is_national() != national => {
                    return error(node, "either all items and literals of this statement have national characters, or none");
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// For an operand where national characters are needed.
    pub fn check_characters(&self, operand: &Operand, node: &Tree) -> Result<()> {
        match operand {
            Operand::Figurative(Figurative::Character(_)) => own_order(node),
            Operand::Text(t) | Operand::Figurative(Figurative::All(t)) if national(t).is_err() => {
                error(node, format!("{} has no national characters, as it is not valid UTF-8", text_of(node)))
            }
            _ => Ok(()),
        }
    }

    /// [MF] The name of a program or a file which `lower` gives, where a DBCS literal can be one: it is the
    /// name of its characters, as an alphanumeric literal of them is (HRLHLHDBCS12, HRLHLHDBCS13,
    /// HRLHLHDBCS0Q).
    pub(crate) fn name_with_dbcs(&self, node: &Rc<Tree>, lower: impl FnOnce() -> Result<Operand>) -> Result<Operand> {
        let before = self.dbcs_literals.replace(Some(false));
        let name = lower();
        let is_dbcs = self.dbcs_literals.replace(before) == Some(true);
        match name? {
            Operand::Text(bytes) if is_dbcs => Ok(Operand::Text(self.alphanumeric_bytes_of(&cobaltite_core::util::decode_bytes(&bytes), node)?)),
            name => Ok(name),
        }
    }

    /// [MF] Lowers an operand where a DBCS literal can be, and tells whether it is one.
    pub(crate) fn operand_or_dbcs_literal(&self, node: &Rc<Tree>) -> Result<(Operand, bool)> {
        let before = self.dbcs_literals.replace(Some(false));
        let operand = self.operand(node);
        let is_dbcs = self.dbcs_literals.replace(before) == Some(true);
        Ok((operand?, is_dbcs))
    }

    /// An operand of STRING, UNSTRING or INSPECT. [MF] Items and literals of class DBCS can be there
    /// (HRLHLHDBCS15, HRLHLHDBCS19, HRLHLHDBCS1A); a DBCS literal comes back as national characters,
    /// which are taken two bytes at a time as DBCS characters are, see `check_dbcs_text`.
    pub(crate) fn text_with_dbcs(&self, node: &Rc<Tree>) -> Result<Operand> {
        let (operand, is_literal) = self.operand_or_dbcs_literal(node)?;
        match operand {
            Operand::Text(text) if is_literal => Ok(Operand::National(text)),
            o if o.dbcs_space().is_some() => Ok(o),
            o => self.characters_with_national_of(o, node),
        }
    }

    /// [MF] In STRING, UNSTRING and INSPECT, if one item or literal is of class DBCS all are, but the
    /// counts and pointers, as `page` says. `space` is that of the item which the statement is about,
    /// if it is of class DBCS; SPACE is then a DBCS literal (HRLHLHDBCS01U777), and other figurative
    /// constants cannot be. Under Micro Focus national items and literals are refused, so the national
    /// characters here are DBCS literals, see `text_with_dbcs`.
    pub(crate) fn check_dbcs_text<'o>(&self, space: Option<[u8; 2]>, all: impl IntoIterator<Item = &'o mut Operand>, node: &Tree, page: &str) -> Result<()> {
        if !self.dialect().dbcs_items {
            return Ok(());
        }
        let mixed = || error(node, format!("if one item or literal of this statement is of class DBCS, all are ({page})"));
        for o in all {
            let is_dbcs = o.dbcs_space().is_some() || matches!(o, Operand::National(_));
            match (space, &*o) {
                (Some(_), _) if is_dbcs => {}
                (Some(space), Operand::Figurative(Figurative::Space)) => *o = Operand::Figurative(Figurative::AllNational(space.to_vec())),
                (Some(_), Operand::Figurative(_)) => {
                    return error(node, "of the figurative constants only SPACE can be a DBCS literal (HRLHLHDBCS01U777)");
                }
                (Some(_), _) => return mixed(),
                (None, _) if is_dbcs => return mixed(),
                (None, _) => {}
            }
        }
        Ok(())
    }

    /// [MF] Lowers a value where a DBCS literal can be, and tells whether it is one, and whether it is a quoted literal
    /// which `old_nchar_literal` has taken. One taken in the argument of LENGTH does not count, as the value is then
    /// the function, and `function` restores `dbcs_literals`.
    pub(crate) fn value_or_dbcs_literal(&self, node: &Rc<Tree>) -> Result<(Value, DbcsLiteral)> {
        let before = self.dbcs_literals.replace(Some(false));
        let quoted_before = self.quoted_dbcs_literal.replace(false);
        let value = self.value(node);
        let is_dbcs = self.dbcs_literals.replace(before) == Some(true);
        let quoted = self.quoted_dbcs_literal.replace(quoted_before);
        let literal = match (is_dbcs, quoted) {
            (false, _) => DbcsLiteral::No,
            (true, false) => DbcsLiteral::Literal,
            (true, true) => DbcsLiteral::Quoted,
        };
        Ok((value?, literal))
    }

    /// [MF] A comparison with an item or literal of class DBCS of the directive DBCS: each one an item of
    /// class DBCS, a group (HRLHLHDBCS0ZU902), a DBCS literal, or SPACE, the only figurative constant
    /// which is one (HRLHLHDBCS01U777). The bytes are compared, the shorter padded with DBCS spaces, see
    /// `compare` in cobaltite-runtime.
    pub(crate) fn check_micro_focus_dbcs(&self, a: &Operand, a_literal: DbcsLiteral, b: &Operand, b_literal: DbcsLiteral, node: &Tree) -> Result<()> {
        if a.dbcs_space().is_none() && b.dbcs_space().is_none() {
            // [MF] Up to level 15, with NCHAR, a quoted literal of DBCS characters only is one too (`old_nchar_literal`).
            // Only where an operand of this relation is such a literal, not for N"..." alone.
            let quoted = if a_literal == DbcsLiteral::Quoted || b_literal == DbcsLiteral::Quoted {
                ": with NCHAR, up to level 15 a quoted literal of DBCS characters only is an NCHAR literal too, as the products before Visual \
                 COBOL took it (AMC white paper \"Visual COBOL アプリケーション互換性ガイド\", 6.1 item 2), and the white paper shows only that \
                 such a literal compared with a longer alphanumeric item is padded with DBCS spaces, not the rule"
            } else {
                ""
            };
            return error(node, format!("not supported: comparing a DBCS literal with what is not an item of class DBCS (HRLHLHDBCS0ZU902){quoted}"));
        }
        self.needs_plain_groups(a, b, node)?;
        let allowed = |o: &Operand, literal: DbcsLiteral| match o {
            Operand::Item(p) => o.dbcs_space().is_some() || self.is_plain_group(p),
            Operand::Text(_) | Operand::Figurative(Figurative::All(_)) => literal.is(),
            Operand::Figurative(Figurative::Space) => true,
            _ => false,
        };
        if !allowed(a, a_literal) || !allowed(b, b_literal) {
            return error(
                node,
                "an item of class DBCS can only be compared with another, a group, a DBCS literal (G\"...\" or N\"...\") or SPACE, as each \
                 operand must be a group or of class DBCS (HRLHLHDBCS0ZU902, HRLHLHDBCS01U777): an alphanumeric item is not, and a quoted \
                 literal is alphanumeric even with DBCS characters (HRLHLHDBCS01S015)",
            );
        }
        // With NCHAR"2" the page pads the shorter with DBCS spaces only where both are DBCS operands
        // (HRLHLHEDBC0T), so a group of another length than the NCHAR operand is refused.
        if self.program.settings.nchar {
            let size = |o: &Operand| match o {
                Operand::Item(p) if p.part.is_none() && p.has_fixed_length() => Some(p.size),
                Operand::Text(t) => Some(t.len()),
                _ => None,
            };
            for (o, other) in [(a, b), (b, a)] {
                let Operand::Item(p) = o else { continue };
                if o.dbcs_space().is_none() && (size(o).is_none() || size(o) != size(other)) {
                    return error(
                        node,
                        format!("not supported: comparing {} with an item of class NCHAR of another length, as the page pads only DBCS operands (HRLHLHEDBC0T)", p.name),
                    );
                }
            }
        }
        Ok(())
    }

    /// For a comparison where one of them has DBCS characters.
    pub fn check_dbcs(&self, a: &Operand, b: &Operand, node: &Tree) -> Result<()> {
        let size = |o: &Operand| match o {
            Operand::Item(p) if p.part.is_none() && p.cut.is_none() => Some(p.size),
            _ => None,
        };
        if !(a.is_dbcs() && b.is_dbcs()) {
            return error(node, "not supported: comparing DBCS characters with others, as their code page is not known");
        }
        match (size(a), size(b)) {
            (Some(a), Some(b)) if a != b => {
                error(node, "not supported: comparing DBCS items of different lengths, as their code page is not known")
            }
            _ => Ok(()),
        }
    }

    /// NATIONAL-OF and DISPLAY-OF.
    pub fn converted(&self, node: &Rc<Tree>, name: &str, arguments: &[Rc<Tree>]) -> Result<TextCall> {
        self.needs_national(&format!("FUNCTION {name}, and other functions for national characters"), node)?;
        let (first, code) = match arguments {
            [first] => (first, None),
            [first, code] => (first, Some(code)),
            _ => return error(node, format!("{name} needs one or two arguments")),
        };
        if let Some(code) = code {
            if !matches!(self.operand(code)?, Operand::Number(n, _) if n.to_integer() == Some(UTF_8)) {
                return error(code, format!("not supported: any code page but {UTF_8}, which is UTF-8, for {name}"));
            }
        }
        let is_national = name == "NATIONAL-OF";
        let operand = if is_national { self.characters(first)? } else { self.operand(first)? };
        let is_number = matches!(&operand, Operand::Item(p) if matches!(&*p.kind, Kind::Number(_)));
        if is_number || operand.is_national() == is_national || matches!(operand, Operand::Figurative(_)) {
            return error(first, format!("{name} needs {} characters", if is_national { "alphanumeric" } else { "national" }));
        }
        let function = if is_national { TextFunction::NationalOf } else { TextFunction::DisplayOf };
        Ok(TextCall { function, arguments: vec![Given::One(operand)], numbers: Vec::new(), part: None, is_national })
    }
}

/// An operand which is moved to or compared with an alphanumeric group: there
/// is no conversion.
pub(crate) fn as_bytes(operand: Operand) -> Operand {
    match operand {
        Operand::Item(p) if p.kind.is_national() || matches!(*p.kind, Kind::Dbcs(..)) => {
            Operand::Item(Place { kind: Rc::new(Kind::Text), ..p })
        }
        Operand::National(t) => Operand::Text(t),
        Operand::Figurative(Figurative::AllNational(t)) => Operand::Figurative(Figurative::All(t)),
        other => other,
    }
}

/// National characters as others, for what needs them.
pub(crate) fn display_of(operand: Operand) -> Operand {
    let arguments = vec![Given::One(operand)];
    let function = TextFunction::DisplayOf;
    Operand::Function(Box::new(TextCall { function, arguments, numbers: Vec::new(), part: None, is_national: false }))
}

/// HIGH-VALUE and LOW-VALUE are other characters for national items.
fn own_order<T>(node: &Tree) -> Result<T> {
    error(
        node,
        "not supported: HIGH-VALUE and LOW-VALUE with national characters, in a program with a PROGRAM COLLATING SEQUENCE",
    )
}

/// Why national and DBCS items and literals of the dialect with this name and version (`FUJITSU`, `ISO` and `1985`, ...) are
/// refused, if its manuals tell what they are: by an option or a platform which the rules of Cobaltite do not have, or
/// because it has none (docs/dialects/compatibility/execution.md, "National and DBCS items of other dialects"). `None` for IBM, Micro Focus,
/// GnuCOBOL and the dialects whose manuals were not read for them.
pub(crate) fn other_dialect_national((name, version): (&str, Option<&str>)) -> Option<String> {
    Some(match name {
        "FUJITSU" => "as NetCOBOL keeps them in the encoding which the clause ENCODING gives (Language Reference 12.2, 5.4.4, \
             pp. 159-160), or else the compiler option ENCODE, whose default is Shift_JIS on Windows (User's Guide V13.0 \
             Windows, 6.2.3, p. 67) and UTF-16LE on Linux(64) (User's Guide V12.2 Linux(64), 6.2.3, p. 60): the rules of \
             Cobaltite have neither ENCODE nor the platform"
            .into(),
        "HITACHI" => "as COBOL2002 keeps them in Shift_JIS, or in UTF-16 with the compiler option -UniObjGen, big-endian on AIX \
             and little-endian on Linux unless -UniEndian says otherwise (言語 拡張仕様編 04-70, 1.2, p. 30; 使用の手引 \
             手引編 3021-3-602-50, 27.1.1, pp. 621-627): the rules of Cobaltite have neither option, and without \
             -UniObjGen only an example tells the national space (24.3.5, pp. 467-468)"
            .into(),
        "ILE" => "as ILE COBOL keeps USAGE NATIONAL in UCS-2 of CCSID 13488 unless the option NTLCCSID names another, makes \
             PIC N DBCS unless the PROCESS option NATIONAL is given, and pads comparisons with NX\"3000\" unless NTLPADCHAR \
             says otherwise (ILE COBOL Language Reference 7.3, SC09-2539-09, pp. 7-8, 10-11, 34 and 240): Cobaltite has no \
             rules of ILE COBOL, nor these options"
            .into(),
        "ACU" => "as ACUCOBOL-GT has no national or DBCS items: a PICTURE gives one of five categories, none national \
             (Reference Manual 8.1.3, p. 5-52), NATIONAL and NATIONAL-EDITED are only reserved words (Appendices, pp. \
             B-10-B-11), and double-byte characters are in alphanumeric items (p. H-44)"
            .into(),
        "RM" => "as RM/COBOL 12 has no national or DBCS items: a PICTURE gives one of five categories (Language Reference, \
             p. 124), there is no USAGE NATIONAL (p. 140), and DBCS characters are only on the terminal (User's Guide, p. 374)"
            .into(),
        "ISO" if version == Some("1985") => {
            "as the standard of 1985 has no national or DBCS items: a PICTURE gives one of five categories, alphabetic, numeric, \
             alphanumeric, alphanumeric edited and numeric edited (ANSI X3.23-1985, 5.9.4, p. VI-29)"
                .into()
        }
        "ISO" => "as the standard leaves the national character set and its encoding to the implementor (ISO/IEC FCD \
             1989:2001 and CD 1.2 of 2009, 8.1.1), so that a program of the standard alone has none"
            .into(),
        _ => return None,
    })
}

/// [MF] USAGE NCHAR or JAPANESE (HRLHLHEDBC0O).
pub(crate) fn is_nchar_usage(usage: &Usage) -> bool {
    matches!(usage, Usage::Other(u) if u == "NCHAR" || u == "JAPANESE")
}

fn usage_name(usage: &Usage) -> String {
    match usage {
        Usage::Other(text) => text.clone(),
        u => format!("{u:?}"),
    }
}
