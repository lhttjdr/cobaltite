//! Which kinds of items can be moved to and compared with each other.

/// What an item holds, as far as MOVE and conditions care.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemKind {
    Group,
    Alphabetic,
    Alphanumeric,
    AlphanumericEdited,
    /// A number of characters without decimals.
    Integer,
    Decimal,
    /// The same, but binary or packed.
    ComputationalInteger,
    ComputationalDecimal,
    FloatingPoint,
    NumericEdited,
    National,
    Pointer,
    Index,
}

impl ItemKind {
    /// In the order of their declaration.
    pub const ALL: [ItemKind; 13] = [
        ItemKind::Group,
        ItemKind::Alphabetic,
        ItemKind::Alphanumeric,
        ItemKind::AlphanumericEdited,
        ItemKind::Integer,
        ItemKind::Decimal,
        ItemKind::ComputationalInteger,
        ItemKind::ComputationalDecimal,
        ItemKind::FloatingPoint,
        ItemKind::NumericEdited,
        ItemKind::National,
        ItemKind::Pointer,
        ItemKind::Index,
    ];

    /// As rule files call it.
    pub fn name(self) -> &'static str {
        match self {
            ItemKind::Group => "group",
            ItemKind::Alphabetic => "alphabetic",
            ItemKind::Alphanumeric => "alphanumeric",
            ItemKind::AlphanumericEdited => "alphanumeric-edited",
            ItemKind::Integer => "integer",
            ItemKind::Decimal => "decimal",
            ItemKind::ComputationalInteger => "computational-integer",
            ItemKind::ComputationalDecimal => "computational-decimal",
            ItemKind::FloatingPoint => "floating-point",
            ItemKind::NumericEdited => "numeric-edited",
            ItemKind::National => "national",
            ItemKind::Pointer => "pointer",
            ItemKind::Index => "index",
        }
    }

    pub(crate) fn named(name: &str) -> Option<ItemKind> {
        ItemKind::ALL.into_iter().find(|k| k.name() == name)
    }
}

/// Whether something is possible with two kinds of items; `None` if it is not
/// known.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pairs([[Option<bool>; 13]; 13]);

impl Pairs {
    pub fn get(&self, a: ItemKind, b: ItemKind) -> Option<bool> {
        self.0[a as usize][b as usize]
    }

    pub(crate) fn set(&mut self, a: ItemKind, b: ItemKind, is_possible: Option<bool>) {
        self.0[a as usize][b as usize] = is_possible;
    }
}
