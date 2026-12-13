//! Where compilers differ in what programs do.

use cobaltite_runtime::Repr;
use cobaltite_rules::RunLike;

/// The rules of a compiler. All of them are here, so that it is clear what a
/// dialect means for a program. How items are stored is not: the semantic
/// model knows that.
///
/// Those of IBM are in the manuals of Enterprise COBOL. Those of GnuCOBOL are
/// what programs do when compiled by cobc 3.2 with its default configuration.
/// Where that is undefined, such as for items with invalid numbers or
/// subscripts which are out of range, the program ends with an error for both.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rules {
    /// Intermediate results have all their digits, and quotients 38 decimals.
    /// Otherwise they have the digits of their [`Form`](cobaltite_runtime::Form).
    pub is_exact: bool,
    /// Without ON SIZE ERROR, division by zero leaves the targets as they
    /// are. Otherwise it ends the program.
    pub ignores_division_by_zero: bool,
    /// Items without a VALUE start as INITIALIZE makes them, the indexes of
    /// tables with 1, and EXTERNAL records as LOW-VALUES even with a VALUE.
    /// Otherwise all without one are LOW-VALUES.
    pub clears_data: bool,
    /// The digits which a number can have.
    pub max_digits: u32,
    /// How an index and RETURN-CODE are kept, and the digits of the latter.
    /// SORT-RETURN is the same.
    pub integer: Repr,
    pub return_code: (Repr, u32),
    /// LENGTH OF is like a literal with this many digits, or else with those
    /// it needs. So is FUNCTION LENGTH in the latter case.
    pub length_digits: Option<u32>,
    /// COMP-1 and COMP-2 are binary. Otherwise they are the hexadecimal ones
    /// of the mainframe, which are not supported.
    pub has_binary_floats: bool,
    /// DISPLAY shows COMP-5 items as the integers they are kept as, with the
    /// digits which fit in as many bytes. Otherwise with a decimal point.
    pub shows_native_integers: bool,
    /// Only MOVE and INITIALIZE change the whole of a group which has the
    /// number of its occurrences in it. For other statements it ends where it
    /// does before them. Otherwise it is the whole for all.
    pub only_moves_fill_groups: bool,
    /// DISPLAY can have ON EXCEPTION. Otherwise one after a DISPLAY belongs to
    /// the CALL which that is in.
    pub display_has_exceptions: bool,
    /// The names of programs are the same only if their case is.
    pub names_have_case: bool,
    /// INSPECT looks for what one phrase wants in all of the text, and then
    /// for the next one. Otherwise all phrases are tried at a position before
    /// it goes on to the next one.
    pub inspects_by_phrase: bool,
    /// ACCEPT from the console converts numbers, and gets nothing at the end
    /// of the input. Otherwise the characters are taken as they are.
    pub accepts_numbers: bool,
    /// Files as GnuCOBOL has them: ASSIGN can have the name of an item, a
    /// record which is shorter leaves the rest of the area as it was, and
    /// WRITE without ADVANCING adds no line.
    pub has_gnucobol_files: bool,
    /// After CLOSE a declarative for a mode is still for the files which were
    /// opened in it. Otherwise only for those which are open, or should be.
    pub closed_files_have_modes: bool,
    /// A GLOBAL declarative for a file comes before one for a mode which is in
    /// a program further in. Otherwise the one further in comes first.
    pub finds_files_before_modes: bool,
    /// SORT leaves out files which it cannot open, with 16 in SORT-RETURN,
    /// which is only set by it. Otherwise it is an error, and the program can
    /// end a SORT itself with 16 in SORT-RETURN.
    pub sorts_without_files: bool,
    /// SORT-RETURN is the same in a program and those in it, as RETURN-CODE
    /// always is. Otherwise each has its own.
    pub shares_sort_return: bool,
    /// Programs can describe an EXTERNAL record with fewer bytes than the
    /// first one did. Otherwise all need the same number.
    pub externals_can_be_shorter: bool,
}

impl Rules {
    /// `None` if they are not known.
    pub fn of(rules: &cobaltite_rules::Rules) -> Option<Rules> {
        Some(match rules.run_like? {
            RunLike::Ibm => Rules {
                is_exact: false,
                ignores_division_by_zero: false,
                clears_data: false,
                max_digits: 18,
                integer: Repr::Native,
                return_code: (Repr::Binary, 4),
                length_digits: Some(9),
                has_binary_floats: false,
                shows_native_integers: false,
                only_moves_fill_groups: false,
                display_has_exceptions: false,
                names_have_case: false,
                inspects_by_phrase: false,
                accepts_numbers: false,
                has_gnucobol_files: false,
                closed_files_have_modes: false,
                finds_files_before_modes: false,
                sorts_without_files: false,
                shares_sort_return: true,
                externals_can_be_shorter: false,
            },
            RunLike::GnuCobol => Rules {
                is_exact: true,
                ignores_division_by_zero: true,
                clears_data: true,
                max_digits: 38,
                integer: Repr::Integer,
                return_code: (Repr::Integer, 9),
                length_digits: None,
                has_binary_floats: true,
                shows_native_integers: true,
                only_moves_fill_groups: true,
                display_has_exceptions: true,
                names_have_case: true,
                inspects_by_phrase: true,
                accepts_numbers: true,
                has_gnucobol_files: true,
                closed_files_have_modes: true,
                finds_files_before_modes: true,
                sorts_without_files: true,
                shares_sort_return: false,
                externals_can_be_shorter: true,
            },
        })
    }
}
