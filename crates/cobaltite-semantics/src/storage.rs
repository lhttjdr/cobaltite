//! How much storage elementary items take, per compiler.
//!
//! IBM: Enterprise COBOL for z/OS Language Reference, "USAGE clause" and
//! "SYNCHRONIZED clause". Micro Focus: its defaults, i.e. byte-granular
//! binary items (NOIBMCOMP). Fujitsu: NetCOBOL's COBOL文法書 (B1WD-1361),
//! 1.3.5 and 5.4.12 to 5.4.15, with its defaults BINARY(WORD) and SYNC(FJ).
//! Hitachi: COBOL2002 言語 拡張仕様編 (address items, COMP-X, USAGE BIT) and
//! 使用の手引 (what is different with 64 bits). GnuCOBOL: what cobc 3.2 does with
//! its default configuration, see the example `compare_layouts`.

use crate::picture::{Category, Picture};

/// The compiler whose rules apply.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Dialect {
    /// IBM Enterprise COBOL for z/OS, 31-bit addressing.
    #[default]
    Ibm,
    MicroFocus,
    /// Fujitsu NetCOBOL, 32-bit.
    Fujitsu,
    Fujitsu64,
    /// Hitachi COBOL2002, 32-bit.
    Hitachi,
    Hitachi64,
    /// GnuCOBOL with `-std=default`, 64-bit.
    GnuCobol,
}

impl Dialect {
    pub fn is_fujitsu(self) -> bool {
        matches!(self, Dialect::Fujitsu | Dialect::Fujitsu64)
    }

    pub fn is_hitachi(self) -> bool {
        matches!(self, Dialect::Hitachi | Dialect::Hitachi64)
    }

    /// The bytes of pointers, index items and the like.
    fn address_size(self) -> u64 {
        if matches!(self, Dialect::Fujitsu64 | Dialect::Hitachi64 | Dialect::GnuCobol) { 8 } else { 4 }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Usage {
    Display,
    /// DBCS, two bytes per character.
    Display1,
    National,
    /// COMP, COMP-4, BINARY.
    Binary,
    /// COMP-5: binary, using the full range of the storage.
    NativeBinary,
    /// COMP-X: unsigned binary sized in bytes (Micro Focus).
    CompX,
    /// COMP-3, PACKED-DECIMAL.
    Packed,
    /// COMP-1.
    Float,
    /// COMP-2.
    Double,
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

impl Usage {
    /// From the text of a `usageOperand`, upper case.
    pub fn from_text(text: &str) -> Usage {
        let first = text.split_whitespace().next().unwrap_or_default();
        match first {
            "DISPLAY" => Usage::Display,
            "DISPLAY-1" => Usage::Display1,
            "NATIONAL" => Usage::National,
            "BINARY" | "COMP" | "COMPUTATIONAL" | "COMP-4" | "COMPUTATIONAL-4" => Usage::Binary,
            "COMP-5" | "COMPUTATIONAL-5" => Usage::NativeBinary,
            "COMP-X" | "COMPUTATIONAL-X" => Usage::CompX,
            "COMP-3" | "COMPUTATIONAL-3" | "PACKED-DECIMAL" => Usage::Packed,
            "COMP-1" | "COMPUTATIONAL-1" => Usage::Float,
            "COMP-2" | "COMPUTATIONAL-2" => Usage::Double,
            "INDEX" => Usage::Index,
            "POINTER" | "ADDRESS" => Usage::Pointer,
            "PROCEDURE-POINTER" => Usage::ProcedurePointer,
            "OBJECT" => Usage::ObjectReference,
            "BIT" => Usage::Bit,
            _ => Usage::Other(text.to_string()),
        }
    }

    /// Usages which go without a picture.
    pub fn is_self_describing(&self) -> bool {
        matches!(
            self,
            Usage::Float
                | Usage::Double
                | Usage::Index
                | Usage::Pointer
                | Usage::ProcedurePointer
                | Usage::ObjectReference
        ) || self.fixed_size().is_some()
    }

    /// The bytes of the less common usages whose name tells their size.
    fn fixed_size(&self) -> Option<u64> {
        let Usage::Other(text) = self else { return None };
        Some(match text.split_whitespace().next()? {
            "BINARY-CHAR" => 1,
            "BINARY-SHORT" | "SIGNED-SHORT" | "UNSIGNED-SHORT" | "NATIVE-2" => 2,
            "BINARY-LONG" | "BINARY-INT" | "SIGNED-INT" | "UNSIGNED-INT" | "NATIVE-4" => 4,
            "FLOAT" | "FLOAT-SHORT" | "FLOAT-BINARY-32" | "POINTER-32" => 4,
            "BINARY-DOUBLE" | "BINARY-LONG-LONG" | "NATIVE-8" => 8,
            "DOUBLE" | "FLOAT-LONG" | "FLOAT-BINARY-64" | "FLOAT-DECIMAL-16" => 8,
            "FLOAT-BINARY-128" | "FLOAT-DECIMAL-34" => 16,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sign {
    pub leading: bool,
    pub separate: bool,
}

/// Bytes taken by one elementary item, or why that cannot be told.
pub fn size_of(picture: Option<&Picture>, usage: &Usage, sign: Option<Sign>, dialect: Dialect) -> Result<u64, String> {
    let gnu = dialect == Dialect::GnuCobol;
    match usage {
        Usage::Float => return Ok(4),
        Usage::Double => return Ok(8),
        Usage::Index if gnu => return Ok(4),
        Usage::Index | Usage::Pointer | Usage::ObjectReference => return Ok(dialect.address_size()),
        Usage::ProcedurePointer => return Ok(if dialect == Dialect::Ibm { 8 } else { dialect.address_size() }),
        Usage::Bit if !dialect.is_fujitsu() && !dialect.is_hitachi() && !gnu => {
            return Err("no storage rules for USAGE BIT".into())
        }
        // Pro*COBOL's: SQL-CURSOR, SQL-CONTEXT, SQL-ROWID, SQL-CLOB...
        Usage::Other(u) if u.starts_with("SQL-") => {
            return Err(format!("{u} is replaced by the precompiler, and its manual does not tell by what"))
        }
        Usage::Other(u) if gnu && gnucobol_size(u, picture).is_some() => return gnucobol_size(u, picture).unwrap(),
        Usage::Other(u) => return usage.fixed_size().ok_or_else(|| format!("no storage rules for USAGE {u}")),
        _ => {}
    }
    let p = picture.ok_or("no PICTURE")?;
    let wide = matches!(p.category, Category::National | Category::NationalEdited | Category::Dbcs);
    let needs_numeric = |u: &str| {
        if p.is_numeric() { Ok(p.digits as u64) } else { Err(format!("USAGE {u} needs a numeric picture, not {}", p.text)) }
    };
    Ok(match usage {
        Usage::Display if wide => 2 * p.positions as u64,
        Usage::Display => p.positions as u64 + (p.is_numeric() && p.signed && sign.is_some_and(|s| s.separate)) as u64,
        Usage::Display1 => 2 * p.positions as u64,
        Usage::National => {
            2 * (p.positions as u64 + (p.is_numeric() && p.signed && sign.is_some_and(|s| s.separate)) as u64)
        }
        Usage::Packed => needs_numeric("COMP-3")? / 2 + 1,
        Usage::NativeBinary if gnu && p.category == Category::Alphanumeric => {
            // The digits which fit in as many bytes, and then the size for these.
            let digits = [2, 4, 7, 9, 12, 14, 16, 18].get(p.positions as usize - 1);
            binary_size(*digits.ok_or("COMP-5 is at most X(8)")?, false, dialect)?
        }
        Usage::NativeBinary if dialect == Dialect::MicroFocus && p.category == Category::Alphanumeric => p.positions as u64,
        Usage::Binary | Usage::NativeBinary => binary_size(needs_numeric("COMP")?, p.signed, dialect)?,
        Usage::CompX => match dialect {
            Dialect::Ibm => return Err("COMP-X is not an IBM usage".into()),
            Dialect::Fujitsu | Dialect::Fujitsu64 => return Err("COMP-X is not a Fujitsu usage".into()),
            Dialect::Hitachi | Dialect::Hitachi64 => match needs_numeric("COMP-X")? {
                1..=2 => 1,
                digits => binary_size(digits, false, dialect)?,
            },
            Dialect::GnuCobol => comp_x_size(p).ok_or_else(|| format!("COMP-X cannot have the picture {}", p.text))?,
            Dialect::MicroFocus if p.category == Category::Alphanumeric => p.positions as u64,
            Dialect::MicroFocus => binary_size(needs_numeric("COMP-X")?, false, dialect)?,
        },
        Usage::Bit if p.category == Category::Boolean => p.positions.div_ceil(8) as u64,
        Usage::Bit => return Err(format!("USAGE BIT needs a boolean picture, not {}", p.text)),
        _ => unreachable!("handled above"),
    })
}

/// COMP-X and COMP-N of GnuCOBOL.
fn comp_x_size(p: &Picture) -> Option<u64> {
    match p.category {
        // Taken for 9(36) if longer.
        Category::Alphanumeric => Some(if p.positions > 8 { 15 } else { p.positions as u64 }),
        Category::Numeric if p.digits <= 38 => {
            let largest = 10u128.pow(p.digits) - 1;
            Some((1..16).find(|b| largest < 1u128 << (8 * b)).unwrap_or(16))
        }
        _ => None,
    }
}

/// The usages which only GnuCOBOL has, or has another size for. `None` if it
/// is none of these.
fn gnucobol_size(usage: &str, picture: Option<&Picture>) -> Option<Result<u64, String>> {
    let needs = |size: fn(&Picture) -> Option<u64>| {
        let p = picture.ok_or("no PICTURE")?;
        size(p).ok_or_else(|| format!("USAGE {usage} cannot have the picture {}", p.text))
    };
    Some(match usage.split_whitespace().next()? {
        "COMP-6" | "COMPUTATIONAL-6" => needs(|p| p.is_numeric().then(|| (p.digits as u64).div_ceil(2))),
        "COMP-N" | "COMPUTATIONAL-N" => needs(comp_x_size),
        "PROGRAM-POINTER" => Ok(8),
        "SIGNED-LONG" | "UNSIGNED-LONG" | "BINARY-C-LONG" => {
            Err(format!("{usage} is a long of C: 4 bytes on Windows, mostly 8 elsewhere"))
        }
        "HANDLE" => Ok(4),
        "FLOAT-EXTENDED" => Ok(16),
        _ => return None,
    })
}

fn binary_size(digits: u64, signed: bool, dialect: Dialect) -> Result<u64, String> {
    match dialect {
        Dialect::Ibm | Dialect::Fujitsu | Dialect::Fujitsu64 | Dialect::Hitachi | Dialect::Hitachi64 => match digits {
            1..=4 => Ok(2),
            5..=9 => Ok(4),
            10..=18 => Ok(8),
            _ => Err(format!("a binary item cannot have {digits} digits")),
        },
        Dialect::GnuCobol => match digits {
            1..=2 => Ok(1),
            3..=4 => Ok(2),
            5..=9 => Ok(4),
            10..=18 => Ok(8),
            _ => Err(format!("a binary item cannot have {digits} digits")),
        },
        Dialect::MicroFocus => {
            if digits > 18 {
                return Err(format!("a binary item cannot have {digits} digits"));
            }
            // The fewest bytes which hold the largest value.
            let largest = 10u128.pow(digits as u32) - 1;
            Ok((1..=8).find(|b| largest < 1u128 << (8 * b - signed as u32)).unwrap_or(8) as u64)
        }
    }
}

/// The boundary a SYNCHRONIZED item is put on.
pub fn sync_alignment(usage: &Usage, size: u64, dialect: Dialect) -> u64 {
    if dialect == Dialect::GnuCobol {
        return match usage {
            Usage::Other(u) if u.starts_with("COMP-6") || u.starts_with("COMPUTATIONAL-6") => 1,
            Usage::Display | Usage::Display1 | Usage::National | Usage::Packed | Usage::Bit => 1,
            // COMP-X can have any size.
            _ if size.is_power_of_two() => size,
            _ => 1,
        };
    }
    match usage {
        // The clause has no effect on these.
        Usage::Pointer | Usage::ObjectReference if dialect.is_fujitsu() => 1,
        // BINARY-SHORT and the like.
        Usage::Other(_) if dialect.is_fujitsu() && usage.fixed_size() == Some(2) => 2,
        Usage::Other(_) if dialect.is_fujitsu() && usage.fixed_size().is_some() => 4,
        Usage::Index if dialect.is_fujitsu() => 4,
        Usage::Binary | Usage::NativeBinary if size == 2 => 2,
        Usage::Binary | Usage::NativeBinary => 4,
        Usage::Float | Usage::Index | Usage::Pointer | Usage::ObjectReference => 4,
        Usage::Double | Usage::ProcedurePointer => 8,
        _ => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::picture::PictureSettings;

    fn size(pic: &str, usage: &str, dialect: Dialect) -> Result<u64, String> {
        let p = Picture::parse(pic, &PictureSettings::default()).unwrap();
        size_of(Some(&p), &Usage::from_text(usage), None, dialect)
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
        assert_eq!(size("X(2)", "COMP-X", Dialect::MicroFocus), Ok(2));
        assert_eq!(size("X(8)", "COMP-5", Dialect::MicroFocus), Ok(8));
        assert!(size("X(8)", "COMP", Dialect::MicroFocus).is_err());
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
                assert_eq!(size_of(None, &Usage::from_text(u), None, d), Ok(address));
            }
        }
        let x = |p| size(p, "COMP-X", Dialect::Hitachi);
        assert_eq!((x("9(2)"), x("9(4)"), x("9(5)"), x("9(18)")), (Ok(1), Ok(2), Ok(4), Ok(8)));
        assert!(size("9(2)", "COMP-X", Dialect::Fujitsu).is_err());
        assert!(size("1(4)", "BIT", Dialect::Ibm).is_err());
    }
}
