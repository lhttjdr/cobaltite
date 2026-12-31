//! What programs do when they are executed.

use toml_edit::Value;

use crate::file::choice;
use crate::unspecified::{registry, Decision, Notice, Policy, Refusal};

/// How an index and RETURN-CODE are kept. SORT-RETURN is the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ReturnCode {
    /// S9(4) BINARY, and an index as COMP-5.
    Binary4,
    /// S9(9) as a COMP-5, but displayed with the digits of its description, or
    /// more if needed. The same for indexes.
    Integer9,
    /// RETURN-CODE as with `Integer9`, but in 8 bytes with 18 digits: PIC S9(18) COMP of
    /// RTNCODE-SIZE"8" of Micro Focus (HRCDRHCDIR5S). Indexes are as with `Integer9`.
    Integer18,
}

/// Where the argument of NUMVAL-F and TEST-NUMVAL-F has its signs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum NumvalFSign {
    /// Before the number, and before its exponent, which can have none.
    Before,
    /// The same, but an exponent has to have one.
    BeforeAndInExponent,
    /// Also after a number without an exponent, as with NUMVAL, and as CR or DB.
    BeforeOrAfter,
}

/// What becomes of a start or length of reference modification which is no integer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum FractionalPosition {
    /// The run stops there: it has to be an integer.
    NotSupported,
    /// The same, but the manual tells nothing of one: a point which nothing settles (UAR024).
    NotTold,
    /// Cut where it is in fixed point, and rounded where it is in floating point.
    CutOrRounded,
    /// The same, but to which side one which ends in exactly .5 is rounded is not told (UAR023).
    CutOrNearest,
    /// Each operand and each quotient is cut before it is computed with, in floating point too.
    OperandsCut,
}

/// What UNSTRING takes apart, and where its pieces can go.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum UnstringItems {
    /// Items only, into items of USAGE DISPLAY which are not edited.
    Display,
    /// Also a function which gives characters, into the same.
    DisplayAndFunctions,
    /// Also such a function, into numbers of any USAGE but floating point and into edited items, as by MOVE.
    AnyUsage,
    /// Also a function or a literal, into the same and into floating point. Without DELIMITED BY a number takes as many
    /// characters as it has bytes.
    AnyUsageAndFloating,
}

impl UnstringItems {
    pub fn takes_functions(self) -> bool {
        self != UnstringItems::Display
    }

    pub fn takes_any_usage(self) -> bool {
        matches!(self, UnstringItems::AnyUsage | UnstringItems::AnyUsageAndFloating)
    }
}

/// What DECIMAL-POINT IS COMMA does to the arguments of NUMVAL, NUMVAL-C, NUMVAL-F and their tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum NumvalComma {
    /// The functions are refused with it.
    NotSupported,
    /// The comma and the point change places.
    Exchanged,
    /// The same, but NUMVAL, NUMVAL-C and NUMVAL-F pass over the points, and over each comma after the first.
    ExchangedAndPassedOver,
}

/// Which operands of STRING, UNSTRING, REVERSE, UPPER-CASE, LOWER-CASE and TRIM are errors of the check.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum StringOperands {
    NotChecked,
    /// A group as the target of STRING, a POINTER which is too small, DELIMITER IN and COUNT IN without DELIMITED BY, and a
    /// number as the argument of the functions.
    Checked,
    /// The same, but the target of STRING can be a group.
    GroupsAllowed,
    /// The same as that, and no reference modification of the target of STRING and of what UNSTRING takes apart.
    NoParts,
    /// The same as that, but any POINTER of UNSTRING.
    NoPartsAnyPointer,
    /// As [`StringOperands::NoParts`], but a reference modification of what UNSTRING takes apart is allowed, as in the standard of 2002
    /// (ISO/IEC FCD 1989:2001, pp. 542 and 551).
    NoPartsOfTarget,
}

/// Whether a number below zero whose digits are cut to zero keeps its minus sign, in an item with a sign of USAGE DISPLAY or COMP-3.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SignOfZero {
    /// Zero has no sign.
    Dropped,
    /// It keeps the sign by every statement. [MF] Whether it is negative for an edited item no page tells (UAR022).
    Kept,
    /// It keeps the sign by MOVE; for an arithmetic statement no page settles it (URR071). An edited item takes it as zero.
    KeptByMove,
}

/// Which digits an intermediate result has.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Precision {
    /// Those which the pictures give it, and at most 30.
    Limited,
    /// The same, but at most 31.
    Limited31,
    /// Those of OS/VS COBOL, at most 30: places by the largest value that each can have, and quotients
    /// with as many decimals as the statement needs (Appendix D of IBM VS COBOL for OS/VS, GC26-3857-3),
    /// see `os_vs` in cobaltite-ir.
    OsVs,
    /// All, and quotients 38 decimals.
    Exact,
    /// The first 40, wherever the decimal point is: decimal floating point.
    Forty,
}

/// What the environment variables with the name which a file is assigned to hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum VariableContents {
    /// `DD_` and the name, or else the name, has the path.
    Path,
    /// `DD_` and the name has the path, and the name the options of a dynamic allocation, PATH or DSN, as for
    /// IBM (pp. 143-145 of SC27-8713-03).
    Allocation,
    /// Each element of the name, between the separators of paths, is mapped by `dd_` or `DD_` and it, and for
    /// ASSIGN TO EXTERNAL and an element with $ before it by the element alone (ファイル名マッピング,
    /// BKFHFHNAMEU002 of Enterprise Developer 11.0; mgfile of Server Express 4.0 SP2, "Filename Mapping").
    MicroFocus,
    /// The name is as written, cut at the first space or X'00' (3021-3-602-50, pp. 124 and 129): no environment
    /// variable is read.
    NotUsed,
}

/// NOT before an operator in a combined relation condition (`run.abbreviated-not`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum AbbreviatedNot {
    /// NOT belongs to every operator, `>=`, `<=`, `<>` and `UNEQUAL TO` among them.
    BeforeAnyOperator,
    /// NOT belongs to `GREATER`, `>`, `LESS`, `<`, `EQUAL` and `=` alone; before others it is logical.
    BeforeSimpleOperators,
    /// NOT belongs to every operator but `<>` and `UNEQUAL TO`, before which it is logical (3021-3-605-60,
    /// pp. 455, 456 and 564, item 4).
    BeforeAnyButUnequal,
}

/// What tells the length of a record, in files where they have different ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum RecordHeader {
    /// Four bytes, with a length which includes them.
    CountsItself,
    /// Four bytes, with the length of the record alone.
    CountsRecord,
    /// Two or four bytes, after a header of 128 bytes for the file.
    MicroFocus,
}

/// What is in the record area after the record which READ gave, if it is shorter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum RestOfArea {
    /// Spaces.
    Spaces,
    /// What was there before.
    Kept,
    /// It is undefined, and a program must not use it. Where that can be told, using
    /// it is an error.
    Undefined,
}

/// How INTO of READ and RETURN moves the record of a file whose RECORD clause has VARYING.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum IntoWithVarying {
    /// As from any other file.
    Move,
    /// As a group is moved.
    Group,
    /// The same, but for lines the RECORD clause does not count: by the rules of MOVE.
    GroupExceptLines,
}

/// Which numbers of occurrences the item after DEPENDING ON can have where a group with the table is used.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum OccursCount {
    /// Those which OCCURS has, from its first number to its second. What one below them does is told nowhere: URR060.
    InRange,
    /// The same, and the manual says that any other ends the run.
    InRangeOrEnds,
    /// The same, and 0 where the first number is 1.
    ZeroForOne,
    /// Any up to the second number: the first is not looked at.
    UpToMaximum,
}

impl OccursCount {
    /// Whether a number below [`least`](Self::least) is the point URR060. A negative one never is, nor one above the second
    /// number: the table has no such occurrences.
    pub fn below_is_point(self) -> bool {
        matches!(self, OccursCount::InRange | OccursCount::ZeroForOne)
    }

    /// The least number of occurrences, where OCCURS has `min` before TO.
    pub fn least(self, min: u64) -> u64 {
        match self {
            OccursCount::InRange | OccursCount::InRangeOrEnds => min,
            OccursCount::ZeroForOne if min > 1 => min,
            OccursCount::ZeroForOne | OccursCount::UpToMaximum => 0,
        }
    }
}

/// What INITIALIZE of an item with OCCURS DEPENDING ON, or with one in it, sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum InitializeDepending {
    /// As many occurrences as a MOVE to the group: up to the number if that is outside the group, else all there can be.
    AsReceiver,
    /// All occurrences there can be, wherever their number is.
    All,
    /// The manual forbids DEPENDING in the description of the item and of those in it.
    Forbidden,
    /// It forbids a group with such a table in it, but not an occurrence of the table.
    ForbiddenForGroups,
}

/// Which records have different lengths.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum RecordLengths {
    /// Those which are described with different ones, except if RECORD CONTAINS
    /// has one number: then all have this length.
    AsDescribed,
    /// The same, but RECORD CONTAINS with one number only tells how long they
    /// can be, and is corrected if it is too small.
    OrLonger,
    /// As [`RecordLengths::AsDescribed`], but RECORD CONTAINS with one number does not make records
    /// which are described with different lengths have the same: RECMODE"OSVS" of Micro Focus.
    ByRecords,
    /// As [`RecordLengths::ByRecords`], but RECORD CONTAINS with a range makes the records of a file different
    /// even if they are described with the same length: RECMODE"RMCOBOL" of Micro Focus (HRCDRHCDIR5H).
    ByRecordsOrRange,
    /// Those with RECORD VARYING or RECORDING MODE V. In all others each has
    /// the length of the longest.
    Fixed,
    /// All, even if they are described with the same length, except those with RECORDING MODE F: the records of
    /// sequential files have their lengths with them. RECMODE"V" of Micro Focus (HRCDRHCDIR5H).
    Variable,
}

impl RunRules {
    /// Without ON SIZE ERROR, a size error leaves the targets as they are. Otherwise it ends the program;
    /// with [`DivisionByZero::Dividend`] only where cobaltite-ir lets it come to that. With
    /// [`DivisionByZero::Undefined`] the other size errors leave the targets, but a division by zero is refused
    /// when it happens, see [`RunRules::refuses_division_by_zero`].
    pub fn ignores_division_by_zero(&self) -> bool {
        matches!(self.division_by_zero, DivisionByZero::Ignored | DivisionByZero::Undefined)
    }

    /// A division by zero without ON SIZE ERROR is refused when it happens, as its result is undefined
    /// ([`DivisionByZero::Undefined`]).
    pub fn refuses_division_by_zero(&self) -> bool {
        self.division_by_zero == DivisionByZero::Undefined
    }

    /// See [`Pointers::GnuCobol`].
    pub fn has_gnucobol_pointers(&self) -> bool {
        self.pointers == Pointers::GnuCobol
    }

    /// SET ... UP BY and DOWN BY can be used for pointers.
    pub fn moves_pointers_up(&self) -> bool {
        self.pointers != Pointers::Ibm
    }

    /// The first byte of a pointer is the last one of the address.
    pub fn has_little_pointers(&self) -> bool {
        self.is_little_endian
    }

    /// See [`Reports::GnuCobol`].
    pub fn report_pages_are_lines(&self) -> bool {
        self.reports == Reports::GnuCobol
    }

    /// See [`Reports::Ibm`].
    pub fn sums_by_sources(&self) -> bool {
        self.reports == Reports::Ibm
    }

    /// See [`Reports::MicroFocus`].
    pub fn fills_report_pages(&self) -> bool {
        self.reports == Reports::MicroFocus
    }

    /// See [`ByValue::Integers`].
    pub fn passes_integers(&self) -> bool {
        self.by_value == ByValue::Integers
    }

    /// As GnuCOBOL has files.
    pub fn counts_records_alone(&self) -> bool {
        self.record_header == RecordHeader::CountsRecord
    }

    /// A record which is shorter leaves the rest of the area as it was.
    pub fn keeps_rest_of_area(&self) -> bool {
        self.rest_of_area == RestOfArea::Kept
    }

    /// Whether SORT and MERGE perform the USE procedure for a file of USING or GIVING, as they get its status and do not leave it out.
    pub fn sort_performs_use(&self) -> bool {
        self.sort_sets_status && !self.sorts_without_files
    }

    pub fn takes_longest_record(&self) -> bool {
        self.record_lengths == RecordLengths::OrLonger
    }

    /// See [`Remainder::StoredQuotient`].
    pub fn remainder_of_stored_quotient(&self) -> bool {
        self.remainder == Remainder::StoredQuotient
    }

    /// As GnuCOBOL computes.
    pub fn is_exact(&self) -> bool {
        self.precision == Precision::Exact
    }

    /// As IBM computes.
    pub fn is_limited(&self) -> bool {
        self.most_digits().is_some()
    }

    /// Whether an intermediate result with more digits than [there can be](Self::most_digits) loses the first ones, as the
    /// mainframe has it. [MF] ARITHMETIC"VSC2" and the like do not: no page of Micro Focus tells that (HRLHLPDF603S005),
    /// and it is a size error.
    pub fn cuts_digits(&self) -> bool {
        self.is_limited() && self.surroundings != Surroundings::MicroFocus
    }

    /// Those which an intermediate result can have, if it [is limited](Self::is_limited).
    pub fn most_digits(&self) -> Option<u32> {
        match self.precision {
            Precision::Limited | Precision::OsVs => Some(30),
            Precision::Limited31 => Some(31),
            Precision::Exact | Precision::Forty => None,
        }
    }
}

/// What data without a VALUE has in it when a program starts. EXTERNAL records
/// are LOW-VALUES in any case.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum FirstValue {
    LowValues,
    /// What INITIALIZE puts there, and 1 in the indexes of tables. A VALUE in
    /// an EXTERNAL record is not used.
    Initialized,
    /// Spaces, also in numbers of any USAGE and in indexes. A VALUE in an
    /// EXTERNAL record is not used.
    Spaces,
    /// The same with this byte, as it is, whatever the character set: a number from 0 to 254 for the rule, as
    /// DEFAULTBYTE of Micro Focus has it (HRCDRHCDIR2L).
    Byte(u8),
}

impl FirstValue {
    /// The byte which is in each byte of data without a VALUE, `None` if that is not the same everywhere, and
    /// `local` gives a space in the character set of the data.
    pub fn byte(self, local: impl Fn(u8) -> u8) -> Option<u8> {
        match self {
            FirstValue::LowValues => Some(0),
            FirstValue::Spaces => Some(local(b' ')),
            FirstValue::Byte(b) => Some(b),
            FirstValue::Initialized => None,
        }
    }
}

/// The quotient with which DIVIDE computes the REMAINDER.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Remainder {
    /// With all digits before the point, and its sign.
    WholeQuotient,
    /// As its item has it: its digits, its decimals, and its sign or none, also where it is edited or ROUNDED.
    StoredQuotient,
    /// [IBM] As [`Remainder::WholeQuotient`]; ROUNDED or edited it is in an intermediate field (Language Reference of Enterprise COBOL 6.4,
    /// p. 338).
    IntermediateField,
    /// [MF] REMAINDER"2": as [`Remainder::WholeQuotient`], but no page tells whether it has the digits which an item with P has not
    /// (HRCDRHCDIR96).
    SignedQuotient,
}

/// What a division by zero does in a statement without ON SIZE ERROR.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum DivisionByZero {
    /// It ends the program.
    Error,
    /// The targets are left as they are.
    Ignored,
    /// CHECKDIV"ACOS" of Micro Focus (HRCDRHCDIR1U): the quotient and the remainder of DIVIDE get the dividend.
    /// What another division by zero gives is not told, see cobaltite-ir.
    Dividend,
    /// The result is undefined: CHECKDIV, CHECKDIV"ANSI", CHECKDIV"ISO2002" and NOCHECKDIV of Micro Focus
    /// (Z6vC1BSsRIsd7rmAXRBZ4A of Visual COBOL 12.0, HRCDRHCDIR1U). Such a division is refused when it happens;
    /// the other size errors leave the targets as they are, as with `Ignored`.
    Undefined,
}

/// What a target of ADD, SUBTRACT, MULTIPLY, DIVIDE or COMPUTE without ON SIZE ERROR gets after a
/// size error, for one kind of target (`run.size-error-decimal`, `-binary`, `-bytes`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SizeErrors {
    /// The digits which fit, or the bytes of one which holds its bytes.
    Cut,
    /// Its value is undefined, so that the program ends with an error instead.
    Undefined,
    /// [MF] HOSTARITHMETIC (HRCDRHCDIR8C): as `Cut` where there is no floating point, no `**` and no
    /// intrinsic function, and nothing has more than 31 digits; otherwise as `Undefined`.
    HostArithmetic,
    /// [RM] A binary target keeps the whole result while it fits its bytes, as COMPUTE without the SIZE
    /// ERROR phrase stores 32767 into `PIC S9(4) BINARY(2)` (RM/COBOL LRM pp. 19-20); beyond the bytes its
    /// value is undefined (LRM p. 202). Only for `size-error-binary`.
    Bytes,
    /// [MF] Net Express 3.0 to 4.0: a NOTRUNC binary item keeps the bytes which fit, as their truncation table gives
    /// 7 for NOTRUNC "ADD 250" to PIC 99 COMP 13 (e_tGrNvvqQi1SuyfwFUsHw); COMP-5 and COMP-X, of which no page of
    /// those versions says it, are as `Undefined`. Only for `size-error-bytes`.
    NotruncCut,
}

/// What becomes of a PERFORM which was left by a GO TO, or is executed again within itself (`run.performs-left`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PerformsLeft {
    /// The same PERFORM executed again ends it and all since then.
    End,
    /// It stays active, and each execution of PERFORM TIMES has a count of its own.
    Stay,
    /// It stays active, and a PERFORM TIMES has one count for all of its executions (measured with cobc 3.2).
    StayWithOneCount,
    /// As `StayWithOneCount`, and the end of the range of any active PERFORM comes back, not only that of the innermost
    /// one: the last of those which end there does, and all which were executed after it are ended (measured with
    /// cobc 3.2 -std=ibm and -std=mvs).
    AnyEndComesBack,
}

impl PerformsLeft {
    pub fn stays(self) -> bool {
        self != PerformsLeft::End
    }
}

/// What an arithmetic statement with NOT ON SIZE ERROR but without ON SIZE ERROR does on a size
/// error (`run.not-on-size-error-alone`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum NotAlone {
    /// The targets keep their values, as with ON SIZE ERROR (measured with cobc 3.2).
    Keep,
    /// As without any phrase: `size-error-decimal`, `-binary` and `-bytes` say what the targets get, and
    /// the NOT ON SIZE ERROR phrase is skipped ("If the ON SIZE ERROR phrase is not specified").
    NoPhrase,
}

/// What a DISPLAY number whose characters are not digits is, where it is read as a number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum InvalidZoned {
    /// The program ends with an error.
    Error,
    /// The program ends with run-time error 163, as intermediate code of Micro Focus does by default.
    Error163,
    /// Each digit is the last four bits of its character, also 10 to 15, and there is no error.
    LowFourBits,
}

/// How a MOVE from a numeric item of USAGE DISPLAY to another one goes (`run.zoned-moves`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ZonedMoves {
    /// The number which `run.invalid-zoned` reads is moved.
    ByValue,
    /// The characters are moved, aligned by the point, as cobc 3.2 does with all values of `-std`: see
    /// `Number::moved_by_characters` of cobaltite-runtime. To other targets the number is moved where the
    /// characters are digits; where they are not, binary targets get the number of `run.invalid-zoned`, and
    /// the others, whose bytes cobc makes by rules which were not found out, are refused.
    ByCharacters,
}

/// How DISPLAY shows numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Shown {
    /// With a decimal point, and a sign in front if the item can have one; after
    /// it only for SIGN TRAILING SEPARATE.
    Readable,
    /// Only digits and a sign, which is in front except for zoned items with
    /// the sign at the end. COMP has as many digits as fit in its bytes.
    DigitsAndSign,
    /// Only digits, where one tells the sign as on the mainframe: `12K` is -122.
    /// Positive numbers have it only if they are zoned: `12B`.
    AsStored,
    /// Only digits, after a sign for those which can have one. With SIGN TRAILING
    /// SEPARATE it is at the end. COMP has the digits of its picture.
    SignInFront,
    /// Only digits, and a sign for items which can have one: in front for binary and packed ones, and at
    /// the end for zoned ones, unless they have SIGN LEADING. COMP has the digits of
    /// its picture, and COMP-5 and COMP-X one more. COMP-1 and COMP-2 have an exponent. That it is in front for COMP-3 rests on
    /// printed runs (docs/evidence/micro-focus.md); COMP-2 with COMP2"DECIMAL" and a sign, and COMP-X with a sign, are refused.
    MicroFocus,
    /// The same, with the sign of the dialects of the IBM mainframe and DISPSIGN"COMPAT" (GUID-D16C5A95): in the last digit,
    /// as with `AsStored`, or in the first with SIGN LEADING; one which is separate stays where it is.
    MicroFocusCompat,
    /// The same with DISPSIGN"SEP": a sign of its own in front.
    MicroFocusSep,
    /// As `MicroFocus`, but COMP-3 with a sign as with `MicroFocusCompat`, which is the point UDT078: with a directive of the IBM
    /// mainframe without a dialect, and with such a dialect before 3.0 (KB 2315, HRLHLHPDF80D).
    MicroFocusComp3Compat,
    /// The same, and an included sign of USAGE DISPLAY is shown as it is stored: with a dialect of the IBM mainframe at 3.0 (release
    /// notes of Visual COBOL 3.0, 2879364).
    MicroFocusAsStored,
}

impl Shown {
    /// By the rules of Micro Focus, whatever is done with the sign.
    pub fn follows_micro_focus(self) -> bool {
        matches!(self, Shown::MicroFocus | Shown::MicroFocusCompat | Shown::MicroFocusSep | Shown::MicroFocusComp3Compat | Shown::MicroFocusAsStored)
    }

    /// [MF] COMP-3 with a sign is shown as with DISPSIGN"COMPAT", where UDT078 is accepted.
    pub fn has_comp_3_as_compat(self) -> bool {
        matches!(self, Shown::MicroFocusComp3Compat | Shown::MicroFocusAsStored)
    }
}

/// Which classes, methods, INVOKE and object references a compiler has.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Objects {
    /// None.
    None,
    /// As IBM has them for Java: classes written in COBOL, with java.lang.Object at the root of
    /// each hierarchy, and methods found by their names and the types of their parameters.
    Java,
    /// As Micro Focus has them in native code: classes named by CLASS-CONTROL, methods found by
    /// their names alone, with parameters as CALL has them, and Base and Behavior of its class
    /// library as "OO Programming with Object COBOL" of Server Express 2.0 tells them.
    MicroFocus,
}

/// Which programs can be called again before they came back. Each such call has its own
/// LOCAL-STORAGE and parameters, while WORKING-STORAGE is shared.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Recursion {
    /// None: the compiler does not have RECURSIVE.
    None,
    /// Those with RECURSIVE, and methods.
    Recursive,
    /// Also those with a LOCAL-STORAGE SECTION, and those in a recursive one (HRLHLHPDFX02).
    /// But only one with a LOCAL-STORAGE SECTION is told to be called again (HRLHLHPDF306),
    /// and so a RECURSIVE program without it, and not in such a one, is refused.
    MicroFocus,
}

/// What programs can do with pointers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Pointers {
    /// They can only be set and be equal, INITIALIZE leaves those in groups out, and
    /// ALLOCATE is for items of the LINKAGE SECTION.
    Ibm,
    /// They can be moved, go up and down, have an order, and are shown in hexadecimal
    /// digits. INITIALIZE makes them NULL. ALLOCATE is for BASED items.
    GnuCobol,
    /// As for IBM, but they go up and down within a record (HRLHLHPDFC03), and INITIALIZE
    /// makes them NULL (HRLHLHPDF90B: from the level MF15 on, with the directive INITPTR).
    MicroFocus,
}

/// What CALL does with BY VALUE and RETURNING.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ByValue {
    /// Arguments need to be described as the parameters, and RETURNING is in both programs.
    AsDescribed,
    /// BY VALUE passes numbers as integers without their decimal point, RETURNING gives the
    /// RETURN-CODE of the program, and numeric literals can be passed in any way.
    Integers,
    /// As Micro Focus has it (HRLHLHPDF804): numbers are passed BY VALUE as COMP-5 of the
    /// size of the system area, which is that of an address, binary items as COMP-5 items,
    /// and others as described. Without RETURNING in its header a program gives back what
    /// is in the system area, its RETURN-CODE or what GIVING of GOBACK or EXIT PROGRAM
    /// names.
    SystemArea,
    /// As RM/COBOL has it: there is no BY VALUE, and GIVING (or RETURNING) of CALL and of the
    /// header is one more argument BY REFERENCE, after those of USING. Either program can leave
    /// it out: without it in the CALL the program which is called cannot use its item, and
    /// without it in the header the item of the CALL is not changed (Language Reference Manual
    /// of RM/COBOL 12, pp. 190-191, 283).
    GivingByReference,
}

/// What ACCEPT and DISPLAY do on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Screens {
    /// They are refused.
    None,
    /// As Micro Focus has them, by its manual.
    MicroFocus,
    /// As cobc 3.2 has them, as measured with `tools/screens`.
    GnuCobol,
    /// Refused as with `None`, and so are DISPLAY without UPON and DISPLAY UPON CONSOLE, which are on
    /// the screen too: cobc 3.2 with -std=acu (`console-is-crt: yes` in its acu-strict.conf).
    ConsoleIsCrt,
}

/// How CALL and CANCEL find programs by their names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ProgramNames {
    /// Names are the same in upper and in lower case.
    AnyCase,
    /// Names are the same only if their case is.
    SameCase,
    /// The PGMNAME options of IBM, from "PGMNAME" in its Programming Guide of 6.4. The name of a
    /// program which is not in another one becomes the name of its module: in upper case, cut
    /// after 8 characters, with 0 for a hyphen, and a letter for a first character which is
    /// none. Others are only in upper case. A dynamic call and a CANCEL find a program which is
    /// not in another one by such a name of 8 characters, whatever the option.
    IbmCompat,
    /// The same, but the name of a module is not cut.
    IbmLongUpper,
    /// Names are as they are written.
    IbmLongMixed,
    /// Names are the same in upper and in lower case, as with `AnyCase`, but in lower case: FOLD-CALL-NAME"LOWER"
    /// of Micro Focus, for the names of CALL, CANCEL, ENTRY, CHAIN and PROGRAM-ID (HRCDRHCDIR3F). So a program
    /// with `AnyCase` does not find one with it.
    LowerCase,
    /// CASE of Micro Focus: the names of programs which are not in others, and of ENTRY, are the same only if their case is (HRCDRHCDIR1R),
    /// while those of contained programs are "handled in a case-insensitive manner" (HRLHLHPDFX02 of Enterprise Developer 2.1).
    OuterCase,
    /// CASE with FOLD-CALL-NAME"UPPER": as `AnyCase`, but the directive does not affect the name in SET ... TO ENTRY, which
    /// CASE leaves as it is written (HRCDRHCDIR3F of Visual COBOL 11.0).
    UpperCaseButSet,
    /// CASE with FOLD-CALL-NAME"LOWER": the same with `LowerCase`.
    LowerCaseButSet,
}

/// How the name of a SET ... TO ENTRY is compared with those of programs and entry points, see [`ProgramNames::pointed`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pointed {
    pub name: String,
    /// The name of a program or an ENTRY of a file with [`ProgramNames::LowerCase`] is put in capitals before it is compared.
    pub folds_program: bool,
}

impl Pointed {
    /// Whether it is the name `stored`, which [`ProgramNames::defined`] gave by the rules `names`.
    pub fn is(&self, stored: &str, names: ProgramNames) -> bool {
        match self.folds_program && names == ProgramNames::LowerCase {
            true => stored.to_ascii_uppercase() == self.name,
            false => stored == self.name,
        }
    }
}

impl ProgramNames {
    /// Whether names with different cases can be the same.
    pub fn has_case(self) -> bool {
        matches!(self, ProgramNames::SameCase | ProgramNames::IbmLongMixed | ProgramNames::OuterCase)
    }

    /// The value of the rule `run.program-names`, as TOML has it.
    pub(crate) fn value(self) -> &'static str {
        match self {
            ProgramNames::AnyCase => "\"any-case\"",
            ProgramNames::SameCase => "\"same-case\"",
            ProgramNames::IbmCompat => "\"ibm-compat\"",
            ProgramNames::IbmLongUpper => "\"ibm-long-upper\"",
            ProgramNames::IbmLongMixed => "\"ibm-long-mixed\"",
            ProgramNames::LowerCase => "\"lower-case\"",
            ProgramNames::OuterCase => "\"same-case-outside\"",
            ProgramNames::UpperCaseButSet => "\"upper-case-but-set\"",
            ProgramNames::LowerCaseButSet => "\"lower-case-but-set\"",
        }
    }

    /// The names with FOLD-CALL-NAME of Micro Focus, `to_lower` or in capitals: a rule which has no value for it stays.
    pub(crate) fn folded(self, to_lower: bool) -> ProgramNames {
        match (self, to_lower) {
            (ProgramNames::AnyCase, true) => ProgramNames::LowerCase,
            // Of a rule file: it counts as CASE.
            (ProgramNames::OuterCase | ProgramNames::SameCase, true) => ProgramNames::LowerCaseButSet,
            (ProgramNames::OuterCase | ProgramNames::SameCase, false) => ProgramNames::UpperCaseButSet,
            (names, _) => names,
        }
    }

    /// The name by which a program is found. `is_outer`: it is not in another program.
    pub fn defined(self, name: &str, is_outer: bool) -> String {
        match self {
            ProgramNames::SameCase | ProgramNames::IbmLongMixed => name.to_string(),
            ProgramNames::OuterCase if is_outer => name.to_string(),
            ProgramNames::IbmCompat if is_outer => module_name(name, true),
            ProgramNames::IbmLongUpper if is_outer => module_name(name, false),
            ProgramNames::AnyCase | ProgramNames::IbmCompat | ProgramNames::IbmLongUpper | ProgramNames::OuterCase | ProgramNames::UpperCaseButSet => {
                name.to_ascii_uppercase()
            }
            ProgramNames::LowerCase | ProgramNames::LowerCaseButSet => name.to_ascii_lowercase(),
        }
    }

    /// The name of a program which a name in a program with these rules stands for, as
    /// [`defined`](Self::defined) gives it: of a program in another one, if not `is_outer`.
    /// `is_dynamic`: by a CALL which loads the program, or by CANCEL.
    pub fn referenced(self, name: &str, is_outer: bool, is_dynamic: bool) -> String {
        match self {
            ProgramNames::IbmCompat | ProgramNames::IbmLongUpper | ProgramNames::IbmLongMixed if is_outer && is_dynamic => module_name(name, true),
            _ => self.defined(name, is_outer),
        }
    }

    /// The same for the name in a SET ... TO ENTRY, which FOLD-CALL-NAME does not affect (HRCDRHCDIR3F of Visual COBOL 11.0): the
    /// name is that of a program if one of these is. Of a contained program the case never counts. With `LowerCase` there are two for
    /// a program which is not in another one, as no page tells what NOCASE does beside the directive: the name as it is written
    /// against the folded one of the program, and both in capitals.
    pub fn pointed(self, name: &str, is_outer: bool, is_dynamic: bool) -> Vec<Pointed> {
        let one = |name: String| Pointed { name, folds_program: false };
        match self {
            ProgramNames::UpperCaseButSet | ProgramNames::LowerCaseButSet if is_outer => vec![one(name.to_string())],
            ProgramNames::LowerCase if is_outer => vec![one(name.to_string()), Pointed { name: name.to_ascii_uppercase(), folds_program: true }],
            _ => vec![one(self.referenced(name, is_outer, is_dynamic))],
        }
    }
}

/// The name of a module of IBM.
fn module_name(name: &str, is_cut: bool) -> String {
    let mut out: Vec<char> = name.chars().map(|c| c.to_ascii_uppercase()).take(if is_cut { 8 } else { usize::MAX }).collect();
    out.iter_mut().filter(|c| **c == '-').for_each(|c| *c = '0');
    if let Some(first) = out.first_mut().filter(|c| !c.is_ascii_alphabetic() && **c != '_') {
        *first = match first.to_digit(10) {
            Some(d @ 1..=9) => char::from(b'A' + d as u8 - 1),
            _ => 'J',
        };
    }
    out.into_iter().collect()
}

/// How reports are printed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Reports {
    /// By the COBOL 85 standard, with a form feed before each page but the first.
    Cobol85,
    /// As cobc prints them: the pages are only empty lines, with one line less than PAGE
    /// LIMIT has, and the place of each line is found by itself.
    GnuCobol,
    /// The lines are where COBOL 85 has them, but a page is filled with empty lines up to
    /// PAGE LIMIT in place of a form feed, and nothing comes before the first one.
    MicroFocus,
    /// Printed as with COBOL 85, but an item after SUM without UPON which is the SOURCE of a DETAIL is only added for the DETAILs
    /// which have it, and GENERATE of a report adds as if there were one for each DETAIL (COBOL Report Writer Precompiler
    /// Programmer's Manual, SC26-4301-03, pp. 182, 183 and 214, with its option OSVS, which is the default).
    Ibm,
}

/// What SAME AREA does. Files in it are never open at the same time, by the standard.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SameArea {
    /// Nothing.
    NoEffect,
    /// The same as SAME RECORD AREA for indexed and relative files, and nothing for others.
    RecordAreaIfKeyed,
    /// The files share all their storage, whatever their organization. Of it a program sees
    /// the record area, and so it is the same as SAME RECORD AREA.
    Storage,
}

/// What ADVANCING with a name for a channel of the printer does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum AdvancingNames {
    /// To the channel which the name says, or with CSP nowhere. IBM has only C01 here, for
    /// the next page; what the others do depends on the printer.
    ByName,
    /// To the next page, whatever the name is.
    Page,
    /// As AFTER ADVANCING 1 LINE, whatever BEFORE or AFTER the statement has. Micro Focus
    /// has this for C01 to C12, S01 to S05 and CSP on DOS, Windows and OS/2 (the
    /// Programmer's Guide of Object COBOL 4.1, prdevc.htm).
    AsAfterOne,
}

/// What OPEN I-O and EXTEND do with a file which is neither OPTIONAL nor NOT OPTIONAL and
/// is not there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum MissingForUpdate {
    /// It is an error, as for one which is NOT OPTIONAL.
    Error,
    /// It is taken as OPTIONAL: it is made, with the status 05.
    Created,
}

/// How programs get at the command line and at environment variables.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Surroundings {
    /// Not by ACCEPT and DISPLAY.
    None,
    /// Also with ACCEPT FROM ENVIRONMENT and SET ENVIRONMENT. Spaces at the end are not
    /// part of what a variable is set to.
    GnuCobol,
    /// Only by the names of devices, such as ARGUMENT-VALUE. Spaces at the end are part of
    /// what a variable is set to.
    MicroFocus,
}

/// Rules which few programs depend on, or only some of their statements, and which the rules of a
/// dialect leave without a value because they do not apply to it or because its manual tells a
/// behaviour which no value of the rule has (rules/RM-run.toml): not behaviour which no manual
/// settles, so not points of the registry (docs/unspecified-behaviour.md, "What is not in the
/// registry"). `cobaltite-ir` refuses what depends on one of them where it is not known (`needs`), and
/// so the values here are never used for them. Where a rule is without a value because no manual
/// settles it, [`POINTS`] has its point, and the resolver decides.
const SELDOM_NEEDED: Run = Run {
    shown: Some(Shown::MicroFocus),
    has_lilian_dates: Some(false),
    quote_is_apostrophe: Some(false),
    shows_native_integers: Some(false),
    display_has_exceptions: Some(false),
    markup_is_gnucobol: Some(false),
    all_suppressed_is_null: Some(false),
    screens: Some(Screens::None),
    by_value: Some(ByValue::AsDescribed),
    pointers: Some(Pointers::Ibm),
    surroundings: Some(Surroundings::None),
    external_files_have_case: Some(false),
    // An abbreviated condition with NOT before >= or <=.
    negates_relations: Some(AbbreviatedNot::BeforeAnyOperator),
    // Asked for by a record with a literal after AS or BY.
    external_records_have_case: Some(false),
    same_area: Some(SameArea::NoEffect),
    advancing_names: Some(AdvancingNames::ByName),
    reports: Some(Reports::Cobol85),
    objects: Some(Objects::None),
    recursion: Some(Recursion::None),
    lines_of_micro_focus: Some(false),
    // WRITE with ADVANCING, and LINAGE.
    writes_without_line: Some(false),
    pages_have_whole_lines: Some(false),
    // For rules which do not have it: the run refuses what depends on it when it gets there, as a
    // message can be sent to any object.
    dbcs_environment: Some(None),
    // Those which RM/COBOL does not have or tells no value of (rules/RM-run.toml), each refused where
    // cobaltite-ir asks for it (`needs`). run.arithmetic and run.program-names, which its manuals leave
    // open, are points of the registry (URR041, URR042).
    // Rules which are points of the registry for some scopes (URR041, URR042): where
    // a point is looked up, the resolver sets the rule; for a rule file without a point for them (a
    // syntax of the user), they are refused only where needed, as before (ledger T0375 removes this).
    closed_files_have_modes: Some(false),
    finds_files_before_modes: Some(false),
    precision: Some(Precision::Limited),
    program_names: Some(ProgramNames::AnyCase),
    // For rule files which do not have it: asked for only by a program in another one.
    finds_like_gnucobol: Some(false),
    // COMP-5 items, and BINARY, COMP and COMP-4.
    wraps_binaries: Some(false),
    has_big_endian_binaries: Some(true),
    // STOP with a literal.
    shows_stop_text: Some(true),
    // COMP-1 and COMP-2 in floating point, of which RM/COBOL has none.
    has_binary_floats: Some(true),
    rounds_moved_floats: Some(false),
    // STRING and UNSTRING which change what their own operands depend on.
    evaluates_string_once: Some(true),
    // For rule files which do not have it: asked for only where a level 66 of several items or of a group is moved.
    renames_move_as_groups: Some(true),
    // Intrinsic functions, of which RM/COBOL has none (run.integer-dates is above).
    numbers_by_collation: Some(false),
    numval_f_sign: Some(NumvalFSign::Before),
    // USE FOR DEBUGGING.
    debugs_by_cause: Some(false),
    debugs_all: Some(false),
    // Files: all of them where one of these is not known (`files.rs` of cobaltite-ir).
    assigns_to_items: Some(true),
    record_header: Some(RecordHeader::CountsRecord),
    rest_of_area: Some(RestOfArea::Undefined),
    has_gnucobol_statuses: Some(false),
    record_lengths: Some(RecordLengths::AsDescribed),
    into_with_varying: Some(IntoWithVarying::Group),
    // The number of occurrences of a table with OCCURS DEPENDING ON.
    occurs_count: Some(OccursCount::InRange),
    // INITIALIZE of an item with OCCURS DEPENDING ON.
    initialize_depending: Some(InitializeDepending::AsReceiver),
    // Only Micro Focus has the directives.
    cuts_directive_records: Some(false),
    // SORT of a table.
    sorts_tables_by_collation: Some(false),
    // SORT-RETURN, which RM/COBOL does not have (LRM p. 410).
    shares_sort_return: Some(false),
    // ACCEPT from the console and SYSIN, which RM/COBOL ends the run at the end of (UG p. 44).
    accepts_numbers: Some(true),
    ..Run::NONE
};

/// The points of the registry of behaviour no manual settles (`unspecified/run.toml`) for run-time
/// rules which the rules of a dialect leave without a value as its manuals do not settle them: the
/// scope of the dialect ([`crate::Rules::scope`]), the key, and the code. [`Run::for_programs`] asks
/// the resolver for each such rule. While a point is refused, its rule has the first of the values of
/// the point, which is read only where every value does the same, as `exact_without_rule` of
/// cobaltite-ir reads `run.arithmetic` (`needs` refuses the rest).
pub const POINTS: &[(&str, &str, &str)] = &[
    // MF-run.toml: the manuals checked do not tell it (PROBE29 of the probes).
    ("MF", "run.sort.sort-return", "URR020"),
    // GC+ACU and GC+RM: the probe could not measure it with -std=acu and -std=rm (tests/files.rs of
    // cobaltite-rules, other_standards_of_cobc).
    ("GC", "run.accept", "URR040"),
    // RM-run.toml: how many decimals a quotient keeps is not told (LRM pp. 200-205, 292; UG p. 448), nor
    // whether the case of a name counts for CALL (UG p. 240; LRM p. 21).
    ("RM", "run.arithmetic", "URR041"),
    ("RM", "run.program-names", "URR042"),
    // HITACHI-run.toml: no page tells what DISPLAY shows of a number, also of one without a sign (3021-3-602-50, p. 674;
    // 3021-3-605-60, p. 107; ISO/IEC FCD 1989:2001, p. 442).
    ("HI", "run.display-numbers", "URR070"),
];

/// Why a rule which the rules of a dialect leave without a value has none, for the message: its manual tells the behaviour, or
/// there is something to tell of what it leaves open, but no value has it. The scope of the dialect, the key and the reason.
/// cobaltite-ir puts it behind its refusal, before what a point of the registry adds.
pub const NOT_YET: &[(&str, &str, &str)] = &[
    ("HI", "run.arithmetic", "3021-3-602-50, pp. 87 to 89, tells the digits of intermediate results, which are not done yet: only +, - and * with at most 30 digits are"),
    ("HI", "run.binary-byte-order", "on Linux and Windows BINARY, COMP and COMP-4 have the lowest byte first, 3021-3-602-50, p. 824, which is not done yet; for a program compiled with -BigEndian,Bin give run.binary-byte-order = \"big-endian\" in a rule file"),
    ("HI", "run.comp-5", "COMP-5 has the form of COMP, 3021-3-605-60, p. 322, which is not done yet"),
    ("HI", "run.program-names", CALLS_OF_HITACHI),
    ("HI", "run.finding-programs", CALLS_OF_HITACHI),
    ("HI", "run.by-value", CALLS_OF_HITACHI),
    ("HI", "run.accept", "3021-3-602-50, pp. 219 and 220, which is not done yet"),
    ("HI", "run.floating-point", "3021-3-605-60, chapter 6, which is not done yet"),
    ("HI", "run.recursion", "3021-3-602-50, p. 364, which is not done yet"),
    ("HI", "run.stop-with-text", "3021-3-602-50, p. 225: the message KCCC2003R-I and the literal go to the standard error output, and the run waits for an input, which is not done yet; write DISPLAY, or STOP RUN"),
    ("HI", "run.pointers", NOT_DONE),
    ("HI", "run.objects", NOT_DONE),
    ("HI", "run.debug-item", NOT_DONE),
    ("HI", "run.debug-subjects", NOT_DONE),
    ("HI", "run.sort.sort-return", NOT_DONE),
    ("HI", "run.reports", NOT_DONE),
    ("HI", "run.files.external-names", OUTSIDE_NAMES),
    ("HI", "run.external-record-names", OUTSIDE_NAMES),
    ("HI", "run.files.line-sequential", "text files, 3021-3-602-50, pp. 145 and 146, which are not done yet"),
    ("HI", "run.files.length-of-record", "the records of this file have different lengths: such a file has a header of 128 bytes, and 4 bytes with the length before each record, 3021-3-602-50, p. 204, and no page tells where the values stand in the header, nor whether the length counts its own 4 bytes; describe records of one length"),
    ("HI", "run.files.write-without-advancing", LINES_OF_HITACHI),
    ("HI", "run.files.lines-of-page", LINES_OF_HITACHI),
];

const CALLS_OF_HITACHI: &str = "calls of Hitachi programs are not done yet";
const NOT_DONE: &str = "not done yet";
const OUTSIDE_NAMES: &str = "whether small letters count in the outside name is not looked up yet";
const LINES_OF_HITACHI: &str = "lines for a printer end with X'0D', 3021-3-602-50, p. 137, which is not done yet; without ADVANCING, POSITIONING, LINAGE and REPORT the records are written one after another";

/// The reason in [`NOT_YET`] why the rule `key` has no value in the rules of `scope`.
pub fn not_yet(scope: &str, key: &str) -> Option<&'static str> {
    NOT_YET.iter().find(|(s, k, _)| *s == scope && *k == key).map(|(_, _, why)| *why)
}

/// The code of the point of the rule `key` without a value in the rules of `scope`.
pub fn point_of(scope: &str, key: &str) -> Option<&'static str> {
    POINTS.iter().find(|(s, k, _)| *s == scope && *k == key).map(|(_, _, code)| *code)
}

/// The rules for files which every file depends on: where one is not known, cobaltite-ir refuses
/// each file (see [`SELDOM_NEEDED`]).
pub const FILE_RULES: [&str; 5] = ["run.files.assigned-name", "run.files.length-of-record", "run.files.rest-of-area", "run.files.status", "run.files.record-contains"];

/// The run-time rules for executing programs, with what the resolver decided for those without a
/// value (docs/unspecified-behaviour.md, "Run-time rules without a value").
#[derive(Clone, Debug)]
pub struct Decided {
    pub rules: RunRules,
    /// The keys of the rules which are still not known, in the order of [`Run::complete`]: programs
    /// which depend on one of these are refused (`needs` of cobaltite-ir).
    pub unknown: Vec<&'static str>,
    /// Of those, the ones whose point the resolver refused, with its refusal, which says how the user
    /// can accept it.
    pub refused: Vec<(&'static str, Refusal)>,
    /// The points of rules without a value which the policy accepted, each with its warning.
    pub notices: Vec<Notice>,
}

impl Decided {
    /// The refusal of the point of `key`, if it is one of [`Decided::refused`].
    pub fn refusal(&self, key: &str) -> Option<&Refusal> {
        self.refused.iter().find(|(k, _)| *k == key).map(|(_, r)| r)
    }
}

/// A value of a point as a rule file would have it: `true`, `false` and numbers as such, else a text.
fn value_of(text: &str) -> Value {
    match (text, text.parse::<i64>()) {
        ("true", _) => Value::from(true),
        ("false", _) => Value::from(false),
        (_, Ok(n)) => Value::from(n),
        _ => Value::from(text),
    }
}

impl Run {
    /// Whether the report-name qualifies a report group and a sum counter: not for cobc 3.2 (measured), which tells that
    /// `D1 IN R1` is not defined.
    pub fn report_names_qualify(&self) -> bool {
        self.reports != Some(Reports::GnuCobol)
    }

    /// Whether the group of a sum counter qualifies it: not for IBM, whose Report Writer takes only the report-name (SC26-4301-03,
    /// p. 312, RW-128-S).
    pub fn groups_qualify_sum_counters(&self) -> bool {
        self.reports != Some(Reports::Ibm)
    }

    /// Whether a name after SUM or UPON which several reports have is that of the report in which the clause is (HRLHLHRWRI10;
    /// SC26-4301-03, p. 168). For cobc 3.2 it is ambiguous (measured).
    pub fn sums_name_own_report(&self) -> bool {
        self.reports != Some(Reports::GnuCobol)
    }

    /// The same after SOURCE (HRLHLHRWRI0Z). IBM takes there what MOVE takes (SC26-4301-03, p. 158).
    pub fn sources_name_own_report(&self) -> bool {
        self.reports != Some(Reports::Ibm)
    }

    /// Enough to execute programs, for the rules of `scope` and with `policy` for the rules which no
    /// manual settles ([`POINTS`]). The result has the keys of those which are still not known:
    /// programs which depend on these have to be refused. The error has the keys which are a reason
    /// to execute no program at all, if any of those is not known: those which are neither a point for
    /// the scope nor in `SELDOM_NEEDED`. A rule of `SELDOM_NEEDED` is refused only where a program
    /// depends on it, so it is not in the error of programs which are refused as a whole.
    pub fn for_programs(&self, scope: Option<&str>, policy: &Policy) -> Result<Decided, Vec<&'static str>> {
        let missing = self.complete().err().unwrap_or_default();
        let mut run = self.or(&SELDOM_NEEDED);
        let (mut unknown, mut refused, mut notices) = (Vec::new(), Vec::new(), Vec::new());
        let mut needed = Vec::new();
        for &key in &missing {
            let Some(code) = scope.and_then(|s| point_of(s, key)) else {
                if SELDOM_NEEDED.has(key) {
                    unknown.push(key);
                } else {
                    needed.push(key);
                }
                continue;
            };
            let all = registry();
            // The tests of the registry hold that each code of POINTS is there, with values which the
            // rule reads.
            let point = all.point(code).unwrap_or_else(|| panic!("{code} of POINTS is not in the registry"));
            let value = match all.decide(code, policy) {
                Decision::Accept { value, notice } => {
                    notices.push(notice);
                    value
                }
                Decision::Refuse(refusal) => {
                    unknown.push(key);
                    refused.push((key, refusal));
                    point.values.first().map_or("", String::as_str)
                }
            };
            let short = key.strip_prefix("run.").unwrap_or(key);
            run.set(short, Some(&value_of(value))).unwrap_or_else(|e| panic!("{code}: the value {value} of {key} {e}"));
        }
        if !needed.is_empty() {
            return Err(needed);
        }
        match run.complete() {
            Ok(rules) => Ok(Decided { rules, unknown, refused, notices }),
            Err(left) => Err(left),
        }
    }

    /// Whether this has a value for `key`.
    fn has(&self, key: &str) -> bool {
        !self.complete().err().unwrap_or_default().contains(&key)
    }
}

impl crate::Rules {
    /// The scope of the registry of behaviour no manual settles which these rules are for: that of the
    /// dialect of their syntax, `MF` for `MF:LEVEL-12`. `None` for a syntax which is none of them.
    pub fn scope(&self) -> Option<&'static str> {
        let dialect = self.syntax.as_deref()?.split(':').next()?;
        let scope = match dialect {
            "FUJITSU" => "FJ",
            "HITACHI" => "HI",
            other => other,
        };
        crate::unspecified::SCOPES.iter().copied().find(|s| *s == scope)
    }

    /// Whether the point `code` of the registry is one for these rules: whether one of its scopes is theirs.
    pub fn has_point(&self, code: &str) -> bool {
        let point = crate::unspecified::registry().point(code).unwrap_or_else(|| panic!("no point {code}"));
        self.scope().is_some_and(|scope| point.scopes().any(|s| s == scope))
    }

    /// [`Run::for_programs`] with the scope of these rules and the policy they carry.
    pub fn for_programs(&self) -> Result<Decided, Vec<&'static str>> {
        self.run.or(&self.without_words()).for_programs(self.scope(), &self.unspecified)
    }

    /// The values of three rules of which no file says anything (docs/using/rule-files.md), as where a file of a user extends no dialect,
    /// or FUJITSU, which has none of them; IBM, Micro Focus, RM/COBOL, GnuCOBOL and the standard say all three. They are the only
    /// value of two of them, and for the sign of a zero what goes with the environment of the file. Not for Hitachi COBOL2002, which has
    /// none of these, nor for a rule which a file calls `"unknown"`.
    fn without_words(&self) -> Run {
        if self.scope() == Some("HI") {
            return Run::NONE;
        }
        let is_micro_focus = self.run.surroundings == Some(Surroundings::MicroFocus);
        let sign_of_zero = if is_micro_focus { SignOfZero::Kept } else { SignOfZero::Dropped };
        let leaves_out = |key: &str| !self.layers.has_said(key);
        Run {
            has_big_endian_binaries: leaves_out("run.binary-byte-order").then_some(true),
            shows_stop_text: leaves_out("run.stop-with-text").then_some(true),
            sign_of_zero: leaves_out("run.sign-of-zero").then_some(sign_of_zero),
            ..Run::NONE
        }
    }
}

/// Makes [`Run`], in which each rule may not be known, and [`RunRules`], in which
/// all are, from one list: the field, what the key is under `run`, and the values
/// it can have.
macro_rules! run_rules {
    ($($(#[$doc:meta])* $field:ident: $type:ty = $key:literal, $read:expr;)*) => {
        /// The rules for executing programs. `None` if one is not known.
        #[derive(Clone, Copy, Debug, Default, PartialEq)]
        pub struct Run {
            $($(#[$doc])* pub $field: Option<$type>,)*
        }

        /// The rules for executing programs. All of them are here, so that it is
        /// clear what a dialect means for a program. How items are stored is not:
        /// see [`Storage`](crate::Storage).
        ///
        /// Those of IBM are in the manuals of Enterprise COBOL. Those of GnuCOBOL are
        /// what programs do when compiled by cobc 3.2 with its default configuration.
        /// Where that is undefined, such as for items with invalid numbers or
        /// subscripts which are out of range, the program ends with an error.
        #[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
        pub struct RunRules {
            $($(#[$doc])* pub $field: $type,)*
        }

        impl Run {
            const NONE: Run = Run { $($field: None,)* };
            pub(crate) const KEYS: &[&str] = &[$(concat!("run.", $key)),*];

            /// The keys of those which are not known, if there are any.
            pub fn complete(&self) -> Result<RunRules, Vec<&'static str>> {
                let mut missing = Vec::new();
                $(if self.$field.is_none() {
                    missing.push(concat!("run.", $key));
                })*
                match *self {
                    Run { $($field: Some($field),)* } => Ok(RunRules { $($field,)* }),
                    _ => Err(missing),
                }
            }

            /// With those of `other` where one is not known here.
            pub fn or(&self, other: &Run) -> Run {
                Run { $($field: self.$field.or(other.$field),)* }
            }

            /// `key` is without `run.`. `None` takes back what was inherited.
            pub(crate) fn set(&mut self, key: &str, v: Option<&Value>) -> Result<(), String> {
                match key {
                    $($key => {
                        let read: fn(&Value) -> Result<$type, String> = $read;
                        self.$field = v.map(read).transpose()?;
                    })*
                    _ => return Err("is not a rule".into()),
                }
                Ok(())
            }
        }
    };
}

run_rules! {
    precision: Precision = "arithmetic", |v| {
        choice(v, &[
            ("limited", Precision::Limited),
            ("limited-31", Precision::Limited31),
            ("os-vs", Precision::OsVs),
            ("exact", Precision::Exact),
            ("40-digits", Precision::Forty),
        ])
    };
    /// What a division by zero does without ON SIZE ERROR.
    division_by_zero: DivisionByZero = "division-by-zero", |v| {
        choice(v, &[("error", DivisionByZero::Error), ("ignored", DivisionByZero::Ignored), ("dividend", DivisionByZero::Dividend), ("undefined", DivisionByZero::Undefined)])
    };
    /// See [`Remainder`].
    remainder: Remainder = "remainder", |v| {
        choice(v, &[("whole-quotient", Remainder::WholeQuotient), ("stored-quotient", Remainder::StoredQuotient), ("intermediate-field", Remainder::IntermediateField), ("signed-quotient", Remainder::SignedQuotient)])
    };
    first_value: FirstValue = "data-without-value", |v| match v.as_integer() {
        Some(n) => u8::try_from(n).ok().filter(|n| *n != 255).map(FirstValue::Byte).ok_or_else(|| "must be a byte from 0 to 254".into()),
        None => choice(v, &[("low-values", FirstValue::LowValues), ("initialized", FirstValue::Initialized), ("spaces", FirstValue::Spaces)]),
    };
    /// Items with SIGN SEPARATE and without a VALUE are zero, unless they redefine
    /// others. Otherwise they have what other data have.
    separate_signs_are_zero: bool = "separate-signs-without-value", |v| choice(v, &[("as-others", false), ("zero", true)]);
    /// The digits which a number can have.
    max_digits: u32 = "max-digits", |v| digits(v, 38);
    return_code: ReturnCode = "return-code", |v| choice(v, &[("s9(4)-binary", ReturnCode::Binary4), ("s9(9)-comp-5", ReturnCode::Integer9), ("s9(18)-comp-5", ReturnCode::Integer18)]);
    /// BINARY and COMP only hold numbers with the digits of the picture. Otherwise
    /// all which fit their bytes, as COMP-5 does.
    cuts_binaries: bool = "binary", |v| choice(v, &[("bytes", false), ("picture", true)]);
    /// COMP-5, and COMP-X where there is one, get negative numbers as the complement of
    /// two even if the picture has no sign, and a size error is by the digits of
    /// the picture. Otherwise there is no sign then, and a size error is by the bytes.
    wraps_binaries: bool = "comp-5", |v| choice(v, &[("by-bytes", false), ("wraps", true)]);
    /// A MOVE to a COMP-5 item cuts the number to the digits of its picture, in decimal, as
    /// TRUNC"ACU" of Micro Focus does from Visual COBOL 12.0. Otherwise it stores it as
    /// other statements do.
    cuts_comp_5_moves: bool = "comp-5-moves", |v| choice(v, &[("as-others", false), ("picture", true)]);
    /// BINARY, COMP and COMP-4 have the highest byte first. No value has the lowest first, as on Intel with Hitachi COBOL2002
    /// (3021-3-602-50, p. 824), so there the rule is not known; `byte-order` is that of COMP-5.
    has_big_endian_binaries: bool = "binary-byte-order", |v| choice(v, &[("big-endian", true)]);
    /// What a DISPLAY, COMP-3 or COMP-6 target of an arithmetic statement without ON SIZE ERROR gets
    /// after a size error; numeric-edited and national ones the same, but with `host-arithmetic` as
    /// with `undefined`, as HRCDRHCDIR8C does not name them.
    decimal_size_errors: SizeErrors = "size-error-decimal", |v| {
        choice(v, &[("cut", SizeErrors::Cut), ("undefined", SizeErrors::Undefined), ("host-arithmetic", SizeErrors::HostArithmetic)])
    };
    /// The same for a binary target which holds the digits of its picture (`binary = "picture"`).
    binary_size_errors: SizeErrors = "size-error-binary", |v| {
        choice(v, &[("cut", SizeErrors::Cut), ("undefined", SizeErrors::Undefined), ("bytes", SizeErrors::Bytes)])
    };
    /// The same for a target which holds its bytes, where the result does not fit these.
    bytes_size_errors: SizeErrors = "size-error-bytes", |v| choice(v, &[("cut", SizeErrors::Cut), ("undefined", SizeErrors::Undefined), ("notrunc-cut", SizeErrors::NotruncCut)]);
    /// What a statement with NOT ON SIZE ERROR alone does on a size error.
    not_alone_size_errors: NotAlone = "not-on-size-error-alone", |v| choice(v, &[("keep", NotAlone::Keep), ("no-phrase", NotAlone::NoPhrase)]);
    /// [GC] Whether several literals in one operand count as their sum, one integer, or are separate operands, as with -std=acu.
    /// An item with the literal 0 behind it counts as the item where they are added together.
    literal_sums_apart: bool = "literals-of-add", |v| choice(v, &[("together", false), ("apart", true)]);
    /// MOVE takes a level 66 of several items, or of a group, for a group, whose bytes are moved. Otherwise for an
    /// alphanumeric item, as GnuCOBOL does.
    renames_move_as_groups: bool = "renames-moves", |v| choice(v, &[("alphanumeric", false), ("group", true)]);
    /// Whether what ALTER changed in a section with a number from 50 is as at
    /// first again when control gets there from one with another number.
    renews_segments: bool = "independent-segments", |v| choice(v, &[("initial", true), ("as-left", false)]);
    /// A DISPLAY number whose bytes are not digits, where it is read as a number: each digit
    /// is the last four bits of its byte, also 10 to 15. The byte with a sign in it is negative
    /// with the zone of the negative ones, and a sign of its own with `-`; there is no error.
    /// Otherwise each digit has to be one, and the sign one of those of the item, and the
    /// program ends with an error if not, with `error-163` that of Micro Focus. The class
    /// condition does not depend on it.
    invalid_zoned: InvalidZoned = "invalid-zoned", |v| {
        choice(v, &[("error", InvalidZoned::Error), ("error-163", InvalidZoned::Error163), ("low-four-bits", InvalidZoned::LowFourBits)])
    };
    /// A MOVE from a numeric item of USAGE DISPLAY to another one: the number, which `invalid-zoned` reads,
    /// or the characters, aligned by the point, as GnuCOBOL moves them.
    zoned_moves: ZonedMoves = "zoned-moves", |v| choice(v, &[("by-value", ZonedMoves::ByValue), ("by-characters", ZonedMoves::ByCharacters)]);
    /// See [`SignOfZero`]. GnuCOBOL keeps it in a MOVE between items of USAGE DISPLAY by `zoned-moves`, which is asked before.
    sign_of_zero: SignOfZero = "sign-of-zero", |v| {
        choice(v, &[("dropped", SignOfZero::Dropped), ("kept", SignOfZero::Kept), ("kept-by-move", SignOfZero::KeptByMove)])
    };
    /// LENGTH OF is like a literal with this many digits, or else with those
    /// it needs. So is FUNCTION LENGTH in the latter case.
    length_digits: Option<u32> = "length-digits", |v| match v.as_str() {
        Some("as-needed") => Ok(None),
        _ => digits(v, 18).map(Some).map_err(|e| format!("{e}, or \"as-needed\"")),
    };
    /// COMP-1 and COMP-2 are binary. Otherwise they are the hexadecimal ones
    /// of the mainframe, which are not supported.
    has_binary_floats: bool = "floating-point", |v| choice(v, &[("hexadecimal", false), ("binary", true)]);
    /// What a COMP-1 or COMP-2 item gets from a MOVE or a VALUE of a number which it cannot hold: the nearest one; or, for
    /// COMP-2, the next one toward zero, and for COMP-1 the nearest one to that.
    rounds_moved_floats: bool = "moved-floats", |v| choice(v, &[("toward-zero", false), ("nearest", true)]);
    shown: Shown = "display-numbers", |v| {
        choice(v, &[
            ("readable", Shown::Readable),
            ("digits-and-sign", Shown::DigitsAndSign),
            ("as-stored", Shown::AsStored),
            ("sign-in-front", Shown::SignInFront),
            ("micro-focus", Shown::MicroFocus),
            ("micro-focus-compat", Shown::MicroFocusCompat),
            ("micro-focus-sep", Shown::MicroFocusSep),
            ("micro-focus-comp-3-compat", Shown::MicroFocusComp3Compat),
            ("micro-focus-as-stored", Shown::MicroFocusAsStored),
        ])
    };
    /// DISPLAY shows COMP-5 items as the integers they are kept as, with the
    /// digits which fit in as many bytes. Otherwise by `display-numbers`, as other items.
    shows_native_integers: bool = "display-comp-5", |v| choice(v, &[("as-described", false), ("as-integer", true)]);
    /// Only MOVE and INITIALIZE change the whole of a group which has the
    /// number of its occurrences in it. For other statements it ends where it
    /// does before them. Otherwise it is the whole for all.
    only_moves_fill_groups: bool = "whole-groups", |v| choice(v, &[("if-changed", false), ("only-for-move", true)]);
    /// STOP with a literal shows it on the standard output, waits for a line of the standard input and goes on. No value has
    /// what Hitachi COBOL2002 does (3021-3-602-50, p. 225), so there the rule is not known.
    shows_stop_text: bool = "stop-with-text", |v| choice(v, &[("shown", true)]);
    /// DISPLAY can have ON EXCEPTION. Otherwise one after a DISPLAY belongs to
    /// the CALL which that is in.
    display_has_exceptions: bool = "on-exception-after-display", |v| choice(v, &[("of-call", false), ("of-display", true)]);
    /// JSON GENERATE and XML GENERATE write, and are refused, as with cobc 3.2, which has no JSON PARSE and XML PARSE.
    /// Otherwise all four are as IBM has them; where Micro Focus differs, the lowered statement has it.
    markup_is_gnucobol: bool = "json-and-xml", |v| choice(v, &[("ibm", false), ("gnucobol", true)]);
    /// JSON GENERATE writes null for the outermost group if SUPPRESS leaves out everything in it. Otherwise an empty object.
    all_suppressed_is_null: bool = "json-all-suppressed", |v| choice(v, &[("empty-object", false), ("null", true)]);
    /// The figurative constant QUOTE is an apostrophe. Otherwise a quotation mark.
    quote_is_apostrophe: bool = "quote", |v| choice(v, &[("quotation-mark", false), ("apostrophe", true)]);
    /// Day 1 of FUNCTION INTEGER-OF-DATE and others is 15 October 1582. Otherwise 1 January
    /// 1601, as the standard has it.
    has_lilian_dates: bool = "integer-dates", |v| choice(v, &[("ansi", false), ("lilian", true)]);
    /// What ACCEPT and DISPLAY do on the screen, and the SCREEN SECTION.
    screens: Screens = "screens", |v| {
        choice(v, &[
            ("none", Screens::None),
            ("not-supported", Screens::None),
            ("micro-focus", Screens::MicroFocus),
            ("gnucobol", Screens::GnuCobol),
            ("console-is-crt", Screens::ConsoleIsCrt),
        ])
    };
    surroundings: Surroundings = "environment", |v| {
        choice(v, &[("none", Surroundings::None), ("gnucobol", Surroundings::GnuCobol), ("micro-focus", Surroundings::MicroFocus)])
    };
    /// How CALL and CANCEL find programs by their names.
    program_names: ProgramNames = "program-names", |v| {
        choice(v, &[
            ("any-case", ProgramNames::AnyCase),
            ("same-case", ProgramNames::SameCase),
            ("ibm-compat", ProgramNames::IbmCompat),
            ("ibm-long-upper", ProgramNames::IbmLongUpper),
            ("ibm-long-mixed", ProgramNames::IbmLongMixed),
            ("lower-case", ProgramNames::LowerCase),
            ("same-case-outside", ProgramNames::OuterCase),
            ("upper-case-but-set", ProgramNames::UpperCaseButSet),
            ("lower-case-but-set", ProgramNames::LowerCaseButSet),
        ])
    };
    /// INSPECT looks for what one phrase wants in all of the text, and then
    /// for the next one. Otherwise all phrases are tried at a position before
    /// it goes on to the next one.
    inspects_by_phrase: bool = "inspect", |v| choice(v, &[("by-position", false), ("by-phrase", true)]);
    /// STRING and UNSTRING evaluate the subscripts, the reference modification, the lengths and the functions of all their
    /// operands once, before they change anything. Otherwise as GnuCOBOL does: each operand when its turn comes.
    evaluates_string_once: bool = "string-subscripts", |v| choice(v, &[("in-turn", false), ("once", true)]);
    /// The item which SEARCH has after VARYING gets what the index has, each
    /// time that this goes on. Otherwise it goes up by one as well.
    sets_varying_to_index: bool = "search-varying", |v| choice(v, &[("by-one", false), ("as-index", true)]);
    /// See [`AbbreviatedNot`]: which operators NOT belongs to in a combined relation condition.
    negates_relations: AbbreviatedNot = "abbreviated-not", |v| choice(v, &[
        ("before-any-operator", AbbreviatedNot::BeforeAnyOperator),
        ("before-simple-operators", AbbreviatedNot::BeforeSimpleOperators),
        ("before-any-but-unequal", AbbreviatedNot::BeforeAnyButUnequal),
    ]);
    /// SET condition-name TO TRUE places the literal by the rules of the VALUE clause: JUSTIFIED does not count, and an
    /// edited item takes a nonnumeric literal as it is written. Otherwise it is a MOVE.
    sets_like_value: bool = "set-condition", |v| choice(v, &[("as-move", false), ("as-value", true)]);
    /// A PERFORM is active until the end of its range is reached, also when a GO TO left it and it is executed again:
    /// so a procedure can perform itself, and only the end of the last one is looked for, but with `any-end-comes-back`
    /// that of each. Otherwise the same PERFORM executed again ends the one before and all since then.
    performs_left: PerformsLeft = "performs-left", |v| {
        choice(v, &[("end-when-repeated", PerformsLeft::End), ("stay-active", PerformsLeft::Stay), ("stay-active-with-one-count", PerformsLeft::StayWithOneCount), ("any-end-comes-back", PerformsLeft::AnyEndComesBack)])
    };
    /// See [`OccursCount`].
    occurs_count: OccursCount = "occurs-count", |v| {
        choice(v, &[("in-range", OccursCount::InRange), ("in-range-or-ends", OccursCount::InRangeOrEnds), ("zero-for-one", OccursCount::ZeroForOne), ("up-to-maximum", OccursCount::UpToMaximum)])
    };
    /// See [`InitializeDepending`].
    initialize_depending: InitializeDepending = "initialize-depending", |v| choice(v, &[
        ("as-receiver", InitializeDepending::AsReceiver),
        ("all", InitializeDepending::All),
        ("forbidden", InitializeDepending::Forbidden),
        ("forbidden-for-groups", InitializeDepending::ForbiddenForGroups),
    ]);
    /// ACCEPT from the console converts numbers, and gets nothing at the end
    /// of the input. Otherwise the characters are taken as they are.
    accepts_numbers: bool = "accept", |v| choice(v, &[("characters", false), ("numbers", true)]);
    /// Programs can describe an EXTERNAL record with fewer bytes than the
    /// first one did. Otherwise all need the same number.
    externals_can_be_shorter: bool = "external-records", |v| choice(v, &[("same-length", false), ("can-be-shorter", true)]);
    /// EXTERNAL records are the same only if the letters of their external names are: the literal of AS or BY as it is written,
    /// or the name of the record in capitals. Otherwise capitals and small letters are the same in both.
    external_records_have_case: bool = "external-record-names", |v| choice(v, &[("any-case", false), ("same-case", true)]);
    by_value: ByValue = "by-value", |v| {
        choice(v, &[("as-described", ByValue::AsDescribed), ("integers", ByValue::Integers), ("system-area", ByValue::SystemArea), ("giving-by-reference", ByValue::GivingByReference)])
    };
    /// COMP-5 and pointers have the lowest byte first, as on Intel. Otherwise the highest, as on
    /// the mainframe.
    is_little_endian: bool = "byte-order", |v| choice(v, &[("big-endian", false), ("little-endian", true)]);
    pointers: Pointers = "pointers", |v| choice(v, &[("ibm", Pointers::Ibm), ("gnucobol", Pointers::GnuCobol), ("micro-focus", Pointers::MicroFocus)]);
    /// See [`Objects`].
    objects: Objects = "objects", |v| choice(v, &[("none", Objects::None), ("java", Objects::Java), ("micro-focus", Objects::MicroFocus)]);
    /// [MF] Whether the run is in a double-byte (DBCS) environment, which "isDBCSEnvironment" of
    /// Base tells (clbase14) by the DBCS bit of CBL_GET_OS_INFO (base.cbl of Personal COBOL for
    /// Windows 1.1), and in which alone instances of DBCSCharacterArray may be made (cldbar00).
    /// The dialects have `"system"`, as it is the system's and not the compiler's: `None`, and then
    /// both are refused, with the name of this rule.
    dbcs_environment: Option<bool> = "dbcs-environment", |v| match (v.as_bool(), v.as_str()) {
        (Some(is), _) => Ok(Some(is)),
        (None, Some("system")) => Ok(None),
        _ => Err("must be true, false or \"system\"".into()),
    };
    /// See [`Recursion`].
    recursion: Recursion = "recursion", |v| {
        choice(v, &[
            ("none", Recursion::None),
            ("not-supported", Recursion::None),
            ("local-storage", Recursion::Recursive),
            ("micro-focus", Recursion::MicroFocus),
        ])
    };
    /// How CALL finds a program in another one, as cobc 3.2 does it: it can have AS, whose literal is then its name, and it is
    /// found inside itself, COMMON or not. Otherwise it cannot have AS, and is only found inside itself if it is recursive.
    finds_like_gnucobol: bool = "finding-programs", |v| choice(v, &[("standard", false), ("gnucobol", true)]);
    /// PROGRAM COLLATING SEQUENCE is also for the programs in the one which has
    /// it, unless they have one themselves.
    inherits_collation: bool = "collating-sequence", |v| choice(v, &[("own", false), ("inherited", true)]);
    /// FUNCTION ORD and CHAR go by PROGRAM COLLATING SEQUENCE. Otherwise by
    /// the bytes of the characters.
    numbers_by_collation: bool = "ord-and-char", |v| choice(v, &[("native", false), ("by-sequence", true)]);
    /// Where the argument of FUNCTION NUMVAL-F and TEST-NUMVAL-F has its signs.
    numval_f_sign: NumvalFSign = "numval-f-sign", |v| {
        choice(v, &[
            ("before", NumvalFSign::Before),
            ("before-and-in-exponent", NumvalFSign::BeforeAndInExponent),
            ("before-or-after", NumvalFSign::BeforeOrAfter),
        ])
    };
    /// What becomes of a start or length of reference modification which is no integer.
    fractional_position: FractionalPosition = "fractional-position", |v| {
        choice(v, &[
            ("not-supported", FractionalPosition::NotSupported),
            ("not-told", FractionalPosition::NotTold),
            ("cut-or-rounded", FractionalPosition::CutOrRounded),
            ("cut-or-nearest", FractionalPosition::CutOrNearest),
            ("operands-cut", FractionalPosition::OperandsCut),
        ])
    };
    /// What UNSTRING takes apart, and where its pieces can go.
    unstring_items: UnstringItems = "unstring", |v| {
        choice(v, &[
            ("display-only", UnstringItems::Display),
            ("display-and-functions", UnstringItems::DisplayAndFunctions),
            ("any-usage", UnstringItems::AnyUsage),
            ("any-usage-and-floating", UnstringItems::AnyUsageAndFloating),
        ])
    };
    /// What DECIMAL-POINT IS COMMA does to the arguments of NUMVAL, NUMVAL-C, NUMVAL-F and their tests.
    numval_comma: NumvalComma = "numval-comma", |v| {
        choice(v, &[
            ("not-supported", NumvalComma::NotSupported),
            ("exchanged", NumvalComma::Exchanged),
            ("exchanged-and-passed-over", NumvalComma::ExchangedAndPassedOver),
        ])
    };
    /// The target and POINTER of STRING, the sender, POINTER, DELIMITER IN and COUNT IN of UNSTRING and the arguments of
    /// REVERSE, UPPER-CASE, LOWER-CASE and TRIM have to be what the manual allows.
    string_operands: StringOperands = "string-operands", |v| {
        choice(v, &[
            ("not-checked", StringOperands::NotChecked),
            ("checked", StringOperands::Checked),
            ("groups-allowed", StringOperands::GroupsAllowed),
            ("no-parts", StringOperands::NoParts),
            ("no-parts-any-pointer", StringOperands::NoPartsAnyPointer),
            ("no-parts-of-target", StringOperands::NoPartsOfTarget),
        ])
    };
    /// DEBUG-ITEM tells what made control go to a procedure, and which statement
    /// did. Otherwise the statement is the last one executed, and a loop of
    /// PERFORM only counts the first time.
    debugs_by_cause: bool = "debug-item", |v| choice(v, &[("last-statement", false), ("cause", true)]);
    /// USE FOR DEBUGGING is also for items, files and communication descriptions, and
    /// not only for procedures.
    debugs_all: bool = "debug-subjects", |v| choice(v, &[("procedures", false), ("all", true)]);

    /// Programs can use the communication module of COBOL 85: CD, RECEIVE, SEND,
    /// ENABLE, DISABLE, PURGE and ACCEPT MESSAGE COUNT. Otherwise the compiler
    /// does not have it.
    has_communication: bool = "communication", |v| choice(v, &[("none", false), ("standard", true)]);

    /// ASSIGN can have the name of an item which has the name of the file, and
    /// is the name itself if there is none. Otherwise what is after its last
    /// hyphen is the name.
    assigns_to_items: bool = "files.assigned-name", |v| choice(v, &[("after-last-hyphen", false), ("item-or-name", true)]);
    /// The run reads the run-time configuration file of Micro Focus, which COBCONFIG names: its run-time tuners and,
    /// on UNIX, environment variables (HRRTRHRTCF01 of Enterprise Developer 11.0; see
    /// `cobaltite_runtime::configuration`), and then the file handler configuration file which EXTFH names
    /// (BKFHFHCNFGU002; `cobaltite_runtime::handler`). Otherwise there is none.
    reads_configuration: bool = "configuration", |v| choice(v, &[("none", false), ("micro-focus", true)]);
    /// What the environment variables with the name which a file is assigned to hold, see [`VariableContents`].
    variable_contents: VariableContents = "files.variable-contents", |v| choice(v, &[
        ("path", VariableContents::Path),
        ("allocation", VariableContents::Allocation),
        ("micro-focus", VariableContents::MicroFocus),
        ("not-used", VariableContents::NotUsed),
    ]);
    /// What is before a record which can have different lengths.
    record_header: RecordHeader = "files.length-of-record", |v| choice(v, &[
        ("with-header", RecordHeader::CountsItself),
        ("alone", RecordHeader::CountsRecord),
        ("micro-focus", RecordHeader::MicroFocus),
    ]);
    /// What a record which is shorter than the area leaves in the rest of it. Lines are
    /// always followed by spaces.
    rest_of_area: RestOfArea = "files.rest-of-area", |v| choice(v, &[
        ("spaces", RestOfArea::Spaces),
        ("kept", RestOfArea::Kept),
        ("undefined", RestOfArea::Undefined),
    ]);
    /// WRITE without ADVANCING to a file for which others have it just adds the
    /// text. Otherwise it is on the next line.
    writes_without_line: bool = "files.write-without-advancing", |v| choice(v, &[("next-line", false), ("same-line", true)]);
    /// LINE SEQUENTIAL files are as Micro Focus has them with its default run-time switches:
    /// a NUL is written before each control character, and taken away when read; tabs which
    /// are read become spaces up to the next column after a multiple of 8; such a file can
    /// be opened I-O, and REWRITE replaces a line by one which is as long on disk. Otherwise
    /// lines are written and read as they are.
    lines_of_micro_focus: bool = "files.line-sequential", |v| choice(v, &[("as-bytes", false), ("micro-focus", true)]);
    /// See [`MissingForUpdate`].
    missing_for_update: MissingForUpdate = "files.missing-for-update", |v| choice(v, &[
        ("error", MissingForUpdate::Error),
        ("created", MissingForUpdate::Created),
    ]);
    /// If the length for WRITE in an item is more than that of the area, all of
    /// the area is written. Otherwise this is an error with a FILE STATUS.
    cuts_lengths: bool = "files.too-large-length", |v| choice(v, &[("error", false), ("cut", true)]);
    /// When keyed files are successful, or which FILE STATUS they give, as in
    /// GnuCOBOL: none for duplicates which follow, and others for what is
    /// missing or too large.
    has_gnucobol_statuses: bool = "files.status", |v| choice(v, &[("ibm", false), ("gnucobol", true)]);
    /// After CLOSE a declarative for a mode is still for the files which were
    /// opened in it. Otherwise only for those which are open, or should be.
    closed_files_have_modes: bool = "files.declaratives-after-close", |v| choice(v, &[("no", false), ("yes", true)]);
    /// A GLOBAL declarative for a file comes before one for a mode which is in
    /// a program further in. Otherwise the one further in comes first.
    finds_files_before_modes: bool = "files.first-declarative", |v| choice(v, &[("innermost", false), ("for-the-file", true)]);

    /// The names of EXTERNAL files are the same only if their case is. For
    /// EXTERNAL records there is `external-record-names`.
    external_files_have_case: bool = "files.external-names", |v| choice(v, &[("any-case", false), ("same-case", true)]);
    /// CANCEL of a program closes the EXTERNAL files which it describes, as does
    /// the end of an INITIAL one. Otherwise only its own files are closed.
    cancel_closes_externals: bool = "files.external-after-cancel", |v| choice(v, &[("open", false), ("closed", true)]);
    /// See [`SameArea`].
    same_area: SameArea = "files.same-area", |v| choice(v, &[("no-effect", SameArea::NoEffect), ("record-area-if-keyed", SameArea::RecordAreaIfKeyed), ("storage", SameArea::Storage)]);
    /// See [`AdvancingNames`].
    advancing_names: AdvancingNames = "files.advancing-names", |v| choice(v, &[
        ("by-name", AdvancingNames::ByName),
        ("page", AdvancingNames::Page),
        ("as-after-1", AdvancingNames::AsAfterOne),
    ]);
    /// In a file with LINAGE each record is a whole line, also with AFTER
    /// ADVANCING, which then is like BEFORE. Otherwise AFTER moves first.
    pages_have_whole_lines: bool = "files.lines-of-page", |v| choice(v, &[("by-advancing", false), ("whole", true)]);
    /// Which files have records of different lengths, and what RECORD CONTAINS
    /// tells of them.
    record_lengths: RecordLengths = "files.record-contains", |v| choice(v, &[
        ("all-records", RecordLengths::AsDescribed),
        ("longest", RecordLengths::OrLonger),
        ("by-records", RecordLengths::ByRecords),
        ("by-records-or-range", RecordLengths::ByRecordsOrRange),
        ("fixed", RecordLengths::Fixed),
        ("variable", RecordLengths::Variable),
    ]);
    /// [MF] What does not fit into a record of the files of INDD and OUTDD is dropped, as Object COBOL 4.1 tells of SYSIN, whose
    /// settings are their defaults. Otherwise ACCEPT has what READ makes of such a line, and DISPLAY goes on in the next record.
    cuts_directive_records: bool = "files.longer-in-indd-outdd", |v| choice(v, &[("as-statement", false), ("cut", true)]);
    /// See [`IntoWithVarying`].
    into_with_varying: IntoWithVarying = "files.into-with-varying", |v| choice(v, &[
        ("move", IntoWithVarying::Move),
        ("group", IntoWithVarying::Group),
        ("group-except-lines", IntoWithVarying::GroupExceptLines),
    ]);

    /// See [`Reports`].
    reports: Reports = "reports", |v| choice(v, &[("cobol-85", Reports::Cobol85), ("gnucobol", Reports::GnuCobol), ("micro-focus", Reports::MicroFocus), ("ibm", Reports::Ibm)]);

    /// SORT leaves out files which it cannot open, with 16 in SORT-RETURN,
    /// which is only set by it. Otherwise it is an error, and the program can
    /// end a SORT itself with 16 in SORT-RETURN.
    sorts_without_files: bool = "sort.missing-files", |v| choice(v, &[("error", false), ("left-out", true)]);
    /// SORT-RETURN is the same in a program and those in it, as RETURN-CODE
    /// always is. Otherwise each has its own.
    shares_sort_return: bool = "sort.sort-return", |v| choice(v, &[("own", false), ("shared", true)]);
    /// The records of a SORT have the length of the area, and RELEASE takes all
    /// of it. Otherwise they have the length of what is released.
    sorts_whole_area: bool = "sort.records", |v| choice(v, &[("as-released", false), ("whole-area", true)]);
    /// SORT sets the FILE STATUS of the files of USING and GIVING.
    sort_sets_status: bool = "sort.file-status", |v| choice(v, &[("kept", false), ("set", true)]);
    /// RETURN after the end is at the end again. Otherwise it is an error.
    returns_after_end: bool = "sort.return-after-end", |v| choice(v, &[("error", false), ("at-end", true)]);
    /// SORT for a table without COLLATING SEQUENCE goes by that of the program.
    /// Otherwise by the bytes of the characters.
    sorts_tables_by_collation: bool = "sort.tables", |v| choice(v, &[("native", false), ("by-sequence", true)]);
}

fn digits(v: &Value, most: i64) -> Result<u32, String> {
    let n = v.as_integer().filter(|n| (1..=most).contains(n));
    n.map(|n| n as u32).ok_or_else(|| format!("must be a number from 1 to {most}"))
}

#[cfg(test)]
mod tests {
    use super::ProgramNames::*;

    /// From "PGMNAME" in the Programming Guide of 6.4.
    #[test]
    fn names_of_programs() {
        assert_eq!(IbmCompat.defined("Long-Program-Name", true), "LONG0PRO");
        assert_eq!(IbmCompat.defined("Long-Program-Name", false), "LONG-PROGRAM-NAME");
        assert_eq!(IbmLongUpper.defined("Long-Program-Name", true), "LONG0PROGRAM0NAME");
        assert_eq!(IbmLongMixed.defined("Long-Program-Name", true), "Long-Program-Name");
        assert_eq!([IbmCompat.defined("1ab", true), IbmCompat.defined("9ab", true), IbmCompat.defined("#ab", true)], ["AAB", "IAB", "JAB"]);
        assert_eq!(IbmCompat.defined("_ab", true), "_AB");
        // A dynamic call finds the name of a module of 8 characters, with any option.
        for names in [IbmCompat, IbmLongUpper, IbmLongMixed] {
            assert_eq!(names.referenced("Long-Program-Name", true, true), "LONG0PRO");
        }
        assert_eq!(IbmLongUpper.referenced("Long-Program-Name", true, false), "LONG0PROGRAM0NAME");
        assert_eq!(IbmLongUpper.referenced("Long-Program-Name", false, true), "LONG-PROGRAM-NAME");
        assert_eq!([AnyCase.referenced("ab", true, true), SameCase.referenced("ab", true, true)], ["AB", "ab"]);
        assert_eq!([LowerCase.referenced("Ab", true, true), LowerCase.defined("AB", false)], ["ab", "ab"]);
    }

    /// CASE counts for programs which are not in others, and not for contained ones (HRLHLHPDFX02 of Enterprise Developer 2.1);
    /// FOLD-CALL-NAME folds all but the name in SET ... TO ENTRY (HRCDRHCDIR3F of Visual COBOL 11.0).
    #[test]
    fn names_of_programs_with_case_hrcdrhcdir1r_hrcdrhcdir3f_hrlhlhpdfx02() {
        let both = |n: super::ProgramNames| [n.defined("Ab", true), n.defined("Ab", false)];
        assert_eq!([both(OuterCase), both(UpperCaseButSet), both(LowerCaseButSet)], [["Ab", "AB"], ["AB", "AB"], ["ab", "ab"]]);
        assert_eq!([OuterCase, UpperCaseButSet, LowerCaseButSet].map(|n| n.has_case()), [true, false, false]);
        let pointed = |n: super::ProgramNames, is_outer| n.pointed("Ab", is_outer, true).into_iter().map(|p| (p.name, p.folds_program)).collect::<Vec<_>>();
        let one = |name: &str| vec![(name.to_string(), false)];
        assert_eq!([pointed(OuterCase, true), pointed(OuterCase, false)], [one("Ab"), one("AB")]);
        assert_eq!([pointed(UpperCaseButSet, true), pointed(UpperCaseButSet, false)], [one("Ab"), one("AB")]);
        assert_eq!([pointed(LowerCaseButSet, true), pointed(LowerCaseButSet, false)], [one("Ab"), one("ab")]);
        assert_eq!([pointed(AnyCase, true), pointed(SameCase, false)], [one("AB"), one("Ab")]);
        assert_eq!([pointed(LowerCase, true), pointed(LowerCase, false)], [vec![("Ab".into(), false), ("AB".into(), true)], one("ab")]);
        // Only the name of a file with NOCASE and FOLD-CALL-NAME"LOWER" is put in capitals.
        let capitals = super::Pointed { name: "AB".into(), folds_program: true };
        assert_eq!([capitals.is("ab", LowerCase), capitals.is("ab", OuterCase), capitals.is("AB", OuterCase)], [true, false, true]);
    }
}
