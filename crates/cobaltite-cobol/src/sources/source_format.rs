use std::fmt;

use cobaltite_core::{Tag, Token};

/// The COBOL source formats (`koopa.cobol.sources.SourceFormat`). Each maps
/// onto a token tag (see [`SourceFormat::tag`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(clippy::upper_case_acronyms)]
pub enum SourceFormat {
    /// Columns 1-6: sequence number area; column 7: indicator area; columns
    /// 8-72: program text (areas A and B); columns 73 and beyond:
    /// identification area.
    FIXED,
    /// The entire line is program text. The first character may be used as
    /// an indicator.
    FREE,
    /// Like [`SourceFormat::FIXED`], except that area B is not limited in
    /// size.
    VARIABLE,
    /// The reference format of HP NonStop. Column 1: indicator area; all
    /// after that: program text.
    TANDEM,
}

impl SourceFormat {
    pub const ALL: [SourceFormat; 4] =
        [SourceFormat::FIXED, SourceFormat::FREE, SourceFormat::VARIABLE, SourceFormat::TANDEM];

    /// The tag which marks tokens as being in this format.
    pub fn tag(self) -> Tag {
        match self {
            SourceFormat::FIXED => Tag::FIXED,
            SourceFormat::FREE => Tag::FREE,
            SourceFormat::VARIABLE => Tag::VARIABLE,
            SourceFormat::TANDEM => Tag::TANDEM,
        }
    }

    pub fn from_tag(tag: Tag) -> Option<SourceFormat> {
        match tag {
            Tag::FIXED => Some(SourceFormat::FIXED),
            Tag::FREE => Some(SourceFormat::FREE),
            Tag::VARIABLE => Some(SourceFormat::VARIABLE),
            Tag::TANDEM => Some(SourceFormat::TANDEM),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            SourceFormat::FIXED => "FIXED",
            SourceFormat::FREE => "FREE",
            SourceFormat::VARIABLE => "VARIABLE",
            SourceFormat::TANDEM => "TANDEM",
        }
    }

    /// The source format tagged on the token; [`SourceFormat::FIXED`] if
    /// none was set.
    pub fn for_token(token: &Token) -> SourceFormat {
        if token.has_tag(Tag::FREE) {
            SourceFormat::FREE
        } else if token.has_tag(Tag::VARIABLE) {
            SourceFormat::VARIABLE
        } else if token.has_tag(Tag::TANDEM) {
            SourceFormat::TANDEM
        } else {
            SourceFormat::FIXED
        }
    }

    /// The columns of area A, in which headers begin: not in free format. That of NonStop: COBOL Manual for TNS/E and TNS/X, PDF p. 39,
    /// figure 1, and "area A of those lines", p. 97.
    pub fn area_a(self) -> Option<std::ops::RangeInclusive<i32>> {
        match self {
            SourceFormat::FIXED | SourceFormat::VARIABLE => Some(8..=11),
            SourceFormat::TANDEM => Some(2..=5),
            SourceFormat::FREE => None,
        }
    }

    /// Case-insensitive lookup by name; `None` if it does not match.
    pub fn from_name(name: &str) -> Option<SourceFormat> {
        let upper = name.to_uppercase();
        SourceFormat::ALL.into_iter().find(|f| f.name() == upper)
    }
}

impl fmt::Display for SourceFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl From<SourceFormat> for Tag {
    fn from(f: SourceFormat) -> Tag {
        f.tag()
    }
}
