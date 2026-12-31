//! What follows from whose source it is: the rules of `dialects/*.toml` (docs/execution/semantic-rules.md).
//!
//! They go with the syntax of the rules and its release, not with the rule files: those of a user can borrow how another
//! compiler executes a program, which is still written for the compiler of its syntax. So nothing outside of this crate asks
//! which dialect it is, but for a text which cites the pages of one ([`Rules::dialect_for_texts`]).

use std::collections::BTreeMap;
use std::sync::Mutex;

use toml_edit::{Document, Item, Value};

use crate::file::{choice, yes_or_no};
use crate::releases::{self, later, Since, Vendor};
use crate::{check_format, line_at, Problem, RuleError, Rules};

const FILES: &[(&str, &str)] = &[
    ("ACU", include_str!("../dialects/ACU.toml")),
    ("FUJITSU", include_str!("../dialects/FUJITSU.toml")),
    ("GC", include_str!("../dialects/GC.toml")),
    ("IBM", include_str!("../dialects/IBM.toml")),
    ("ISO", include_str!("../dialects/ISO.toml")),
    ("MF", include_str!("../dialects/MF.toml")),
    ("RM", include_str!("../dialects/RM.toml")),
];
const COMMON: &str = include_str!("../dialects/common.toml");
const NONE: &str = include_str!("../dialects/none.toml");

/// Declares a type with the names of its values in the files.
macro_rules! named {
    ($(#[$doc:meta])* $type:ident { $($(#[$of:meta])* $value:ident = $name:literal,)* }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
        pub enum $type { $($(#[$of])* $value,)* }

        impl $type {
            fn read(v: &Value) -> Result<$type, String> {
                choice(v, &[$(($name, $type::$value)),*])
            }
        }
    };
}

named! {
    /// Whose rules decide, where only those of these two are known.
    Whose { Other = "other", MicroFocus = "micro-focus", GnuCobol = "gnucobol", }
}
named! {
    /// MOVE with a pointer, `ADDRESS OF` or NULL.
    PointersInMove {
        /// The dialect does not have it at this level.
        NotAllowed = "not-allowed",
        /// It does what SET does, to `ADDRESS OF` too.
        AsSet = "as-set",
        /// `run.pointers` tells whether it is there.
        ByRunRules = "by-run-rules",
    }
}
named! {
    /// The omitted-argument condition.
    OmittedArguments { Refused = "refused", MicroFocus = "micro-focus", GnuCobol = "gnucobol", }
}
named! {
    /// Which item in a table DEPENDING ON can name.
    ElementsAsNumbers {
        NotTold = "not-told",
        /// None.
        Refused = "refused",
        /// Only one which needs no subscript.
        WithoutSubscripts = "without-subscripts",
        /// One whose place is fixed.
        FixedPlace = "fixed-place",
    }
}
named! {
    /// Where the dialect has `ANY LENGTH` on a parameter of a program: not at all, only in a contained program, or also in an outermost one.
    AnyLength {
        NotTaken = "not-taken",
        /// Only in a program which is in another one.
        Contained = "contained",
        /// Also in an outermost program.
        Programs = "programs",
    }
}
named! {
    /// What a comma between digits in subscripts is with DECIMAL-POINT IS COMMA.
    CommasInSubscripts { Separates = "separates", Decimal = "decimal", }
}
named! {
    /// What a concatenation expression joins.
    Concatenation {
        Any = "any",
        /// ZERO is numeric, so it is not joined.
        SameCategory = "same-category",
        UpTo160 = "up-to-160",
    }
}
named! {
    /// Whose rules the currency sign has.
    CurrencySign { Other = "other", MicroFocus = "micro-focus", Ibm = "ibm", GnuCobol = "gnucobol", }
}
named! {
    /// What `::` is.
    Colons {
        /// The release does not have it.
        None = "none",
        /// Qualification without subscripts.
        Names = "names",
        /// With them, and after a pointer.
        NamesAndPointers = "names-and-pointers",
        InLineMethods = "in-line-methods",
    }
}
named! {
    /// What NUMVAL-C takes where the program has PICTURE SYMBOL and the function no argument for it.
    PictureSymbol { NotTold = "not-told", String = "string", Symbol = "symbol", }
}
named! {
    /// The half byte which no digit of a packed item uses, COMP-3 with an even number of digits or COMP-6 with an odd one, where it
    /// is a digit but not zero.
    UnusedHalf {
        /// It is left out where the number is read, and goes along where a MOVE or an ADD to a packed item has a place for it.
        LeftOut = "left-out",
        /// The point UAR020 decides, also on the class test NUMERIC.
        MicroFocus = "micro-focus",
        /// The point UAR027 decides, also on the class test NUMERIC.
        NotTold = "not-told",
        /// The point UAR027 decides, and the item is NUMERIC.
        Numeric = "numeric",
    }
}
named! {
    /// What can follow the first argument of TRIM.
    Trim { Sides = "sides", Characters = "characters", }
}
named! {
    /// A condition-name as an operand of a relation condition.
    ConditionNames { Refused = "refused", GnuCobol = "gnucobol", }
}
named! {
    /// Which operands of a relation condition can be in parentheses.
    InParentheses {
        Numeric = "numeric",
        /// The point UDT042 decides on the others.
        Point = "point",
        Any = "any",
    }
}
named! {
    /// Which numbers, and other items, STRING can have after INTO.
    StringReceivers {
        None = "none",
        /// The point UDT043 decides on those of USAGE DISPLAY.
        Point = "point",
        Display = "display",
        DisplayOrNational = "display-or-national",
        /// Those of USAGE DISPLAY and NATIONAL, and alphanumeric items which are edited or JUSTIFIED.
        Characters = "characters",
    }
}
named! {
    /// A name which is more than once after USING of a program, or beside the item which it redefines, and gets two arguments.
    RepeatedParameters {
        /// Such a program is not executed.
        NotExecuted = "not-executed",
        /// The last argument counts.
        Last = "last",
        /// The points UCA066 and UCA067 decide.
        Point = "point",
    }
}
named! {
    /// Whose rules the CHAIN statement and the CHAINING header of PROCEDURE DIVISION have.
    Chain {
        /// CHAIN is not executed.
        Refused = "refused",
        /// CHAIN passes control to another program as the main program of a new run unit.
        MicroFocus = "micro-focus",
    }
}
named! {
    /// Why CALL PROGRAM is refused.
    CallProgram {
        /// It is CHAIN, which is not executed.
        Chain = "chain",
        /// It is the CHAIN of Data General Interactive COBOL, and needs the directive DG.
        DataGeneral = "data-general",
        /// The format of CALL does not have the word.
        NotInFormat = "not-in-format",
        /// The compiler refuses it.
        Refused = "refused",
    }
}

/// How many there can be at most, or "not-told".
fn most(v: &Value) -> Result<Option<u32>, String> {
    match v.as_str() {
        Some("not-told") => Ok(None),
        _ => v.as_integer().and_then(|n| u32::try_from(n).ok()).filter(|n| *n > 0).map(Some).ok_or_else(|| "must be a number or \"not-told\"".into()),
    }
}

fn digits(v: &Value) -> Result<u32, String> {
    v.as_integer().and_then(|n| u32::try_from(n).ok()).filter(|n| (1..=38).contains(n)).ok_or_else(|| "must be a number of digits".into())
}

/// Declares [`OfDialect`] with the keys of its fields and how each is read.
macro_rules! of_dialect {
    ($($(#[$doc:meta])* $field:ident: $type:ty = $key:literal, $read:expr;)*) => {
        /// The rules of a dialect at a release; `dialects/common.toml` says what each one is.
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub struct OfDialect { $($(#[$doc])* pub $field: $type,)* }

        /// The keys of the files, in the order of the fields.
        pub const KEYS: &[&str] = &[$($key),*];

        impl OfDialect {
            /// `value` gives that of each key.
            fn read(value: &dyn Fn(&str) -> Value) -> Result<OfDialect, String> {
                Ok(OfDialect { $($field: $read(&value($key)).map_err(|e| format!("{} {e}", $key))?,)* })
            }
        }

        /// Whether `value` is one which the rule `key` can have.
        fn check(key: &str, value: &Value) -> Result<(), String> {
            match key {
                $($key => $read(value).map(|_| ()),)*
                _ => Err("is not a rule".into()),
            }
        }
    };
}

of_dialect! {
    entry_points: bool = "entry-points", yes_or_no;
    call_conventions: bool = "call-conventions", yes_or_no;
    omitted_arguments: OmittedArguments = "omitted-arguments", OmittedArguments::read;
    elements_as_numbers: ElementsAsNumbers = "elements-as-numbers", ElementsAsNumbers::read;
    any_length: AnyLength = "any-length", AnyLength::read;
    omitted_and_instance_conditions: bool = "omitted-and-instance-conditions", yes_or_no;
    address_of_program: bool = "address-of-program", yes_or_no;
    pointers_in_move: PointersInMove = "pointers-in-move", PointersInMove::read;
    commas_in_subscripts: CommasInSubscripts = "commas-in-subscripts", CommasInSubscripts::read;
    concatenation: Concatenation = "concatenation", Concatenation::read;
    z_and_h_literals: bool = "z-and-h-literals", yes_or_no;
    c_and_o_literals: bool = "c-and-o-literals", yes_or_no;
    arith_extend_in_floating_point: bool = "arith-extend-in-floating-point", yes_or_no;
    currency_sign: CurrencySign = "currency-sign", CurrencySign::read;
    floating_pictures: bool = "floating-pictures", yes_or_no;
    level_78_lengths_and_dates: bool = "level-78-lengths-and-dates", yes_or_no;
    open_esql_types: bool = "open-esql-types", yes_or_no;
    ms_comp_0_digits: u32 = "ms-comp-0-digits", digits;
    long_numbers_need_intlevel: bool = "long-numbers-need-intlevel", yes_or_no;
    colons: Colons = "colons", Colons::read;
    line_endings: Whose = "line-endings", Whose::read;
    dbcs_items: bool = "dbcs-items", yes_or_no;
    quoted_nchar_literals: bool = "quoted-nchar-literals", yes_or_no;
    nchar_figurative_constants: bool = "nchar-figurative-constants", yes_or_no;
    rm_file_statuses_told: bool = "rm-file-statuses-told", yes_or_no;
    unlock_statement: bool = "unlock-statement", yes_or_no;
    exhibit_statement: bool = "exhibit-statement", yes_or_no;
    cics_options_of_enterprise_developer: bool = "cics-options-of-enterprise-developer", yes_or_no;
    fill_character: bool = "fill-character", yes_or_no;
    index_bytes_untold: bool = "index-bytes-untold", yes_or_no;
    when_compiled_register: bool = "when-compiled-register", yes_or_no;
    picture_symbol_in_numval: PictureSymbol = "picture-symbol-in-numval", PictureSymbol::read;
    length_of_dbcs: bool = "length-of-dbcs", yes_or_no;
    trim: Trim = "trim", Trim::read;
    condition_names_as_operands: ConditionNames = "condition-names-as-operands", ConditionNames::read;
    operands_in_parentheses: InParentheses = "operands-in-parentheses", InParentheses::read;
    json_and_xml_of_micro_focus: bool = "json-and-xml-of-micro-focus", yes_or_no;
    string_receivers: StringReceivers = "string-receivers", StringReceivers::read;
    file_forms_of_micro_focus: bool = "file-forms-of-micro-focus", yes_or_no;
    unused_half: UnusedHalf = "unused-half-byte", UnusedHalf::read;
    repeated_parameters: RepeatedParameters = "repeated-parameters", RepeatedParameters::read;
    most_parameters: Option<u32> = "most-parameters", most;
    call_program: CallProgram = "call-program", CallProgram::read;
    chain: Chain = "chain", Chain::read;
    user_functions: bool = "user-functions", yes_or_no;
    user_functions_with_entcobol: bool = "user-functions-with-entcobol", yes_or_no;
    ssrange_2_checks_parts: bool = "ssrange-2-checks-parts", yes_or_no;
}

/// The values of a file, or of an entry of its `since`, by their keys.
type Values = BTreeMap<String, Value>;

/// The values of `file` at `release`, or its first ones, over those of `under`. `vendor` is the one of the dialect.
fn values(text: &str, at: Option<(&Vendor, &str)>, under: &Values) -> Result<Values, Problem> {
    let document = Document::parse(text).map_err(|e| (e.message().trim().to_string(), e.span()))?;
    check_format(document.get("format"), "a file of a dialect", releases::FORMAT)?;
    let named = document.get("vendor");
    if named.is_some() != document.contains_key("since") {
        return Err(("a file has vendor and since together".into(), named.or(document.get("since")).and_then(Item::span)));
    }
    let read = |item: &Item, of: &str| -> Result<Values, Problem> {
        let mut all = Values::new();
        for (key, item) in releases::table(item, of)?.iter().filter(|(k, _)| !["format", "vendor", "since"].contains(k)) {
            let value = item.as_value().ok_or_else(|| (format!("{key} must be one value"), item.span()))?;
            check(key, value).map_err(|e| (format!("{key} {e}"), item.span()))?;
            all.insert(key.to_string(), value.clone());
        }
        Ok(all)
    };
    let mut all = under.clone();
    all.extend(read(document.as_item(), "the file")?);
    if let Some(item) = named {
        let vendor = item.as_str().and_then(releases::vendor).ok_or_else(|| ("vendor must be the name of a file of releases".to_string(), item.span()))?;
        // One entry can say another key than the one after it, so each counts by itself.
        for (start, later) in later(vendor, document.as_table(), "the file", |item, of| read(item, &format!("since of {of}")))? {
            let is_there = Since { first: false, later: vec![(start, true)] };
            if at.is_some_and(|(vendor, release)| *is_there.at(vendor, release)) {
                all.extend(later);
            }
        }
    }
    Ok(all)
}

fn load(syntax: Option<&str>) -> Result<OfDialect, RuleError> {
    let (name, version) = syntax.map_or(("", None), taken_apart);
    let own = if name.is_empty() { Some(("none", NONE)) } else { FILES.iter().find(|(n, _)| *n == name).copied() };
    let failed = |file: &str, text: &str, (message, span): Problem| {
        RuleError { file: format!("dialects/{file}.toml"), line: span.map(|s| line_at(text, &s)), message }
    };
    let vendor = releases::vendor(name);
    // A name which is no release says nothing of one, as the dialect alone.
    let release = |vendor: &Vendor, version: &str| {
        // A number is a year, as in ISO:1985, or a level.
        vendor.meant(version).or_else(|| vendor.meant(&format!("LEVEL-{}", version.parse::<u32>().ok()?))).map(|r| r.name)
    };
    let at = vendor.map(|vendor| (vendor, version.and_then(|v| release(vendor, v)).unwrap_or(vendor.latest)));
    let mut all = values(COMMON, None, &Values::new()).map_err(|e| failed("common", COMMON, e))?;
    if let Some((file, text)) = own {
        all = values(text, at, &all).map_err(|e| failed(file, text, e))?;
    }
    if let Some(key) = KEYS.iter().find(|k| !all.contains_key(**k)) {
        return Err(failed("common", COMMON, (format!("{key} must have a value"), None)));
    }
    OfDialect::read(&|key| all[key].clone()).map_err(|message| failed("common", COMMON, (message, None)))
}

/// The name of the dialect, and the version if there is one.
fn taken_apart(syntax: &str) -> (&str, Option<&str>) {
    syntax.split_once(':').map_or((syntax, None), |(name, version)| (name, Some(version)))
}

impl Rules {
    /// The rules of the dialect in whose syntax the program is written, at its release.
    pub fn dialect(&self) -> &'static OfDialect {
        // By the syntax: a run has one or two. They are kept, as the names of the releases are.
        static ALL: Mutex<BTreeMap<Option<String>, &'static OfDialect>> = Mutex::new(BTreeMap::new());
        let mut all = ALL.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(found) = all.get(&self.syntax) {
            return found;
        }
        // A built-in file which cannot be read is a defect of Cobaltite: the tests read them all.
        let read: &'static OfDialect = Box::leak(Box::new(load(self.syntax.as_deref()).unwrap_or_else(|e| panic!("{e}"))));
        all.insert(self.syntax.clone(), read);
        read
    }

    /// The name of the dialect, empty without one, and its version: for a text which cites the pages of one. What is done
    /// is a rule, see [`Rules::dialect`].
    pub fn dialect_for_texts(&self) -> (&str, Option<&str>) {
        self.syntax.as_deref().map_or(("", None), taken_apart)
    }

    /// The dialect and its version as a message writes them: `RM`, `MF VC-9.0`. To be shown, not to be asked for.
    pub fn written_for_texts(&self) -> String {
        self.syntax.as_deref().map_or("no dialect".into(), |s| s.replacen(':', " ", 1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wrong(text: &str) -> (String, Option<u32>) {
        let (message, span) = values(text, None, &Values::new()).expect_err(text);
        (message, span.map(|s| line_at(text, &s)))
    }

    #[test]
    fn mistakes_in_a_file_of_a_dialect_are_told_with_their_line() {
        for (text, message, line) in [
            ("trim = 'sides'\n", "a file of a dialect must say which format it has: format = 1", None),
            ("format = 1\ntrims = 'sides'\n", "trims is not a rule", Some(2)),
            ("format = 1\ntrim = 'side'\n", "trim must be one of \"sides\", \"characters\"", Some(2)),
            ("format = 1\nentry-points = 1\n", "entry-points must be true or false", Some(2)),
            ("format = 1\nms-comp-0-digits = 0\n", "ms-comp-0-digits must be a number of digits", Some(2)),
            ("format = 1\nvendor = 'MF'\n", "a file has vendor and since together", Some(2)),
            ("format = 1\nvendor = 'GC'\n[since.'3.2']\ntrim = 'sides'\n", "vendor must be the name of a file of releases", Some(2)),
            ("format = 1\nvendor = 'MF'\n[since.'NE-3.0']\ntrim = 1\n", "trim must be one of \"sides\", \"characters\"", Some(4)),
        ] {
            assert_eq!(wrong(text), (message.to_string(), line), "{text}");
        }
    }

    #[test]
    fn common_has_every_rule_and_each_file_has_only_what_differs() {
        let common = values(COMMON, None, &Values::new()).unwrap();
        assert_eq!(common.keys().map(String::as_str).collect::<Vec<_>>(), { let mut all = KEYS.to_vec(); all.sort(); all });
        for (name, text) in FILES.iter().chain([&("none", NONE)]) {
            let own = values(text, None, &Values::new()).unwrap();
            let same: Vec<&String> = own.iter().filter(|(k, v)| common[*k].to_string().trim() == v.to_string().trim()).map(|(k, _)| k).collect();
            assert!(same.is_empty(), "{name}: {same:?}");
        }
    }
}
