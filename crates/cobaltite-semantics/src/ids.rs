//! The IDs of the diagnostics of `check`, `run` and `test` (docs/using/json.md, "IDs"): `<tool>.<group>.<name>`,
//! lowercase, with `-` in names. Tools match diagnostics by them, so an ID is kept once given, and one
//! which goes away is not used again. The linter has `lint.*`; these do not overlap.
//!
//! [`ALL`] is the table, in the order of docs/using/json.md; tests keep it, the code and the docs equal.

macro_rules! ids {
    ($($name:ident = $id:literal, $what:literal;)*) => {
        $(#[doc = $what] pub const $name: &str = $id;)*
        /// Each ID with what it is about, as docs/using/json.md has it.
        pub const ALL: &[(&str, &str)] = &[$(($id, $what)),*];
    };
}

ids! {
    // What the parser and the preprocessor tell.
    SYNTAX_ERROR = "check.syntax.error", "an error of the parser";
    SYNTAX_WARNING = "check.syntax.warning", "a warning of the parser, such as a reserved word of Micro Focus 9.0 used as a name";
    SYNTAX_UNPARSABLE = "check.syntax.unparsable", "the file could not be parsed";
    SYNTAX_COPYBOOK_PART = "check.syntax.copybook-part", "a copybook which cannot be read alone, as it is a part of an entry or a statement, or has a mistake";
    SYNTAX_SKIPPED = "check.syntax.skipped", "a clause which the grammar does not know, and skips";
    SYNTAX_NOT_UNDERSTOOD = "check.syntax.not-understood", "text of a data entry which the grammar does not know, and skips";
    SYNTAX_TEXT_BEHIND_COMMENT = "check.syntax.text-behind-comment", "text behind the comment-entry of AUTHOR and its like which is neither comment, as it begins in area A or on a line of its own in free format, nor a header";
    PREPROCESSING = "check.preprocessing.problem", "a problem of the preprocessor, such as a missing copybook";
    ENCODING_BYTES = "check.encoding.bytes", "bytes of a source, copybook or member which are no character of its encoding";
    SOURCE_LONE_CR = "check.source.lone-cr", "a CR which ends no line, with text after it on its line";
    DIALECT_STRICT = "check.dialect.strict", "syntax which the dialect does not have (--strict)";
    DIALECT_STORAGE = "check.dialect.storage-unchecked", "a version of the dialect at which its storage rules are not known to hold; check goes on with them";
    DIALECT_PATCH = "check.dialect.patch-unlisted", "a patch of the dialect which is not listed, taken as the release before it";
    DIALECT_COBCPY = "check.dialect.cobcpy-replaced", "COBCPY of the directives from outside the source, which counts in place of the folders given";
    ENCODING_ENVIRONMENT = "check.encoding.environment-disagrees", "COBALTITE_ENCODING is not the encoding which the cobaltite.toml gives a file; the file is read in that of the cobaltite.toml";

    // Which programs a source has.
    PROGRAM_NONE = "check.program.none", "a source in which no program is found, nor a class or another source unit";
    PROGRAM_LOST_TEXT = "check.program.lost-text", "divisions of Micro Focus before the header of the program or class they are for, which are a program of their own that does nothing";
    PROGRAM_NOT_EXECUTED = "check.program.not-executed", "text without a PROGRAM-ID which is no program, or a program of sentences alone, which are not executed";
    PROGRAM_LOST_HEADER = "check.program.lost-header", "a header in a comment of the Identification Division which the program lacks elsewhere, or a comment behind the program name where it has no Procedure Division";
    PROGRAM_DOES_NOTHING = "check.program.does-nothing", "a program of Micro Focus without a Procedure Division which has no name, or contains or precedes another one";

    // Names.
    NAMES_UNDEFINED = "check.names.undefined", "a name which is not defined";
    NAMES_NO_PROCEDURE = "check.names.no-procedure", "a section or paragraph which is not there";
    NAMES_AMBIGUOUS = "check.names.ambiguous", "a name with several definitions";
    NAMES_ALL_OF_ITEM = "check.names.all-of-item", "ALL with a data item, not a symbolic character";
    NAMES_TYPE_AS_ITEM = "check.names.type-as-item", "a type where a data item is wanted";
    NAMES_PREXML = "check.names.prexml", "a name beginning PREXML--, which the XML preprocessor of Micro Focus keeps for itself";
    NAMES_NUMBER_SIGN = "check.names.number-sign", "a name of Micro Focus with # after its first character";

    // Qualification and literals.
    QUALIFICATION_METHOD = "check.qualification.method", "`::` of NetCOBOL, which is an in-line method invocation";
    QUALIFICATION_LEVEL = "check.qualification.level", "qualification with `::` which the level of Micro Focus does not have";
    QUALIFICATION_FLAG = "check.qualification.flag", "qualification with `::` which FLAG and FLAGAS refuse";
    QUALIFICATION_SUBSCRIPTS = "check.qualification.subscripts", "more subscripts in a qualification than tables";
    LITERALS_HEXADECIMAL = "check.literals.hexadecimal", "a hexadecimal literal which has none, or other characters than hexadecimal digits, or an odd number of them where the dialect does not take it";
    LITERALS_OCTAL = "check.literals.octal", "an octal literal, of HP COBOL or of Micro Focus";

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
    DATA_REDEFINES = "check.data.redefines", "REDEFINES of what is not an earlier item at the same level, or has other storage behind it";
    DATA_LEVEL_78 = "check.data.level-78", "a level 78 which is used before its entry, or measures an item which comes later or is not complete";
    DATA_CONSTANT_ITEM = "check.data.constant-item", "CONSTANT of an item which cannot have it, or an item with it which could be changed";
    DATA_VALUE_PLACE = "check.data.value-place", "VALUE of an item which redefines another, or is in one which does, in a group with a VALUE, or in an EXTERNAL record";
    DATA_EXTERNAL_PLACE = "check.data.external-place", "EXTERNAL of an item which is not of level 01 of the Working-Storage Section, has no name, or has REDEFINES or THREAD-LOCAL";
    DATA_RENAMES_RECORD = "check.data.renames-record", "RENAMES of a whole record";
    DATA_RENAMES = "check.data.renames", "RENAMES of what is not in the record";
    DATA_VARYING = "check.data.varying", "VARYING of Pro*COBOL with a picture which is not alphanumeric";
    DATA_XD = "check.data.xd", "a clause which an item of an XD cannot have";
    DATA_XD_CONSTANT = "check.data.xd-constant", "a level 78 of an XD used outside it, or one used in an XD which does not describe it";
    DATA_PICTURE = "check.data.picture", "a picture string which is wrong or not understood, or a PICTURE clause of a group";
    DATA_CURRENCY_SIGN = "check.data.currency-sign", "a CURRENCY SIGN which cannot be one";
    DATA_CURRENCY_SYMBOL = "check.data.currency-symbol", "a currency symbol which cannot be one";
    DATA_CURRENCY_CASE = "check.data.currency-case", "two currency symbols which differ only in case";
    DATA_BWZ_STAR = "check.data.bwz-star", "BLANK WHEN ZERO of a picture with * under NOBWZSTAR";
    DATA_BLANK_WHEN_ZERO = "check.data.blank-when-zero", "BLANK WHEN ZERO of a group, but not of one on the screen of Micro Focus, or of an item which is not an unsigned number of USAGE DISPLAY nor numeric-edited";
    DATA_JUSTIFIED = "check.data.justified", "JUSTIFIED of an external floating-point item (HRLHLHPDF40B, HRLHLHPDF40G)";
    DATA_EXTERNAL_NAME = "check.data.external-name", "two EXTERNAL entries of a program with the same external name";

    // Types: TYPEDEF, USAGE and TYPE with a type, SAME AS.
    TYPES_TYPEDEF_LEVEL = "check.types.typedef-level", "TYPEDEF of an item which is not of level 01 or 77";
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
    LAYOUT_RETURN_CODE = "check.layout.return-code", "RETURN-CODE shown or moved to characters, where it is not known whether it has 4 or 8 bytes";
    LAYOUT_ALIGNMENT = "check.layout.alignment", "SYNCHRONIZED, whose alignment depends on compiler settings";
    LAYOUT_BITS = "check.layout.bits", "occurrences which do not start at a byte";
    LAYOUT_BOOLEAN = "check.layout.boolean", "a boolean data item and a variable-length table in a record with ODOSLIDE";
    LAYOUT_COUNT_ITEM = "check.layout.count-item", "the item of OCCURS DEPENDING ON after a variable-length table, or in the record of its own from the table on";

    // VALUE clauses.
    VALUE_NOT_A_NUMBER = "check.value.not-a-number", "a VALUE which is not a number, of a numeric item";
    VALUE_UNSIGNED = "check.value.unsigned", "a negative VALUE of an item which is not signed";
    VALUE_EDITED = "check.value.edited", "a number as VALUE of a numeric-edited item";
    VALUE_NO_LITERAL = "check.value.no-literal", "a VALUE of a condition-name which is no literal nor constant";
    VALUE_ALPHABETIC = "check.value.alphabetic", "ZERO as VALUE of an alphabetic item";

    // MOVE, and what is moved implicitly.
    MOVES_KINDS = "check.moves.kinds", "a move between kinds of items which cannot be moved";
    MOVES_LITERAL = "check.moves.literal", "a literal which cannot be moved to the item";
    MOVES_NOT_INTEGER = "check.moves.not-integer", "a text literal which does not represent an integer, moved to a number, which gets zero";
    MOVES_DECIMALS = "check.moves.decimals", "a number with decimals moved where decimals are not taken";

    // Any statement with a sender and a receiver.
    STORAGE_SHARED = "check.storage.shared", "a statement which reads one operand and changes another one that shares storage with it; on IBM only, also `INSPECT TALLYING` whose inspected item shares storage with a text after `BEFORE` or `AFTER` (identifier-4), even though neither is changed (Enterprise COBOL 6.4 Language Reference, PDF p. 387)";

    // Arithmetic, comparisons, STRING, INSPECT.
    ARITHMETIC_NOT_NUMERIC = "check.arithmetic.not-numeric", "what is not a number in arithmetic";
    ARITHMETIC_NOT_INTEGER = "check.arithmetic.not-integer", "what is not an integer where one is needed";
    COMPARE_KINDS = "check.compare.kinds", "a comparison of kinds of items which cannot be compared";
    STRING_OPERAND = "check.string.operand", "an item which cannot be used in STRING";
    STRING_RECEIVER = "check.string.receiver", "a group as the target of STRING";
    STRING_POINTER = "check.string.pointer", "a POINTER of STRING or UNSTRING which cannot hold 1 more than the size of the text";
    STRING_DELIMITED = "check.string.delimited", "DELIMITER IN or COUNT IN of an UNSTRING without DELIMITED BY";
    STRING_PART = "check.string.part", "reference modification of the target of STRING or of what UNSTRING takes apart";
    STRING_ARGUMENT = "check.string.argument", "a number as the argument of REVERSE, UPPER-CASE, LOWER-CASE or TRIM";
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

    // Calls between programs.
    CALLS_MISSING = "check.calls.missing", "a parameter which is used, but not given or OMITTED";
    CALLS_PASSING = "check.calls.passing", "BY VALUE where BY REFERENCE is expected, or the other way";
    CALLS_SIZE = "check.calls.size", "an argument which is shorter than the parameter";
    CALLS_PARAMETER = "check.calls.parameter", "a parameter which is an item of another program, so that what is done with its argument is not known";
    CALLS_NUMBERS = "check.calls.numbers", "an argument whose number differs in form, decimals or byte order from the parameter";
    CALLS_ROUTINE = "check.calls.routine", "a call of a routine of the library of the compiler which its page does not allow";
    CALLS_LITERAL = "check.calls.literal", "a constant as an argument which the compiler does not take or pass so";
    CALLS_CHAIN = "check.calls.chain", "a CHAIN whose program or parameters the statement cannot have, which ends a run that gets there";

    // Functions of the user, of Micro Focus.
    FUNCTIONS_NAME = "check.functions.name", "a function of the source which REPOSITORY does not name, or which is defined behind its reference";
    FUNCTIONS_HEADER = "check.functions.header", "the header of a function without RETURNING, or with a returning item which its page does not allow";
    FUNCTIONS_ARGUMENT = "check.functions.argument", "an argument of a function which does not fit its parameter";
    FUNCTIONS_PLACE = "check.functions.place", "a function as a receiver, or EXIT FUNCTION outside a function";

    // Files.
    FILES_XML_PHRASE = "check.files.xml-phrase", "AT END or INVALID KEY of READ or WRITE for an XML file of Micro Focus";
    FILES_ID_OVERRIDES = "check.files.file-id", "a file whose name in ASSIGN is overridden by VALUE OF FILE-ID of Micro Focus";
    SORT_PLACE = "check.sort.place", "SORT or MERGE of a file in the declaratives or in a procedure of a SORT or MERGE";
    SORT_REPEATED = "check.sort.repeated", "a file which MERGE names twice";

    // Objects.
    OBJECTS_INVOKED = "check.objects.invoked", "a verb-signature of INVOKED without one of <OBJECT>, <SELF> and <THIS>, or with more than one";
    OBJECTS_INVOKED_PLACE = "check.objects.invoked-place", "INVOKED in the PROCEDURE DIVISION header of a unit which is neither a method of an external class nor a call prototype";
    OBJECTS_INHERITED_DATA = "check.objects.inherited-data", "data which a class gets by WITH DATA and which is not known, as the source of the other class was not found, or cannot be inherited, or of whose source only the branches for one platform were read";

    // CICS.
    CICS_COMMAREA_SIZE = "check.cics.commarea-size", "a COMMAREA of another length than DFHCOMMAREA";

    // Pro*COBOL and other embedded SQL.
    SQL_SQLCA_NOT_FILLED = "check.sql.sqlca-not-filled", "the SQLCA moved as a whole or passed on, in which fields are not filled or can be not known";

    // What is not supported.
    UNSUPPORTED = "check.unsupported.feature", "what Cobaltite does not support, or the rules do not tell";

    // Of check --for only.
    RUN_NAME_LETTERS = "run.program.letters", "a CALL, CANCEL, SET ... TO ENTRY or ADDRESS OF PROGRAM which finds a program only by one reading of a name without quotation marks, with CASE";
    RUN_SHARED_NAME = "run.program.shared-name", "a CALL, CANCEL, SET ... TO ENTRY or ADDRESS OF PROGRAM of a name which several programs or entry points have";

    // Of run and test only.
    RUN_NOT_EXECUTABLE = "run.program.not-executable", "what the sources have which cannot be executed";
    RUN_INHERITED_DATA = "run.program.inherited-data", "data of a class which cannot be inherited";
    RUN_ASSUMED = "run.rules.assumed", "rules which what the program does depends on, and which are only assumed";
    RUN_LIBRARY = "run.call.library-routine", "a CALL, SET ... TO ENTRY or ADDRESS OF PROGRAM of a routine of the library of the compiler which Cobaltite does not have";
    RUN_NOT_GIVEN = "run.program.not-given", "ADDRESS OF PROGRAM of a program which was not given, so that its value is NULL";
    RUN_ROUTINE_ADDRESS = "run.program.routine-address", "SET ... TO ENTRY of a routine of the run-time system, such as MQCONN, which no pointer can call, so that a CALL of this address ends the run";
    RUN_UNUSED = "run.input.unused", "what the description of the input has, and the program did not need";
    RUN_UNDEFINED_BYTES = "run.data.undefined-bytes", "a use of bytes which READ of a shorter record or ACCEPT ... FROM ENVIRONMENT left undefined and INITIALIZE passed over, or of LOCAL-STORAGE which has no value in this call";
    RUN_SQLDA_ORDER = "run.sql.sqlda-order", "an item or an indicator behind an SQLDA of OpenESQL or Db2 whose bytes are taken in the other order, as SQLTYPE is for another USAGE";
    RUN_NOT_DONE = "run.sql.not-done", "what an SQL statement asked for beside its result, and was not done, as a trace";
}

#[cfg(test)]
mod tests {
    use super::ALL;

    /// Unique, of the form `<tool>.<group>.<name>`, and each used by the code (docs/using/json.md, "IDs").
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
