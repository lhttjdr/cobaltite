//! Items and literals with national characters, in UTF-16, and with DBCS
//! characters. Only those of IBM: cobc 3.2 puts characters of one byte into its
//! national items, and of Micro Focus it is not known.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_runtime::{national, Editing, Number, Signs, Repr, SignPlace};
use cobaltite_semantics::{self as sem, Category, Usage};

use crate::lower::Lowerer;
use crate::operands::unquoted;
use crate::syntax::{error, text_of, unsupported, Result};
use crate::*;

/// The code page of UTF-8, for NATIONAL-OF and DISPLAY-OF.
const UTF_8: i128 = 1208;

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
        matches!(self, Operand::Item(p) if *p.kind == Kind::Dbcs)
    }
}

impl Lowerer<'_> {
    /// Whether the program has the syntax of Micro Focus (`MF`, `MF:12`, ...).
    pub(crate) fn is_micro_focus(&self) -> bool {
        self.program.settings.rules.syntax.as_deref().unwrap_or_default().split(':').next() == Some("MF")
    }

    /// Refuses `what` for all but IBM.
    pub fn needs_national(&self, what: &str, node: &Tree) -> Result<()> {
        if self.rules.is_limited() {
            return Ok(());
        }
        let why = match () {
            _ if self.rules.is_exact() => "cobc 3.2 has not finished them",
            // See "National and DBCS items of Micro Focus" in docs/compatibility.md.
            _ if self.is_micro_focus() => {
                "the manuals of Micro Focus do not tell how they are displayed, compared or converted from other \
                 classes, and their bytes depend on the code page of the locale and the byte order of the machine"
            }
            _ => "it is not known what others do",
        };
        error(node, format!("not supported: {what}, as they are only for IBM: {why}"))
    }

    /// What an item has with USAGE NATIONAL or DISPLAY-1.
    pub fn national_kind(&self, item: &sem::DataItem) -> Result<Kind> {
        let name = item.name.as_deref().unwrap_or("FILLER");
        let no = |what: String| error(&item.node, format!("not supported: {name} {what}"));
        self.needs_national(&format!("{name}, and other items with USAGE NATIONAL or DISPLAY-1"), &item.node)?;
        let Some(picture) = &item.picture else { return no("has no picture".into()) };
        let comma = self.program.pictures.decimal_point_is_comma;
        let edited = |e: std::result::Result<Editing, String>| e.map(Kind::NationalEdited).or_else(no);
        if item.usage == Usage::Display1 {
            return match picture.category {
                // With PIC N it is the same.
                Category::Dbcs | Category::National if !item.justified && !picture.text.contains('B') => Ok(Kind::Dbcs),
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
                edited(Editing::numeric(&picture.text, picture.digits, picture.scale, comma, item.blank_when_zero))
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
    /// as they are. So is the record of a file which has several, or records of
    /// other lengths.
    pub fn is_plain_group(&self, place: &Place) -> bool {
        if place.part.is_some() || *place.kind != Kind::Text {
            return false;
        }
        place.item.is_none_or(|i| {
            let item = &self.owner(place).program.items[i];
            item.is_group() || item.renames.is_some_and(|(first, last)| first != last)
        })
    }

    /// `N"AB"` and `NX"00410042"`. Others such as `G"AB"` need a code page.
    pub fn national_literal(&self, text: &str, node: &Tree) -> Option<Result<Operand>> {
        let start = text.find(['"', '\''])?;
        let (prefix, quoted) = (text[..start].to_uppercase(), &text[start..]);
        match prefix.as_str() {
            "N" if self.program.settings.n_is_dbcs == Some(true) => {
                return Some(error(node, format!("not supported: the DBCS literal {text}, which NSYMBOL(DBCS) makes it, as its code page is not known")));
            }
            "N" | "NX" => {}
            "G" | "GX" => return Some(error(node, format!("not supported: the DBCS literal {text}, as its code page is not known"))),
            "U" | "UX" => return Some(error(node, format!("not supported: the literal {text}, which is for items with USAGE UTF-8"))),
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
            let bytes = self.bytes_of(&content, node);
            return Some(bytes.map(|b| Operand::National(national(&b).expect("is UTF-8"))));
        }
        let digits: Option<Vec<u8>> = content.chars().map(|c| c.to_digit(16).map(|d| d as u8)).collect();
        Some(match digits {
            Some(d) if d.len() % 4 == 0 => Ok(Operand::National(d.chunks(2).map(|x| x[0] << 4 | x[1]).collect())),
            _ => error(node, format!("{text} is not a hexadecimal literal with 4 digits for each character")),
        })
    }

    /// As [`Lowerer::characters`], also for national characters.
    pub fn characters_with_national(&self, node: &Rc<Tree>) -> Result<Operand> {
        let operand = self.operand(node)?;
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
        Operand::Item(p) if p.kind.is_national() || *p.kind == Kind::Dbcs => {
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
