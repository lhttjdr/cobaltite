//! What a compiled program has besides its code: the descriptions of its items, its rules and
//! its constants. `cobaltite-llvm` writes it into the program with postcard, and the runtime
//! reads it when the program starts. Code refers to its parts by their index.

use cobaltite_rules::RunRules;
use cobaltite_runtime::connection::Shape;
use cobaltite_runtime::{Decimal, Figurative, Kind};
use serde::{Deserialize, Serialize};

/// Changes whenever [`Meta`] or the functions of the runtime change in a way which programs that
/// were compiled before cannot go with.
pub const VERSION: u32 = 5;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Meta {
    pub version: u32,
    pub kinds: Vec<Kind>,
    pub programs: Vec<ProgramMeta>,
    pub constants: Vec<Constant>,
    /// Names of items and programs, and texts of errors which the code knows when it is compiled.
    pub texts: Vec<String>,
    /// The files which positions are in, as the interpreter shows them. With `true` the name is
    /// shown without the current folder, if it is in there.
    pub places: Vec<(String, bool)>,
    /// The place, line and column of each operation.
    pub positions: Vec<(u32, i32, i32)>,
    pub files: Vec<FileMeta>,
    /// What the switches are at first, UPSI-0 or SWITCH-0 and those after it.
    pub switches: Vec<bool>,
    /// Each call of a function.
    pub calls: Vec<crate::CallMeta>,
    /// The modes of the declaratives of each description of a file which has some, as
    /// [`crate::INPUT`] and the like, or [`crate::ANY_MODE`]. The first has none.
    pub declaratives: Vec<Vec<u8>>,
    /// The keys of each SORT, MERGE and SORT of a table.
    pub sort_keys: Vec<Vec<cobaltite_runtime::sorting::SortKey>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProgramMeta {
    pub name: String,
    pub rules: RunRules,
    /// DECIMAL-POINT IS COMMA.
    pub comma_is_point: bool,
    /// PROGRAM COLLATING SEQUENCE.
    pub collation: Option<cobaltite_runtime::Collation>,
    /// The program which contains it.
    pub parent: Option<u32>,
    pub is_common: bool,
    pub is_initial: bool,
}

/// A literal or figurative constant.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Constant {
    Text(Vec<u8>),
    National(Vec<u8>),
    /// With the digits it is written with.
    Number(Decimal, u32),
    Figurative(Figurative),
}

/// A file of a program, as the interpreter's connector has it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FileMeta {
    pub name: String,
    pub shape: Shape,
    /// The rules of its program, see [`RunRules::closed_files_have_modes`] and
    /// [`RunRules::cuts_lengths`].
    pub closed_files_have_modes: bool,
    pub cuts_lengths: bool,
    /// NOADV of IBM, for a file which is written with ADVANCING.
    pub has_control_byte: bool,
    pub has_linage: bool,
    /// The program which has it, in [`Meta::programs`].
    pub program: u32,
    /// It is the work file of SORT and MERGE.
    pub is_for_sort: bool,
}
