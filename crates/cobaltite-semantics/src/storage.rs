//! How much storage elementary items take. The numbers are in the rules of each
//! compiler, see `cobaltite-rules`.

use cobaltite_rules::{Alignment, Boundaries, Comp, GivenBytes, Rules, Sizes, UsageSize};

use crate::DataItem;
use crate::picture::{Category, Picture};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Usage {
    Display,
    /// DBCS, two bytes per character.
    Display1,
    National,
    /// COMP, COMP-4, BINARY. The number of bytes of `BINARY (4)` is beside it, in [`DataItem::usage_bytes`].
    Binary,
    /// COMP-5: binary, using the full range of the storage. Its number of bytes as well.
    NativeBinary,
    /// COMP-X: unsigned binary sized in bytes (Micro Focus).
    CompX,
    /// COMP-3, PACKED-DECIMAL.
    Packed,
    /// COMP-1.
    Float,
    /// COMP-2.
    Double,
    /// COMP-2 with COMP2"DECIMAL" of Micro Focus, as ACUCOBOL-GT has it: a digit in each byte,
    /// and a byte after them for the sign of a signed item (GUID-01D331BD).
    Decimal,
    /// COMP with COMP"UNPACKED" of Micro Focus: the bytes of [`Usage::Decimal`], a digit a byte, 00h to 09h, and a
    /// sign byte of 0Dh or 0Ch after them if the item is signed (zms1742952256573, ldo1742952238637; RM/COBOL User's
    /// Guide 12, pp. 461-462). Apart from `Decimal`, as other bytes are refused where they are read (UDI016).
    Unpacked,
    Index,
    /// Also Hitachi's ADDRESS.
    Pointer,
    ProcedurePointer,
    ObjectReference,
    /// One bit per position (Fujitsu, Hitachi).
    Bit,
    /// One we have no storage rules for.
    Other(String),
}

/// The pseudotypes of Pro*COBOL (Pro*COBOL Programmer's Guide 10.2, Table 4-6 on 4-12),
/// which stand for a handle to memory of the runtime of Pro*COBOL. For most of them the
/// manual says no more: SQL-CURSOR "is implemented as a COBOL group item in the code that
/// Pro*COBOL generates" (6-22), without its fields; SQL-ROWID and the LOB locators are
/// allocated with ALLOCATE (E-7) and "point to" what they name (4-25, 13-5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SqlPseudo {
    Cursor,
    Context,
    Rowid,
    Blob,
    Clob,
    Nclob,
    Bfile,
}

impl Usage {
    /// The pseudotype of Pro*COBOL which this is, if it is one.
    pub fn sql_pseudo(&self) -> Option<SqlPseudo> {
        let Usage::Other(u) = self else { return None };
        Some(match u.as_str() {
            "SQL-CURSOR" => SqlPseudo::Cursor,
            "SQL-CONTEXT" => SqlPseudo::Context,
            "SQL-ROWID" => SqlPseudo::Rowid,
            "SQL-BLOB" => SqlPseudo::Blob,
            "SQL-CLOB" => SqlPseudo::Clob,
            "SQL-NCLOB" => SqlPseudo::Nclob,
            "SQL-BFILE" => SqlPseudo::Bfile,
            _ => return None,
        })
    }

    /// From the text of a `usageOperand`, upper case. That of `BINARY (2)` and the like is the one of the word: what stands behind it is
    /// told by [`bytes_from_text`].
    pub fn from_text(text: &str) -> Usage {
        let first = match text.split_once('(') {
            Some((word, _)) if bytes_from_text(text).is_some() => word.trim(),
            Some(_) => return Usage::Other(text.to_string()),
            None => first_word(text),
        };
        match first {
            "DISPLAY" => Usage::Display,
            "DISPLAY-1" => Usage::Display1,
            "NATIONAL" => Usage::National,
            "BINARY" | "COMP" | "COMPUTATIONAL" | "COMP-4" | "COMPUTATIONAL-4" => Usage::Binary,
            "COMP-5" | "COMPUTATIONAL-5" => Usage::NativeBinary,
            "COMP-X" | "COMPUTATIONAL-X" => Usage::CompX,
            "COMP-3" | "COMPUTATIONAL-3" | "PACKED-DECIMAL" => Usage::Packed,
            // GnuCOBOL has those of GCOS, for both of its formats.
            "COMP-1" | "COMPUTATIONAL-1" | "COMP-9" | "COMPUTATIONAL-9" => Usage::Float,
            "COMP-2" | "COMPUTATIONAL-2" | "COMP-10" | "COMPUTATIONAL-10" | "COMP-15" | "COMPUTATIONAL-15" => Usage::Double,
            "INDEX" => Usage::Index,
            "POINTER" | "ADDRESS" => Usage::Pointer,
            "PROCEDURE-POINTER" => Usage::ProcedurePointer,
            "OBJECT" => Usage::ObjectReference,
            "BIT" => Usage::Bit,
            _ => Usage::Other(text.to_string()),
        }
    }

    /// USAGE POINTER, and those to programs.
    pub fn is_pointer(&self) -> bool {
        match self {
            Usage::Pointer | Usage::ProcedurePointer => true,
            Usage::Other(u) => matches!(first_word(u), "POINTER-32" | "FUNCTION-POINTER" | "PROGRAM-POINTER"),
            _ => false,
        }
    }

    /// For BINARY-LONG and the like, given their size: the digits of the COMP-5
    /// item which is the same, and whether it has a sign. GnuCOBOL 3.2 does not
    /// make any difference between these.
    pub fn as_native(&self, size: u64) -> Option<(u32, bool)> {
        const NAMES: [&str; 14] = [
            "BINARY-CHAR", "BINARY-SHORT", "BINARY-INT", "BINARY-LONG", "BINARY-LONG-LONG", "BINARY-DOUBLE", "SIGNED-SHORT",
            "SIGNED-INT", "UNSIGNED-CHAR", "UNSIGNED-SHORT", "UNSIGNED-INT", "BINARY-C-LONG", "SIGNED-LONG", "UNSIGNED-LONG",
        ];
        let Usage::Other(text) = self else { return None };
        if !NAMES.contains(&first_word(text)) {
            return None;
        }
        let digits = match size {
            1 => 2,
            2 => 4,
            4 => 9,
            8 => 18,
            _ => return None,
        };
        Some((digits, !text.contains("UNSIGNED")))
    }

    /// Whether it goes without a picture.
    pub fn is_self_describing(&self, rules: &Rules) -> bool {
        match self {
            Usage::Float
            | Usage::Double
            | Usage::Index
            | Usage::Pointer
            | Usage::ProcedurePointer
            | Usage::ObjectReference => true,
            Usage::Other(text) => self.sql_pseudo().is_some() || matches!(rules.storage.usage(first_word(text)), Some(UsageSize::Bytes(_))),
            _ => false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sign {
    pub leading: bool,
    pub separate: bool,
}

fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or_default()
}

/// [MF] [RM/COBOL] What stands between the parentheses of `BINARY (4)`, `COMP (4)`, `COMP-4 (4)` and `COMP-5 (4)`: the number of bytes, or
/// a constant for it (HRLHLHPDF40Q; RM/COBOL Language Reference 12, p. 140). `None` for every other usage.
pub fn bytes_from_text(text: &str) -> Option<&str> {
    let (word, rest) = text.split_once('(')?;
    let is_binary = ["BINARY", "COMP", "COMPUTATIONAL", "COMP-4", "COMPUTATIONAL-4", "COMP-5", "COMPUTATIONAL-5"].contains(&word.trim());
    rest.trim_end().strip_suffix(')').filter(|_| is_binary).map(str::trim)
}

/// Whether the text is an integer literal: an optional sign and one or more ASCII digits.
pub fn is_integer_text(text: &str) -> bool {
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit())
}

/// Why an item has no size.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoSize {
    /// The compiler does not have such items.
    Wrong(String),
    /// The rules do not tell.
    Unknown(String),
}

/// [MF] The most positions of a boolean picture (HRLHLHPDF40G), and bits of a bit group (HRLHLHPDF40V).
pub(crate) const MOST_BITS: u64 = 64;

/// The bytes which an item of `BINARY (n)` and the like takes; `None` if the rules have no such usage.
pub fn given_binary_size(n: u64, rules: &Rules) -> Option<u64> {
    match rules.storage.given_binary_bytes? {
        GivenBytes::None => None,
        GivenBytes::Exact => Some(n),
        // The words of table 1 of HRLHLHCLANU935, and the "next word storage number of bytes" of HRLHLHPDF40Q.
        GivenBytes::NextWord => [2, 4, 8, 16].into_iter().find(|&word| n <= word),
    }
}

/// [MF] Whether a null byte goes before an item with COMP-6"1": from 11 digits on, where COMP has fewer bytes than RM/COBOL gives the
/// item. It is in the groups of the item, but not in a redefinition of the item alone (compatibility-guide-32 of COBOL for UNIX, HP MPE/iX 5.0).
pub fn null_byte_before(item: &DataItem, rules: &Rules) -> bool {
    let Usage::Other(usage) = &item.usage else { return false };
    let Some(p) = item.picture.as_ref().filter(|p| p.is_numeric()) else { return false };
    let digits = p.digits as u64;
    rules.storage.usage(usage) == Some(&UsageSize::AsComp)
        && (11..=18).contains(&digits)
        && size_of_item(item, rules).is_ok_and(|size| size < digits.div_ceil(2))
}

/// Bytes taken by one elementary item, or why that cannot be told.
pub fn size_of_item(item: &DataItem, rules: &Rules) -> Result<u64, NoSize> {
    size_of_item_named(item, rules, None)
}

/// The same, with the USAGE as it is written for a message (`Program::usage_text`), when there is one.
pub fn size_of_item_named(item: &DataItem, rules: &Rules, written: Option<&str>) -> Result<u64, NoSize> {
    size_of_named(item.picture.as_ref(), &item.usage, item.usage_bytes, item.sign, rules, written)
}

/// The same for an item with this picture and usage. `bytes`: the number of bytes which counts for it, see [`DataItem::usage_bytes`].
pub fn size_of(picture: Option<&Picture>, usage: &Usage, bytes: Option<u64>, sign: Option<Sign>, rules: &Rules) -> Result<u64, NoSize> {
    size_of_named(picture, usage, bytes, sign, rules, None)
}

/// With `written`: the USAGE for a message as the program writes it, otherwise the word of the variant and the number.
fn size_of_named(picture: Option<&Picture>, usage: &Usage, bytes: Option<u64>, sign: Option<Sign>, rules: &Rules, written: Option<&str>) -> Result<u64, NoSize> {
    let s = &rules.storage;
    let unknown = |what: &str| NoSize::Unknown(format!("the rules of {} do not tell the size of {what}", rules.name));
    let wrong = |text: String| Err(NoSize::Wrong(text));
    let mut special = None;
    match usage {
        Usage::Float => return Ok(4),
        Usage::Double => return Ok(8),
        Usage::Index => return s.index.ok_or_else(|| unknown("USAGE INDEX")),
        // An object reference is as long as an address, unless the rules give it a size of its own
        // (Micro Focus: 4 bytes, also with 8 for addresses, HRLHLHPDF40Q).
        Usage::ObjectReference => {
            return match s.usages.get("OBJECT-REFERENCE") {
                Some(Some(UsageSize::Bytes(n))) => Ok(*n),
                Some(_) => Err(unknown("USAGE OBJECT REFERENCE")),
                None => s.address.ok_or_else(|| unknown("addresses")),
            }
        }
        Usage::Pointer => return s.address.ok_or_else(|| unknown("addresses")),
        Usage::ProcedurePointer => return s.procedure_pointer.ok_or_else(|| unknown("USAGE PROCEDURE-POINTER")),
        Usage::Bit if s.bit.is_none() => return Err(unknown("USAGE BIT")),
        // Pro*COBOL's pseudotypes (Table 4-6 on 4-12): a handle to memory of its runtime.
        // SQL-CONTEXT is as long as the S9(9) COMP items which its manual passes to a
        // subprogram for a SQL-CONTEXT (12-5, 12-6); the others are as long as an address,
        // as they "point to" what ALLOCATE gave them (4-25, 13-5, E-7, E-37).
        Usage::Other(_) if usage.sql_pseudo().is_some() => {
            return match usage.sql_pseudo() {
                Some(SqlPseudo::Context) => Ok(4),
                Some(_) => s.address.ok_or_else(|| unknown("the address of a pseudotype of Pro*COBOL")),
                None => unreachable!("it is a pseudotype"),
            };
        }
        Usage::Other(u) if u.starts_with("SQL-") => {
            return Err(NoSize::Unknown(format!("{u} is replaced by the precompiler, and its manual does not tell by what")))
        }
        // The words of a number of bytes which cannot be there, see `usage_and_bytes` in build.rs.
        Usage::Other(u) if bytes_from_text(u).is_some() => {
            let number = bytes_from_text(u).unwrap_or_default();
            // Only Micro Focus (HRLHLHPDF40Q) and RM/COBOL (Language Reference 12, p. 140) have the number of bytes: another
            // dialect, or a rule set which turns it off, keeps the USAGE as written and the text of before.
            let mf = rules.has_micro_focus_bits();
            let rm = rules.syntax.as_deref() == Some("RM");
            // A dialect without the number of bytes, or a rule set which turns it off (given-bytes = false), keeps the
            // USAGE as written and the text of before: unknown for 1 to 16, not supported for the rest.
            let has_number_rule = matches!(s.given_binary_bytes, Some(GivenBytes::Exact | GivenBytes::NextWord));
            if !(mf || rm) || !has_number_rule {
                let valid = number.parse::<u64>().ok().filter(|n| (1..=16).contains(n));
                let Some(bytes) = valid.and_then(|n| given_binary_size(n, rules)) else {
                    return match valid {
                        Some(_) => Err(unknown(&format!("USAGE {u}"))),
                        None => Err(NoSize::Unknown(format!("not supported: USAGE {u}, with its number of bytes"))),
                    };
                };
                return match picture {
                    Some(p) if p.is_numeric() => Ok(bytes),
                    _ => wrong(format!("USAGE {u} needs a numeric picture")),
                };
            }
            if let Ok(1..=16) = number.parse::<i128>() {
                // "A non-BINARY usage should not have a length specifier" (COBCH1804, afs1742953264826).
                let page = "COBCH1804, afs1742953264826";
                let (with, remedy) = match s.comp {
                    Some(Comp::Display) => ("COMP\"DISPLAY\"", ", or give COMP\"BINARY\""),
                    Some(Comp::Packed) => ("COMP\"PACKED\"", ", or give COMP\"BINARY\""),
                    Some(Comp::Unpacked) => ("COMP\"UNPACKED\"", ", or give COMP\"BINARY\""),
                    // A rule file with COMP decimal: COMP is not binary by the rule, and COMP"BINARY" gives it back.
                    Some(Comp::Decimal) => ("storage.comp = \"decimal\"", ", or give COMP\"BINARY\""),
                    // MS. No page tells what COMP"BINARY" does beside it.
                    Some(Comp::Binary) | None => ("MS", ""),
                };
                return wrong(format!(
                    "USAGE {u} with {with}: only a binary item can have a number of bytes, and COMP is none then ({page}); remove the number{remedy}; \
                     BINARY ({number}) is binary with every directive"
                ));
            }
            if is_integer_text(number) {
                let page = if mf { "HRLHLHPDF40Q, COBCH1803" } else { "RM/COBOL Language Reference 12, p. 140" };
                return wrong(format!("USAGE {u}: the number of bytes has to be from 1 to 16 ({page})"));
            }
            return Err(NoSize::Unknown(format!("USAGE {u}: {number} is no constant of level 78 with an integer which is described before this entry")));
        }
        // Another usage with parentheses, as `LONG-VARBINARY(5)`: not supported, as before.
        Usage::Other(u) if u.contains('(') => {
            return Err(NoSize::Unknown(format!("not supported: USAGE {u}, with its number of bytes")));
        }
        Usage::Other(u) => match s.usage(first_word(u)) {
            None => return Err(unknown(&format!("USAGE {u}"))),
            Some(UsageSize::Bytes(n)) => return Ok(*n),
            Some(other) => special = Some((other, u)),
        },
        _ => {}
    }
    // The number of bytes tells the size (HRLHLHPDF40Q; RM/COBOL Language Reference 12, p. 143).
    if let Some(n) = bytes {
        let word = if *usage == Usage::NativeBinary { "COMP-5" } else { "COMP" };
        let usage_text = match written {
            Some(w) => format!("USAGE {w}"),
            None => format!("USAGE {word} ({n})"),
        };
        let Some(size) = given_binary_size(n, rules) else { return Err(unknown(&usage_text)) };
        let Some(p) = picture else { return Err(NoSize::Unknown(format!("{usage_text} needs a numeric picture"))) };
        return match (p.is_numeric(), *usage == Usage::NativeBinary && p.category == Category::Alphanumeric) {
            (true, _) => Ok(size),
            // Whether the picture or the number tells the bytes of X(4) COMP-5 (4) is on no page.
            (false, true) => Err(NoSize::Unknown(format!("{usage_text} needs a numeric picture"))),
            (false, false) => wrong(format!("{usage_text} needs a numeric picture, not {}", p.text)),
        };
    }
    let p = picture.ok_or_else(|| NoSize::Wrong("no PICTURE".into()))?;
    let (digits, positions) = (p.digits as u64, p.positions as u64);
    // [MF] "The PICTURE character-string can contain up to 64 digit positions" (HRLHLHPDF40G, lhpdf40g of REUZE Developer 6.0d).
    if p.category == Category::Boolean && positions > MOST_BITS && rules.has_micro_focus_bits() {
        return wrong(format!("a boolean picture has at most {MOST_BITS} positions, not {positions} (HRLHLHPDF40G)"));
    }
    let cannot_have = |u: &str| NoSize::Wrong(format!("{u} cannot have the picture {}", p.text));
    // [MF] COMP, COMP-5 and COMP-X have more digits only with INTLEVEL"4" at these levels, see `Rules::with_syntax`.
    let is_long = match p.category {
        Category::Numeric => (19..=38).contains(&digits),
        Category::Alphanumeric => (9..=16).contains(&positions),
        _ => false,
    } && rules.dialect().long_numbers_need_intlevel;
    let told = |why: NoSize| match why {
        NoSize::Wrong(text) if is_long => NoSize::Wrong(format!(
            "{text}: more than 18 digits, or 8 characters, need INTLEVEL\"4\" at this level of Micro Focus (HRLHLHCLANU943, HRCDRHCDIR3T)"
        )),
        why => why,
    };
    let comp_x = |u: &str| {
        let (sizes, n) = match p.category {
            Category::Numeric => (&s.comp_x_digits, digits),
            Category::Alphanumeric => (&s.comp_x_characters, positions),
            _ => return Err(cannot_have(u)),
        };
        sizes.as_ref().ok_or_else(|| unknown(u))?.get(n).ok_or_else(|| told(cannot_have(u)))
    };
    if let Some((size, name)) = special {
        return match size {
            UsageSize::CompX => comp_x(&format!("USAGE {name}")),
            // Only N, B, / and 0, each a character of two bytes (HRLHLHEDBC0N, HRLHLHEDBC0O).
            UsageSize::TwoBytesEach
                if p.is_national()
                    && p.text.chars().all(|c| matches!(c.to_ascii_uppercase(), 'N' | 'B' | '/' | '(' | ')' | '0'..='9')) =>
            {
                Ok(2 * positions)
            }
            UsageSize::TwoBytesEach => Err(cannot_have(&format!("USAGE {name}"))),
            // The bytes of COMP-3.
            UsageSize::PackedBySign if p.is_numeric() && p.signed => Ok(digits / 2 + 1),
            // As COMP, and up to 10 digits at least the bytes of RM/COBOL, two digits in each. From 11 digits on a null byte goes
            // before the bytes of COMP, see `null_byte_before` (compatibility-guide-32 of COBOL for UNIX, HP MPE/iX 5.0).
            UsageSize::AsComp if p.is_numeric() && digits > 18 => Err(NoSize::Unknown(format!(
                "USAGE {name} of {digits} digits with COMP-6\"1\", as the page with the bytes of its binary number ends at 18 digits \
                 (compatibility-guide-32 of COBOL for UNIX, HP MPE/iX 5.0)"
            ))),
            UsageSize::AsComp if p.is_numeric() => {
                let size = size_of(picture, &Usage::Binary, None, sign, rules)?;
                Ok(if digits <= 10 { size.max(digits.div_ceil(2)) } else { size })
            }
            _ if p.is_numeric() => Ok(digits.div_ceil(2)),
            _ => Err(cannot_have(&format!("USAGE {name}"))),
        };
    }
    let wide = matches!(p.category, Category::National | Category::NationalEdited | Category::Dbcs);
    let needs_numeric = |u: &str| {
        if p.is_numeric() { Ok(digits) } else { Err(NoSize::Wrong(format!("USAGE {u} needs a numeric picture, not {}", p.text))) }
    };
    let with_sign = || positions + (p.is_numeric() && p.signed && sign.is_some_and(|s| s.separate)) as u64;
    Ok(match usage {
        Usage::Display if wide => 2 * positions,
        Usage::Display => with_sign(),
        Usage::Display1 => 2 * positions,
        Usage::National => 2 * with_sign(),
        Usage::Packed => needs_numeric("COMP-3")? / 2 + 1,
        Usage::Decimal | Usage::Unpacked => needs_numeric("with a digit in each byte (COMP-2 of ACUCOBOL-GT, COMP of RM/COBOL)")? + p.signed as u64,
        Usage::NativeBinary if p.category == Category::Alphanumeric && s.native_characters != Some(Sizes::None) => {
            let sizes = s.native_characters.as_ref().ok_or_else(|| unknown("COMP-5 with characters"))?;
            // Those between the sizes of the table take the next one.
            sizes.get(positions).ok_or_else(|| told(cannot_have("COMP-5")))?
        }
        Usage::Binary | Usage::NativeBinary => {
            let digits = needs_numeric("COMP")?;
            let sizes = match (usage, p.signed) {
                (Usage::NativeBinary, true) => &s.signed_native,
                (Usage::NativeBinary, false) => &s.unsigned_native,
                (_, true) => &s.signed_binary,
                (_, false) => &s.unsigned_binary,
            };
            let sizes = sizes.as_ref().ok_or_else(|| unknown("binary items"))?;
            sizes.get(digits).ok_or_else(|| told(NoSize::Wrong(format!("a binary item cannot have {digits} digits"))))?
        }
        Usage::CompX if s.comp_x_digits == Some(Sizes::None) => return wrong(format!("{} has no COMP-X", rules.name)),
        Usage::CompX => comp_x("COMP-X")?,
        Usage::Bit if p.category == Category::Boolean => positions.div_ceil(8),
        Usage::Bit => return wrong(format!("USAGE BIT needs a boolean picture, not {}", p.text)),
        _ => unreachable!("handled above"),
    })
}

/// Whether SYNCHRONIZED puts a binary item of this size on a boundary which no page tells: BINARY (n), COMP and COMP-5 of
/// more than 8 bytes with IBMCOMP (the point UDT051). The boundaries of its words are of 2, 4 and 8 bytes (HRLHLHCLANU935).
pub(crate) fn has_untold_boundary(usage: &Usage, bytes: Option<u64>, size: u64, rules: &Rules) -> bool {
    let s = &rules.storage.sync;
    let by_size = s.boundaries == Some(Boundaries::ByUsage) && s.groups_unchanged.is_some() && s.binary == Some(Alignment::Size);
    let is_by_words = rules.storage.given_binary_bytes == Some(GivenBytes::NextWord) && matches!(usage, Usage::Binary | Usage::NativeBinary);
    by_size && size > 8 && (is_by_words || bytes.is_some())
}

/// Whether the bytes of an item of this usage are a binary number, a floating-point one or an address, and not characters, packed
/// decimal or bits: "Only data items whose underlying representation is binary are affected by the SYNCHRONIZED clause"
/// (5.7.1.11 of the Reference Manual of ACUCOBOL-GT 8.1.3).
pub(crate) fn is_binary(usage: &Usage) -> bool {
    match usage {
        Usage::Display | Usage::Display1 | Usage::National | Usage::Packed | Usage::Decimal | Usage::Unpacked | Usage::Bit => false,
        // COMP-6 is packed decimal.
        Usage::Other(u) => !matches!(first_word(u), "COMP-6" | "COMPUTATIONAL-6"),
        _ => true,
    }
}

/// The boundary a SYNCHRONIZED item of this size is put on; `None` if it is
/// not known. `bytes`: [`DataItem::usage_bytes`].
pub fn sync_alignment(usage: &Usage, bytes: Option<u64>, size: u64, rules: &Rules) -> Option<u64> {
    let s = &rules.storage.sync;
    match s.boundaries? {
        // Of any usage, unless a directive leaves open where groups go (ACUSYNC).
        Boundaries::Even => return s.groups_unchanged.map(|_| 2),
        Boundaries::ByUsage => {}
    }
    let alignment: Option<&Alignment> = match usage {
        // By `storage.sync.characters`: for ACUCOBOL-GT "Only data items whose underlying
        // representation is binary are affected by the SYNCHRONIZED clause" (5.7.1.11 of its
        // Reference Manual of 8.1.3), so not Decimal.
        Usage::Display | Usage::Display1 | Usage::National | Usage::Packed | Usage::Decimal | Usage::Unpacked | Usage::Bit => {
            return s.characters.as_ref().and_then(|a| match a {
                Alignment::Bytes(n) => Some(*n),
                _ => None,
            });
        }
        // Where the groups around such an item go is not known, nor so where the item goes.
        _ if s.groups_unchanged.is_none() => return None,
        _ if has_untold_boundary(usage, bytes, size, rules) => return None,
        // Also BINARY (n) and the like, of n bytes or of the next word (HRLHLHPDF40Q).
        Usage::Binary | Usage::NativeBinary => s.binary.as_ref(),
        Usage::CompX => s.comp_x.as_ref(),
        Usage::Float => s.float.as_ref(),
        Usage::Double => s.double.as_ref(),
        Usage::Index => s.index.as_ref(),
        Usage::ObjectReference => match s.usages.get("OBJECT-REFERENCE") {
            Some(a) => a.as_ref(),
            None => s.address.as_ref(),
        },
        Usage::Pointer => s.address.as_ref(),
        Usage::ProcedurePointer => s.procedure_pointer.as_ref(),
        Usage::Other(u) if usage.sql_pseudo() == Some(SqlPseudo::Context) => s.binary.as_ref(),
        Usage::Other(_) if usage.sql_pseudo().is_some() => s.address.as_ref(),
        Usage::Other(u) => s.usage(first_word(u)),
    };
    alignment?.get(size)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// HRLHLHPDF40Q: the number of bytes behind the word does not make another usage of COMP-5; of COMP and BINARY neither.
    #[test]
    fn comp_5_with_the_number_of_its_bytes_hrlhlhpdf40q() {
        for (text, usage, number) in [
            ("COMP-5", Usage::NativeBinary, None),
            ("COMP-5 (4)", Usage::NativeBinary, Some("4")),
            ("COMPUTATIONAL-5(16)", Usage::NativeBinary, Some("16")),
            ("COMP (4)", Usage::Binary, Some("4")),
            ("COMPUTATIONAL (S)", Usage::Binary, Some("S")),
            ("BINARY( 4 )", Usage::Binary, Some("4")),
            ("COMP-4 (2)", Usage::Binary, Some("2")),
            ("COMPUTATIONAL-4", Usage::Binary, None),
            ("COMP-X (4)", Usage::Other("COMP-X (4)".into()), None),
            ("BINARY-LONG", Usage::Other("BINARY-LONG".into()), None),
        ] {
            assert_eq!((Usage::from_text(text), bytes_from_text(text)), (usage, number), "{text}");
        }
    }
    use cobaltite_rules::Dialect;
    use crate::picture::PictureSettings;

    fn size(pic: &str, usage: &str, dialect: Dialect) -> Result<u64, NoSize> {
        let p = Picture::parse(pic, &PictureSettings::default()).unwrap();
        size_of(Some(&p), &Usage::from_text(usage), bytes_from_text(usage).and_then(|n| n.parse().ok()), None, &Rules::of(dialect))
    }

    #[test]
    fn ibm_sizes() {
        let ibm = |p, u| size(p, u, Dialect::Ibm).unwrap();
        assert_eq!(ibm("S9(4)", "COMP"), 2);
        assert_eq!(ibm("S9(5)", "BINARY"), 4);
        assert_eq!(ibm("S9(9)", "COMP-5"), 4);
        assert_eq!(ibm("S9(10)", "COMP-4"), 8);
        assert_eq!(ibm("S9(7)V99", "COMP-3"), 5);
        assert_eq!(ibm("S9(6)", "PACKED-DECIMAL"), 4);
        assert_eq!(ibm("S9(7)", "DISPLAY"), 7);
        assert_eq!(ibm("N(5)", "NATIONAL"), 10);
        assert_eq!(ibm("G(5)", "DISPLAY-1"), 10);
        assert!(size("X(4)", "COMP", Dialect::Ibm).is_err());
        assert!(size("S9(19)", "COMP", Dialect::Ibm).is_err());
        assert!(size("9(4)", "COMP-X", Dialect::Ibm).is_err());
    }

    #[test]
    fn micro_focus_binary_sizes() {
        // Digits needing 1 to 8 bytes.
        let signed = [1, 1, 2, 2, 3, 3, 4, 4, 4, 5, 5, 6, 6, 6, 7, 7, 8, 8];
        let unsigned = [1, 1, 2, 2, 3, 3, 3, 4, 4, 5, 5, 5, 6, 6, 7, 7, 8, 8];
        for d in 1..=18usize {
            assert_eq!(size(&format!("S9({d})"), "COMP", Dialect::MicroFocus), Ok(signed[d - 1]), "S9({d})");
            assert_eq!(size(&format!("9({d})"), "COMP", Dialect::MicroFocus), Ok(unsigned[d - 1]), "9({d})");
        }
        // 19 to 38 digits (HRLHLHCLANU935).
        let signed = [9, 9, 9, 10, 10, 11, 11, 11, 12, 12, 13, 13, 13, 14, 14, 15, 15, 16, 16, 16];
        let unsigned = [8, 9, 9, 10, 10, 10, 11, 11, 12, 12, 13, 13, 13, 14, 14, 15, 15, 15, 16, 16];
        for d in 19..=38usize {
            for usage in ["COMP", "BINARY", "COMP-4", "COMP-5"] {
                assert_eq!(size(&format!("S9({d})"), usage, Dialect::MicroFocus), Ok(signed[d - 19]), "S9({d}) {usage}");
                assert_eq!(size(&format!("9({d})"), usage, Dialect::MicroFocus), Ok(unsigned[d - 19]), "9({d}) {usage}");
            }
            assert_eq!(size(&format!("9({d})"), "COMP-X", Dialect::MicroFocus), Ok(unsigned[d - 19]), "9({d}) COMP-X");
        }
        for usage in ["COMP", "COMP-5", "COMP-X"] {
            assert!(size("9(39)", usage, Dialect::MicroFocus).is_err(), "{usage}");
        }
        // X(1) to X(16) are as many bytes (HRLHLHPDF40Q of 4.0 on, HRLHLHCLANU943).
        for usage in ["COMP-5", "COMP-X"] {
            for n in 1..=16 {
                assert_eq!(size(&format!("X({n})"), usage, Dialect::MicroFocus), Ok(n), "X({n}) {usage}");
            }
            assert!(size("X(17)", usage, Dialect::MicroFocus).is_err(), "{usage}");
        }
        assert_eq!(size("X(2)", "COMP-X", Dialect::MicroFocus), Ok(2));
        assert_eq!(size("X(8)", "COMP-5", Dialect::MicroFocus), Ok(8));
        // Fewer or more bytes than the digits need.
        assert_eq!(size("9(4)", "COMP(1)", Dialect::MicroFocus), Ok(1));
        assert_eq!(size("S9(2)", "BINARY (3)", Dialect::MicroFocus), Ok(3));
        assert_eq!(size("9(9)", "COMP-5(16)", Dialect::MicroFocus), Ok(16));
        assert!(size("X(2)", "COMP(2)", Dialect::MicroFocus).is_err());
        // Not from 1 to 16, and a name which is no constant: the text which `item` of build.rs leaves (HRLHLHPDF40Q, HRLHLHPDF40R).
        for (text, says) in [("COMP (17)", "from 1 to 16 (HRLHLHPDF40Q, COBCH1803)"), ("BINARY (0)", "from 1 to 16"), ("COMP-5 (-1)", "from 1 to 16"), ("COMP (S)", "S is no constant of level 78")] {
            let why = match size_of(None, &Usage::Other(text.into()), None, None, &Rules::of(Dialect::MicroFocus)) {
                Err(NoSize::Wrong(why)) if text != "COMP (S)" => why,
                Err(NoSize::Unknown(why)) if text == "COMP (S)" => why,
                other => panic!("{text}: {other:?}"),
            };
            assert!(why.starts_with(&format!("USAGE {text}: ")) && why.contains(says), "{why}");
        }
        assert!(size("9(4)", "COMP(2)", Dialect::GnuCobol).is_err());
        assert!(size("X(8)", "COMP", Dialect::MicroFocus).is_err());
    }

    /// Up to 2.2 Update 1 binary items have at most 18 digits or 8 characters by default, and the refusal names INTLEVEL"4"
    /// (HRLHLHCLANU943, HRCDRHCDIR3T); from 2.2 Update 2 on they have 38 or 16. Of COMP-3 and NCHAR it says nothing.
    #[test]
    fn micro_focus_long_binaries_by_level_hrlhlhclanu943() {
        let at = |pic: &str, usage: &str, syntax: &str| {
            let p = Picture::parse(pic, &PictureSettings::default()).unwrap();
            size_of(Some(&p), &Usage::from_text(usage), None, None, &Rules::of(Dialect::MicroFocus).with_syntax(syntax))
        };
        let long = [("S9(19)", "COMP", 9), ("9(19)", "BINARY", 8), ("S9(38)", "COMP-5", 16), ("9(20)", "COMP-X", 9), ("X(9)", "COMP-X", 9), ("X(16)", "COMP-5", 16)];
        for (pic, usage, bytes) in long {
            for syntax in ["MF:SX-2.2", "MF:NE-5.1", "MF:VC-2.1", "MF:VC-2.2", "MF:VC-2.2-U1", "MF:LEVEL-16", "MF:LEVEL-17"] {
                let Err(NoSize::Wrong(why)) = at(pic, usage, syntax) else { panic!("{pic} {usage} {syntax}") };
                assert!(why.contains("need INTLEVEL\"4\"") && why.contains("HRLHLHCLANU943"), "{syntax}: {why}");
            }
            for syntax in ["MF:VC-2.2-U2", "MF:VC-2.3", "MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:LEVEL-18", "MF:VC-3.0", "MF:VC-11.0", "MF:VC-12.0"] {
                assert_eq!(at(pic, usage, syntax), Ok(bytes), "{pic} {usage} {syntax}");
            }
        }
        for (pic, usage, bytes) in [("S9(18)", "COMP", 8), ("9(18)", "COMP-X", 8), ("X(8)", "COMP-X", 8), ("X(8)", "COMP-5", 8), ("S9(38)", "COMP-3", 20)] {
            assert_eq!(at(pic, usage, "MF:VC-2.1"), Ok(bytes), "{pic} {usage}");
        }
        for (pic, usage) in [("X(9)", "NCHAR"), ("9(39)", "COMP"), ("X(17)", "COMP-X")] {
            let Err(NoSize::Wrong(why)) = at(pic, usage, "MF:VC-2.1") else { panic!("{pic} {usage}") };
            assert!(!why.contains("INTLEVEL"), "{why}");
        }
    }

    /// HRLHLHEDBC0N, HRLHLHEDBC0O: N, B, / and 0 are characters of two bytes.
    #[test]
    fn micro_focus_nchar_sizes() {
        let mf = |p, u| size(p, u, Dialect::MicroFocus);
        assert_eq!((mf("N(5)", "NCHAR"), mf("NBN/N0", "JAPANESE"), mf("N(2)B(3)", "NCHAR")), (Ok(10), Ok(12), Ok(10)));
        assert!(matches!(mf("X(4)", "NCHAR"), Err(NoSize::Wrong(_))));
        assert!(matches!(mf("N(4)", "EVENT-POINTER"), Err(NoSize::Unknown(_))));
        assert!(matches!(size("N(4)", "NCHAR", Dialect::Ibm), Err(NoSize::Unknown(_))));
    }

    #[test]
    fn fujitsu_and_hitachi_sizes() {
        for d in [Dialect::Fujitsu, Dialect::Fujitsu64, Dialect::Hitachi, Dialect::Hitachi64] {
            let of = |p, u| size(p, u, d);
            assert_eq!((of("S9(4)", "COMP"), of("S9(5)", "COMP-5"), of("9(10)", "BINARY")), (Ok(2), Ok(4), Ok(8)));
            assert_eq!((of("S9(7)", "COMP-3"), of("N(3)", "DISPLAY")), (Ok(4), Ok(6)));
            assert_eq!((of("1(9)", "DISPLAY"), of("1(9)", "BIT"), of("1(8)", "BIT")), (Ok(9), Ok(2), Ok(1)));
            let address = if matches!(d, Dialect::Fujitsu | Dialect::Hitachi) { 4 } else { 8 };
            for u in ["INDEX", "POINTER"] {
                assert_eq!(size_of(None, &Usage::from_text(u), None, None, &Rules::of(d)), Ok(address));
            }
        }
        let x = |p| size(p, "COMP-X", Dialect::Hitachi);
        assert_eq!((x("9(2)"), x("9(4)"), x("9(5)"), x("9(18)")), (Ok(1), Ok(2), Ok(4), Ok(8)));
        assert!(size("9(2)", "COMP-X", Dialect::Fujitsu).is_err());
        assert!(size("1(4)", "BIT", Dialect::Ibm).is_err());
    }
}

#[cfg(test)]
mod sql_pseudotype_tests {
    use super::*;
    use cobaltite_rules::Dialect;

    #[test]
    fn sizes_of_pro_cobol_pseudotypes() {
        let gc = Rules::of(Dialect::GnuCobol);
        let ibm = Rules::of(Dialect::Ibm);
        let size = |u: &str, rules: &Rules| size_of(None, &Usage::from_text(u), None, None, rules);
        // SQL-CONTEXT is as long as S9(9) COMP on every compiler.
        for rules in [&gc, &ibm] {
            assert_eq!(size("SQL-CONTEXT", rules), Ok(4));
        }
        // The handles are as long as an address: 8 for GnuCOBOL, 4 for IBM.
        for u in ["SQL-CURSOR", "SQL-ROWID", "SQL-BLOB", "SQL-CLOB", "SQL-NCLOB", "SQL-BFILE"] {
            assert_eq!(size(u, &gc), Ok(8), "{u}");
            assert_eq!(size(u, &ibm), Ok(4), "{u}");
        }
        // Any other name of SQL is still not known.
        assert!(size("SQL-FOO", &gc).is_err());
    }
}
