//! The IDs of the diagnostics of `check`, `run` and `test` (docs/json.md, "IDs"): `<tool>.<group>.<name>`,
//! lowercase, with `-` in names. Tools match diagnostics by them, so an ID is kept once given, and one
//! which goes away is not used again. The linter has `lint.*`; these do not overlap.
//!
//! [`ALL`] is the table, in the order of docs/json.md; tests keep it, the code and the docs equal.

macro_rules! ids {
    ($($name:ident = $id:literal, $what:literal;)*) => {
        $(#[doc = $what] pub const $name: &str = $id;)*
        /// Each ID with what it is about, as docs/json.md has it.
        pub const ALL: &[(&str, &str)] = &[$(($id, $what)),*];
    };
}

ids! {
    // What the parser and the preprocessor tell.
    SYNTAX_ERROR = "check.syntax.error", "an error of the parser";
    SYNTAX_WARNING = "check.syntax.warning", "a warning of the parser";
    SYNTAX_UNPARSABLE = "check.syntax.unparsable", "the file could not be parsed";
    SYNTAX_SKIPPED = "check.syntax.skipped", "a clause which the grammar does not know, and skips";
    PREPROCESSING = "check.preprocessing.problem", "a problem of the preprocessor, such as a missing copybook";
    DIALECT_STRICT = "check.dialect.strict", "syntax which the dialect does not have (--strict)";

    // Names.
    NAMES_UNDEFINED = "check.names.undefined", "a name which is not defined";
    NAMES_NO_PROCEDURE = "check.names.no-procedure", "a section or paragraph which is not there";
    NAMES_AMBIGUOUS = "check.names.ambiguous", "a name with several definitions";
    NAMES_ALL_OF_ITEM = "check.names.all-of-item", "ALL with a data item, not a symbolic character";
    NAMES_TYPE_AS_ITEM = "check.names.type-as-item", "a type where a data item is wanted";

    // Qualification and literals.
    QUALIFICATION_METHOD = "check.qualification.method", "`::` of NetCOBOL, which is an in-line method invocation";
    QUALIFICATION_LEVEL = "check.qualification.level", "qualification with `::` which the level of Micro Focus does not have";
    QUALIFICATION_FLAG = "check.qualification.flag", "qualification with `::` which FLAG and FLAGAS refuse";
    QUALIFICATION_SUBSCRIPTS = "check.qualification.subscripts", "more subscripts in a qualification than tables";
    LITERALS_OCTAL = "check.literals.octal", "an octal literal of HP COBOL";

    // Pointer dereferencing of Micro Focus (`::`, DATA AT).
    DEREFERENCE_LEVEL = "check.dereference.level", "pointer dereferencing which the level of Micro Focus does not have";
    DEREFERENCE_FLAG = "check.dereference.flag", "pointer dereferencing which FLAG and FLAGAS refuse";
    DEREFERENCE_NOT_POINTER = "check.dereference.not-pointer", "an item which is no pointer where its address is read";
    DEREFERENCE_NO_TYPEDEF = "check.dereference.no-typedef", "AS with a TYPEDEF which is not in the program";
    DEREFERENCE_POINTER_TYPEDEF = "check.dereference.pointer-typedef", "a pointer which is TO a TYPEDEF which is not there";
    DEREFERENCE_OUTER_TYPEDEF = "check.dereference.outer-typedef", "the TYPEDEF of a pointer is of the program which contains this one, which is not supported";
    DEREFERENCE_UNTYPED = "check.dereference.untyped", "a pointer which has to be typed";
    DEREFERENCE_NOT_IN_RECORD = "check.dereference.not-in-record", "a name which is not in the TYPEDEF at the address";
    DEREFERENCE_UNTYPED_DATA = "check.dereference.untyped-data", "DATA at the address in an untyped pointer, which is not supported";
    DEREFERENCE_TYPES = "check.dereference.types", "a pointer to one type assigned to a pointer to another";
    DEREFERENCE_SUBSCRIPTS = "check.dereference.subscripts", "subscripts on the pointer before `::`";

    // Data descriptions.
    DATA_NO_LEVEL_01 = "check.data.no-level-01", "an item of a level below 01 without an item of level 01";
    DATA_NO_CD = "check.data.no-cd", "a record of the communication section without a CD";
    DATA_CD_NAMES = "check.data.cd-names", "more names in a CD than it has fields";
    DATA_NO_CONDITION_ITEM = "check.data.no-condition-item", "a level 88 without an item";
    DATA_REDEFINES = "check.data.redefines", "REDEFINES of what is not an earlier item at the same level";
    DATA_RENAMES_RECORD = "check.data.renames-record", "RENAMES of a whole record";
    DATA_RENAMES = "check.data.renames", "RENAMES of what is not in the record";
    DATA_VARYING = "check.data.varying", "VARYING of Pro*COBOL with a picture which is not alphanumeric";
    DATA_XD = "check.data.xd", "a clause which an item of an XD cannot have";
    DATA_PICTURE = "check.data.picture", "a picture string which is wrong or not understood";
    DATA_CURRENCY_SIGN = "check.data.currency-sign", "a CURRENCY SIGN which cannot be one";
    DATA_CURRENCY_SYMBOL = "check.data.currency-symbol", "a currency symbol which cannot be one";
    DATA_CURRENCY_CASE = "check.data.currency-case", "two currency symbols which differ only in case";

    // Types: TYPEDEF, USAGE and TYPE with a type, SAME AS.
    TYPES_TYPEDEF_LEVEL = "check.types.typedef-level", "TYPEDEF of an item which is not of level 01";
    TYPES_TYPEDEF_FILLER = "check.types.typedef-filler", "TYPEDEF without a name";
    TYPES_BESIDE_TYPEDEF = "check.types.beside-typedef", "a clause which cannot be beside TYPEDEF";
    TYPES_VALUE_IN_TYPE = "check.types.value-in-type", "VALUE of an item in a type";
    TYPES_USAGE_ABOVE = "check.types.usage-above", "a type below an item with a USAGE clause";
    TYPES_SEVERAL = "check.types.several", "several types of the same name";
    TYPES_TYPE_CLAUSE = "check.types.type-clause", "TYPE of Micro Focus, which is for .NET or JVM";
    TYPES_REFUSED = "check.types.refused", "what an item which gets all from its type cannot have";
    TYPES_GROUP_LOCAL = "check.types.group-local", "a group TYPEDEF as the type of a local item";

    // Layout.
    LAYOUT_OCCURRENCES = "check.layout.occurrences", "the number of occurrences is not known";
    LAYOUT_LENGTH = "check.layout.length", "the length of an item is not known";
    LAYOUT_ALIGNMENT = "check.layout.alignment", "SYNCHRONIZED, whose alignment depends on compiler settings";
    LAYOUT_BITS = "check.layout.bits", "occurrences which do not start at a byte";

    // VALUE clauses.
    VALUE_NOT_A_NUMBER = "check.value.not-a-number", "a VALUE which is not a number, of a numeric item";
    VALUE_IMPOSSIBLE = "check.value.impossible", "a value of a level 88 which its item cannot have";
    VALUE_UNSIGNED = "check.value.unsigned", "a negative VALUE of an item which is not signed";
    VALUE_EDITED = "check.value.edited", "a number as VALUE of a numeric-edited item";
    VALUE_ALPHABETIC = "check.value.alphabetic", "ZERO as VALUE of an alphabetic item";

    // MOVE, and what is moved implicitly.
    MOVES_KINDS = "check.moves.kinds", "a move between kinds of items which cannot be moved";
    MOVES_LITERAL = "check.moves.literal", "a literal which cannot be moved to the item";
    MOVES_DECIMALS = "check.moves.decimals", "a number with decimals moved where decimals are not taken";
    MOVES_LOSES = "check.moves.loses", "a number which loses its sign, decimals or digits";
    MOVES_TOO_LONG = "check.moves.too-long", "text which does not fit in the item";

    // Arithmetic, comparisons, STRING, INSPECT.
    ARITHMETIC_NOT_NUMERIC = "check.arithmetic.not-numeric", "what is not a number in arithmetic";
    ARITHMETIC_POINTER = "check.arithmetic.pointer", "arithmetic with a pointer";
    ARITHMETIC_NOT_INTEGER = "check.arithmetic.not-integer", "what is not an integer where one is needed";
    COMPARE_KINDS = "check.compare.kinds", "a comparison of kinds of items which cannot be compared";
    COMPARE_NEVER_EQUAL = "check.compare.never-equal", "an item which can never be equal to the value";
    STRING_OPERAND = "check.string.operand", "an item which cannot be used in STRING";
    INSPECT_LENGTHS = "check.inspect.lengths", "operands of INSPECT which have to be of the same length";

    // Subscripts and reference modification.
    SUBSCRIPTS_NOT_TABLE = "check.subscripts.not-table", "subscripts of an item which is not in a table";
    SUBSCRIPTS_COUNT = "check.subscripts.count", "not as many subscripts as tables";
    SUBSCRIPTS_RANGE = "check.subscripts.range", "a subscript beyond the occurrences";
    REFERENCE_ZERO = "check.reference.zero", "reference modification with the length 0";
    REFERENCE_RANGE = "check.reference.range", "reference modification beyond the item";

    // Parameterized sections of Micro Focus.
    SECTIONS_DEFAULT_BY_VALUE = "check.sections.default-by-value", "a parameter with a default value which is not BY VALUE";
    SECTIONS_DEFAULT_ORDER = "check.sections.default-order", "a parameter without a default value after one with one";
    SECTIONS_PERFORM_PARAGRAPH = "check.sections.perform-paragraph", "PERFORM of a paragraph in a parameterized section";
    SECTIONS_TYPEDEF = "check.sections.typedef", "an argument of another TYPEDEF than the parameter BY REFERENCE";
    SECTIONS_DEFINITION = "check.sections.definition", "an argument of another definition than the parameter BY REFERENCE";
    SECTIONS_ARGUMENTS = "check.sections.arguments", "more arguments than parameters";
    SECTIONS_MISSING = "check.sections.missing", "a parameter without a default value and without an argument";
    SECTIONS_BY_CONTENT = "check.sections.by-content", "BY CONTENT for a parameter which is not BY REFERENCE";

    // Flow of control, and values.
    FLOW_PROCEDURE = "check.flow.procedure", "a section or paragraph which is never executed";
    FLOW_STATEMENT = "check.flow.statement", "a statement which is never executed";
    VALUES_UNUSED = "check.values.unused", "a value which is never used";
    VALUES_MISSING = "check.values.missing", "an item which is used without a value";

    // Calls between programs.
    CALLS_UNKNOWN = "check.calls.unknown", "a call of which the programs are not known";
    CALLS_ARGUMENTS = "check.calls.arguments", "more arguments than parameters";
    CALLS_MISSING = "check.calls.missing", "a parameter which is used, but not given or OMITTED";
    CALLS_PASSING = "check.calls.passing", "BY VALUE where BY REFERENCE is expected, or the other way";
    CALLS_SIZE = "check.calls.size", "an argument which is shorter than the parameter";
    CALLS_NUMBERS = "check.calls.numbers", "an argument whose number differs in form, decimals or byte order from the parameter";
    CALLS_LITERAL = "check.calls.literal", "a numeric literal as an argument which the compiler does not pass so";

    // CICS.
    CICS_DATALENGTH = "check.cics.datalength", "DATALENGTH more than the COMMAREA has";
    CICS_ROOM = "check.cics.room", "more data than the program which gets it has room for";
    CICS_NO_COMMAREA_USED = "check.cics.unused-commarea", "a COMMAREA for a program which does not use DFHCOMMAREA";
    CICS_NO_COMMAREA = "check.cics.no-commarea", "no COMMAREA for a program which uses DFHCOMMAREA";
    CICS_COMMAREA_SIZE = "check.cics.commarea-size", "a COMMAREA of another length than DFHCOMMAREA";

    // Pro*COBOL.
    ORACLE_IFDEF = "check.oracle.ifdef", "EXEC ORACLE IFDEF of a symbol which is not defined";
    ORACLE_HOST_TABLES = "check.oracle.host-tables", "host tables and host variables which are not tables in VALUES";

    // What is not supported.
    UNSUPPORTED = "check.unsupported.feature", "what Cobaltite does not support, or the rules do not tell";

    // Of run and test only.
    RUN_NOT_EXECUTABLE = "run.program.not-executable", "what the sources have which cannot be executed";
    RUN_INHERITED_DATA = "run.program.inherited-data", "data of a class which cannot be inherited";
    RUN_ASSUMED = "run.rules.assumed", "rules which what the program does depends on, and which are only assumed";
    RUN_UNUSED = "run.input.unused", "what the description of the input has, and the program did not need";
}

#[cfg(test)]
mod tests {
    use super::ALL;

    /// Unique, of the form `<tool>.<group>.<name>`, and each used by the code (docs/json.md, "IDs").
    #[test]
    fn ids_are_unique_well_formed_and_used() {
        let mut seen = std::collections::HashSet::new();
        for (id, what) in ALL {
            assert!(seen.insert(*id), "{id} twice");
            let parts: Vec<&str> = id.split('.').collect();
            let word = |w: &str| !w.is_empty() && w.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
            assert!(parts.len() == 3 && matches!(parts[0], "check" | "run") && parts.iter().all(|p| word(p)), "{id}");
            assert!(!what.is_empty(), "{id}");
        }
        // The constants as the code names them: ids::NAME, in this crate or in cobaltite-cli.
        let source = include_str!("ids.rs");
        let names: Vec<&str> = source.lines().filter_map(|l| l.trim().split_once(" = \"").map(|(n, _)| n)).collect();
        assert_eq!(names.len(), ALL.len());
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut code = String::new();
        for folder in [root.join("src"), root.join("../../apps/cobaltite-cli/src")] {
            for entry in std::fs::read_dir(&folder).unwrap() {
                let path = entry.unwrap().path();
                if path.extension().is_some_and(|e| e == "rs") && path.file_name() != Some("ids.rs".as_ref()) {
                    code.push_str(&std::fs::read_to_string(&path).unwrap());
                }
            }
        }
        for name in names {
            let used = code.match_indices(name).any(|(at, _)| {
                let after = code[at + name.len()..].chars().next();
                code[..at].ends_with("ids::") && !after.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
            });
            assert!(used, "ids::{name} is not used");
        }
    }
}
