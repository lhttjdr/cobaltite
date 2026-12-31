use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Handle to a parse kept alive by the backend (for XPath queries etc.).
pub type ParseId = u64;

// ---------------------------------------------------------------------------
// Settings
// ---------------------------------------------------------------------------

/// COBOL reference format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SourceFormat {
    #[default]
    Fixed,
    Free,
    Variable,
    /// HP NonStop (Tandem): the indicator is in column 1.
    Tandem,
    /// Let the backend guess the format from the source text.
    Auto,
}

/// The compiler whose rules apply, for what the syntax does not tell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Dialect {
    /// IBM Enterprise COBOL for z/OS.
    #[default]
    Ibm,
    /// Micro Focus.
    Mf,
    /// Fujitsu NetCOBOL, 32-bit.
    Fujitsu,
    Fujitsu64,
    /// Hitachi COBOL2002, 32-bit.
    Hitachi,
    Hitachi64,
    /// GnuCOBOL, 64-bit.
    Gc,
    /// The COBOL 85 standard, with the storage of GnuCOBOL.
    #[serde(rename = "iso:1985")]
    Iso1985,
    /// RM/COBOL 12.
    Rm,
}

/// The SQL precompiler the sources are written for, which brings copybooks
/// of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SqlPrecompiler {
    #[default]
    None,
    /// Pro*COBOL.
    Oracle,
    /// That of Db2 for z/OS.
    Db2,
    /// That of Hitachi HiRDB.
    HiRdb,
    /// OpenESQL of Micro Focus: `openesql`.
    OpenEsql,
}

/// Which control block of Dialog System of Micro Focus programs get by `COPY "DS-CNTRL.MF"`
/// if the project does not have it. There are two with this name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum DialogSystem {
    /// By the names which a program uses.
    #[default]
    ByNames,
    /// That for graphical screens.
    Graphical,
    /// That for character mode.
    Character,
}

/// A user-defined column of the batch overview table, filled by evaluating
/// an XPath expression on each parse tree (Java: `koopa.customColumn.*`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomColumn {
    pub title: String,
    pub xpath: String,
}

/// All parser settings exposed by the GUI. Mirrors the Swing
/// "Parser settings" menu and its dialogs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ParserSettings {
    pub format: SourceFormat,
    pub preprocessing: bool,
    pub copybook_paths: Vec<String>,
    /// The folders of COBCPY, in their order, which Micro Focus and GnuCOBOL look in for copybooks
    /// after the copybook paths (see `Dialect::copy_later` of cobaltite-grammars); an empty one is
    /// the current folder of the compiler. The environment of this process is not read: COBCPY is
    /// given here, by `--cobcpy` or by `cobcpy` in `[copybooks]` of the project.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cobcpy: Vec<String>,
    /// Extensions (without dot, case-insensitive) of COBOL source files.
    pub source_extensions: Vec<String>,
    /// Extensions (without dot, case-insensitive) of copybooks, where the project or the command
    /// line sets them; `None` for [`DEFAULT_COPYBOOK_EXTENSIONS`] (see
    /// [`ParserSettings::copybook_extensions_or_default`]). Only a list which is set is that of
    /// `-ext` of GnuCOBOL, which it tries before its own.
    pub copybook_extensions: Option<Vec<String>>,
    /// Maximum length of a COBOL word for the parser; 0, the default, for none, as the limit
    /// of each dialect is checked after parsing (31 in Java; 63 since ISO 2023).
    pub cobol_word_length: i32,
    /// Allow extra characters in COBOL words inside copybooks.
    pub extended_word_chars_in_copybooks: bool,
    /// The extra characters allowed when the above is set.
    pub extended_word_chars: String,
    /// Line ending choices, encoded as in Java `LineEndings`:
    /// comma-separated choices of dash-separated char codes,
    /// e.g. `"13-10,13,10"`. The default, `"13-10,10"` and not sticky, is that of COBOL source
    /// (`cobaltite_core::sources::line_endings::cobol_source`, T0411).
    pub line_endings: String,
    pub sticky_line_endings: bool,
    pub tab_length: u32,
    /// Explicit tab stops, ascending: the number of columns before each, so 7
    /// is column 8. After the last one, or without any, every `tab_length`.
    pub tab_stops: Vec<u32>,
    /// Extra XPath columns in the batch overview.
    pub custom_columns: Vec<CustomColumn>,
    /// Evaluate XPath queries the way the Java Koopa (Jaxen) did, quirks
    /// included, instead of following the XPath 1.0 recommendation. A
    /// parse's queries use the value in effect when the file was parsed.
    pub java_xpath: bool,
    /// Folder with `.kg` grammar files (`Cobol.kg`, `SQL.kg`, ...) replacing
    /// the built-in grammars of the same name; empty for the built-in ones.
    /// Lets users edit grammars without recompiling.
    pub grammar_dir: String,
    /// Whose rules apply, such as those for record layouts.
    pub dialect: Dialect,
    /// Rules to use instead of those of `dialect`: names of built-in ones and
    /// paths of rule files, where later ones win. See `cobaltite_rules`.
    pub rules: Vec<String>,
    /// Warn about syntax which `syntax` does not have.
    pub strict: bool,
    /// Whose syntax that is, as `cobaltite_grammars::dialects` names them: `GC`,
    /// `ISO:1985`. If empty, that of the
    /// rules, or else of `dialect`.
    pub syntax: String,
    /// Directives of Micro Focus from outside the sources, as on its command line, after those
    /// of `cobol.dir`. Only for the dialect of Micro Focus.
    pub directives: Vec<String>,
    /// The folder which the compiler would have as the current one: where that of Micro Focus
    /// looks for `cobol.dir` and files of directives, and where IBM, Pro*COBOL (EXEC SQL INCLUDE)
    /// and COPYSEARCH"RM" of Micro Focus look for copybooks first; empty for the current one of
    /// this process.
    pub directives_folder: String,
    /// The source which is compiled, for the patterns of the `directives.mf` of Micro Focus in `directives_folder` or above
    /// it (GUID-F4E050FE of Visual COBOL 9.0); a project gives it where there is such a file. If empty, one which gives directives is
    /// refused.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub directives_source: String,
    /// Whose copybooks (SQLCA...) to use if the project does not have them.
    pub sql: SqlPrecompiler,
    /// Options of Pro*COBOL, as `MODE=ANSI`, by where they were given: those of the lowest
    /// level first (a configuration file, then the command line), in their order within it. Not CONFIG=, whose file is
    /// read before (cobaltite_project::Project::settings_with).
    /// Only with `sql` Oracle.
    pub precompiler_options: Vec<Vec<String>>,
    /// The version of Pro*COBOL whose SQL strict mode checks, as `8.0.5`; the latest if empty.
    /// Only with `sql` Oracle.
    pub pro_cobol: String,
    pub dialog_system: DialogSystem,
    /// Encoding of the sources, e.g. `GBK` or `Shift_JIS`; empty for UTF-8.
    pub encoding: String,
    /// Encodings of files of their own, such as copybooks, by their paths: those of the `[[override]]`s of a
    /// project which give one, in their order, so that the last one which has the path wins. A member which
    /// none has is read in `encoding`, as is the file which is parsed (whose own encoding `encoding` is).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub file_encodings: Vec<FileEncoding>,
    /// The program which each transaction of CICS starts.
    pub transactions: BTreeMap<String, String>,
    /// Why a file cannot be read with these settings, as the project found it (PREPROCESS(cobsql) of Micro
    /// Focus against `sql` or the options for Pro*COBOL, `cobaltite_project::Project::settings_with`). Reading
    /// a file with settings which have one fails with it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub refused: Vec<String>,
    /// The policy for behaviour no manual settles (docs/unspecified-behaviour.md) as keys with levels, in the
    /// order in which they are taken: those of `[unspecified]` of a project, then those of each `[[override]]`
    /// for the file (`cobaltite_project::Project::unspecified_for`). The rules of the settings carry it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unspecified: Vec<(String, String)>,
    /// The arguments of `--unspecified` of a command line, as `unguaranteed` or `USQ052=unguaranteed`, which
    /// win over [`ParserSettings::unspecified`] (`cobaltite_rules::unspecified::Policy::take`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unspecified_command: Vec<String>,
}

/// The encoding of the files which `files` has: patterns as in an `[[override]]` of a `cobaltite.toml`,
/// relative to `root`, the folder of the project, with forward slashes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct FileEncoding {
    pub root: String,
    pub files: Vec<String>,
    pub encoding: String,
}

/// The extensions of copybooks where none are set.
pub const DEFAULT_COPYBOOK_EXTENSIONS: [&str; 2] = ["cpy", "copy"];

impl ParserSettings {
    /// The extensions of copybooks: those which are set, else [`DEFAULT_COPYBOOK_EXTENSIONS`].
    pub fn copybook_extensions_or_default(&self) -> Vec<String> {
        match &self.copybook_extensions {
            Some(set) => set.clone(),
            None => DEFAULT_COPYBOOK_EXTENSIONS.map(String::from).to_vec(),
        }
    }
}

impl Default for ParserSettings {
    fn default() -> Self {
        ParserSettings {
            format: SourceFormat::Fixed,
            preprocessing: false,
            copybook_paths: Vec::new(),
            cobcpy: Vec::new(),
            source_extensions: ["cbl", "cob", "cobol", "pco", "cpy", "copy"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
            copybook_extensions: None,
            cobol_word_length: 0,
            extended_word_chars_in_copybooks: false,
            extended_word_chars: String::new(),
            line_endings: "13-10,10".to_string(),
            sticky_line_endings: false,
            tab_length: 8,
            tab_stops: Vec::new(),
            custom_columns: Vec::new(),
            java_xpath: false,
            grammar_dir: String::new(),
            dialect: Dialect::Ibm,
            rules: Vec::new(),
            strict: false,
            syntax: String::new(),
            directives: Vec::new(),
            directives_folder: String::new(),
            directives_source: String::new(),
            sql: SqlPrecompiler::None,
            precompiler_options: Vec::new(),
            pro_cobol: String::new(),
            dialog_system: DialogSystem::ByNames,
            transactions: BTreeMap::new(),
            encoding: String::new(),
            file_encodings: Vec::new(),
            refused: Vec::new(),
            unspecified: Vec::new(),
            unspecified_command: Vec::new(),
        }
    }
}

// ---------------------------------------------------------------------------
// Requests
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParseRequest {
    pub path: String,
    #[serde(default)]
    pub settings: ParserSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchRequest {
    /// A folder (walked recursively) or a single file.
    pub path: String,
    #[serde(default)]
    pub settings: ParserSettings,
}

// ---------------------------------------------------------------------------
// Parse results
// ---------------------------------------------------------------------------

/// A 1-based line/column position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Position {
    pub line: u32,
    pub column: u32,
}

/// A location in some resource (the main file or a copybook).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Location {
    pub resource: String,
    pub start: Position,
    pub end: Position,
}

/// One token of the parsed source.
///
/// Well-known `categories` (used for highlighting, several may apply):
/// `comment`, `string`, `keyword`, `number`, `word`, `separator`, `water`,
/// `land`, `directive`, `skipped`, `replaced`, `whitespace`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TokenInfo {
    /// Char offset of the first char in `ParseResult::text`.
    pub start: usize,
    /// Char offset one past the last char.
    pub end: usize,
    pub line: u32,
    pub column: u32,
    pub categories: Vec<String>,
    /// Raw backend tags (Java `Token.getTags()`), shown in the details panel.
    #[serde(default)]
    pub tags: Vec<String>,
    /// Where this token really came from (differs from the main file for
    /// tokens from copybooks/REPLACE).
    #[serde(default)]
    pub source: Option<Location>,
    /// Chain of locations this token replaced (COPY REPLACING / REPLACE),
    /// innermost first.
    #[serde(default)]
    pub replacing: Vec<Location>,
}

/// A node in the syntax tree. Leaves (`token: Some(_)`) are tokens.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TreeNode {
    /// Unique (per parse) node id, stable for queries; pre-order numbering.
    pub id: u32,
    /// Grammar rule name for inner nodes; token text for leaves.
    pub name: String,
    /// Index into `ParseResult::tokens` if this is a leaf.
    #[serde(default)]
    pub token: Option<usize>,
    /// Inclusive token index range covered by this node, if any.
    #[serde(default)]
    pub first_token: Option<usize>,
    #[serde(default)]
    pub last_token: Option<usize>,
    /// Char offsets covered (half-open), if any.
    #[serde(default)]
    pub start: Option<usize>,
    #[serde(default)]
    pub end: Option<usize>,
    #[serde(default)]
    pub start_pos: Option<Position>,
    #[serde(default)]
    pub end_pos: Option<Position>,
    #[serde(default)]
    pub children: Vec<TreeNode>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OutlineKind {
    Program,
    Division,
    Declaratives,
    Section,
    Paragraph,
    /// A file description (FD or SD).
    File,
    /// A level 01, 77 or 78 data item.
    Data,
}

/// Outline entry: programs, declaratives, sections and paragraphs (as Java's
/// `CobolOutlineTreeProcessor`), plus divisions, files and top level data items.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OutlineItem {
    pub kind: OutlineKind,
    pub name: String,
    pub start: usize,
    pub end: usize,
    pub line: u32,
    /// The tree node this entry stands for.
    #[serde(default)]
    pub node_id: Option<u32>,
    #[serde(default)]
    pub children: Vec<OutlineItem>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
    /// No fault: a copybook which cannot be read alone.
    Info,
}

/// An error or warning (Java `Messages`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub severity: Severity,
    pub text: String,
    /// Position of the offending token; `None` if not tied to a token.
    pub line: Option<u32>,
    pub column: Option<u32>,
    pub start: Option<usize>,
    pub end: Option<usize>,
    /// The offending token's text, if any.
    #[serde(default)]
    pub token_text: Option<String>,
    /// Resource (file/copybook) name, if any.
    #[serde(default)]
    pub resource: Option<String>,
}

/// Per-file metrics (Java `Metrics` + `ParseResults` line counts).
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Metrics {
    /// Number of significant (program text, non-comment) tokens.
    pub tokens: usize,
    /// Percentage (0..=100) of significant tokens that are "land" (recognised
    /// by the grammar rather than skipped as water).
    pub coverage: f32,
    /// Lines of code (all lines).
    pub loc: usize,
    /// Lines with code.
    pub sloc: usize,
    /// Lines with comments.
    pub cloc: usize,
}

/// The text of a copybook as it was inserted into a file: with the copybooks
/// it copies itself, and after REPLACING.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Expansion {
    /// Char offset in the file of what follows the inserted text.
    pub at: usize,
    /// Path of the copybook.
    pub resource: String,
    pub lines: Vec<ExpandedLine>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExpandedLine {
    /// Path of the copybook the line is from, which can be a nested one.
    pub resource: String,
    pub line: u32,
    pub tokens: Vec<ExpandedToken>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExpandedToken {
    /// Index into `ParseResult::tokens`.
    pub token: usize,
    pub text: String,
    /// Put there by REPLACING. Its `token` is the one in that phrase.
    pub replaced: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParseResult {
    pub parse_id: ParseId,
    /// Absolute path as given.
    pub file: String,
    /// File name only (for tab titles).
    pub name: String,
    pub text: String,
    /// The format the file was read in, never `Auto`. (Directives in it can
    /// switch to another one.)
    pub format: SourceFormat,
    pub tab_length: u32,
    /// See [`ParserSettings::tab_stops`].
    pub tab_stops: Vec<u32>,
    /// False if the input could not be read, or was not accepted by the
    /// parser (Java `ParseResults.isValidInput`).
    pub valid_input: bool,
    /// Not valid, but a copybook which cannot be read alone, as it is a part of an entry or a statement: no fault. Its
    /// message has [`Severity::Info`].
    #[serde(default)]
    pub is_only_part: bool,
    /// Tokens, sorted by `start`, non-overlapping.
    pub tokens: Vec<TokenInfo>,
    /// The text of copybooks which took the place of COPY and EXEC SQL
    /// INCLUDE statements, in the order of the file.
    #[serde(default)]
    pub expansions: Vec<Expansion>,
    pub tree: Option<TreeNode>,
    pub outline: Vec<OutlineItem>,
    /// Errors first, then warnings, then what is only information.
    pub messages: Vec<Message>,
    pub metrics: Metrics,
    pub elapsed_ms: u64,
}

impl ParseResult {
    /// The status of its row in the overview, with the numbers of errors and warnings.
    pub fn status(&self) -> (FileStatus, usize, usize) {
        let count = |severity| self.messages.iter().filter(|m| m.severity == severity).count();
        let (errors, warnings) = (count(Severity::Error), count(Severity::Warning));
        let status = match (errors > 0 || !(self.valid_input || self.is_only_part), warnings > 0) {
            (true, _) => FileStatus::Error,
            (false, true) => FileStatus::Warning,
            (false, false) => FileStatus::Ok,
        };
        (status, errors, warnings)
    }
}

// ---------------------------------------------------------------------------
// Queries
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HitKind {
    Node,
    Token,
    Text,
    Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QueryHit {
    pub kind: HitKind,
    /// Display label (node name or value).
    pub label: String,
    /// Text covered by the hit (may be abbreviated).
    pub text: String,
    pub node_id: Option<u32>,
    pub start: Option<usize>,
    pub end: Option<usize>,
    pub line: Option<u32>,
    pub column: Option<u32>,
    pub resource: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QueryResult {
    pub hits: Vec<QueryHit>,
    pub elapsed_ms: u64,
}

// ---------------------------------------------------------------------------
// Semantics
// ---------------------------------------------------------------------------

/// Where a name is. `start..end` is empty if its text is not in the file
/// itself, i.e. comes from a copybook or a replacement: `line` and `column`
/// are then positions in `resource`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Place {
    pub start: Option<usize>,
    pub end: Option<usize>,
    pub line: Option<u32>,
    pub column: Option<u32>,
    pub resource: Option<String>,
}

/// Something with a name: a data item, file, paragraph, ...
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DefinitionInfo {
    /// E.g. "data item" or "paragraph".
    pub kind: String,
    /// With its qualifiers: `A OF B`.
    pub name: String,
    /// Further information, e.g. the clauses of a data item.
    pub detail: String,
    /// Offset and length in bytes, for data items where they are known.
    #[serde(default)]
    pub layout: Option<String>,
    /// For what is in an item by TYPE, USAGE or SAME AS: what it is a copy of,
    /// an index into [`Semantics::definitions`]. Both have the same place.
    #[serde(default)]
    pub copy_of: Option<usize>,
    pub place: Place,
}

/// A use of a name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NameUse {
    pub place: Place,
    /// What it stands for: indices into [`Semantics::definitions`]. Several
    /// if the name is ambiguous, none if it is undefined or built-in.
    pub definitions: Vec<usize>,
    /// For names which come with the compiler, with CICS or with HiRDB: what is
    /// known about them, e.g. `CICS: PIC X(1)`. May be empty.
    pub built_in: Option<String>,
}

/// A data item in a table of record layouts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayoutRow {
    /// Nesting depth, 0 for records.
    pub depth: usize,
    pub level: u32,
    /// `FILLER` if it has none.
    pub name: String,
    /// In bytes, from the start of the record. `None` if it cannot be told.
    pub offset: Option<u64>,
    /// Length of one occurrence, in bytes.
    pub size: Option<u64>,
    /// For tables: the (maximum) number of occurrences.
    pub occurs: Option<u64>,
    /// The offset varies with an OCCURS DEPENDING ON; it is the maximum.
    pub moves: bool,
    /// Where it is, or its length, depends on rules which are only assumed.
    pub assumed: bool,
    /// The clauses which shape the storage (PICTURE, USAGE, ...).
    pub clauses: String,
    /// Index into [`Semantics::definitions`], if it has a name.
    #[serde(default)]
    pub definition: Option<usize>,
    pub place: Place,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgramLayout {
    pub program: String,
    pub rows: Vec<LayoutRow>,
}

/// A section or paragraph in the flow of control.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlowNode {
    /// `None` for the statements before any section or paragraph.
    pub name: Option<String>,
    pub is_section: bool,
    /// Where its name is.
    pub place: Place,
    /// All of it.
    pub extent: Place,
    /// Whether it can be executed. Always so if the flow is not complete.
    pub reached: bool,
    /// The program can be entered here.
    pub entry: bool,
    /// The run-time system performs it (declaratives).
    pub declarative: bool,
    /// The program can end here.
    pub ends: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FlowKind {
    Perform,
    GoTo,
    /// Without a statement which says so: what is next in the source.
    Next,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlowLink {
    /// Indices into [`ProgramFlow::nodes`].
    pub from: usize,
    pub to: usize,
    pub kind: FlowKind,
    /// For a PERFORM with THRU: the last one.
    pub through: Option<usize>,
    /// The statements, none for [`FlowKind::Next`].
    pub places: Vec<Place>,
    pub reached: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StoreKind {
    File,
    /// Sorts what it is given.
    SortFile,
    CicsFile,
    Table,
    /// An SQL cursor of which the tables are not known.
    Cursor,
    DynamicSql,
    /// Of CICS.
    Queue,
    /// Of CICS.
    Container,
    /// Of an IMS database.
    Segment,
    /// Of BMS.
    Map,
    /// ACCEPT, DISPLAY, and CICS commands without a map. Has no name.
    Terminal,
    Program,
    SqlProcedure,
    Transaction,
}

/// Something outside of a program which holds or takes data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataStore {
    pub kind: StoreKind,
    pub name: String,
    /// What a file is assigned to, or the channel of a container.
    pub detail: String,
    /// The database of Pro*COBOL at which a table or a procedure is used, as AT names it, if it
    /// is not the default one.
    pub database: String,
    /// Where it is declared, if it is.
    pub place: Option<Place>,
}

/// Data which goes between a section or paragraph and a store. For a CALL
/// without arguments it goes neither way.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataTransfer {
    /// Index into [`ProgramFlow::nodes`].
    pub node: usize,
    /// Index into [`ProgramFlow::stores`].
    pub store: usize,
    pub reads: bool,
    pub writes: bool,
    /// It is not known what the program which is called does with its
    /// arguments, so these are only the ways which are possible.
    pub unsure: bool,
    /// The statements.
    pub places: Vec<Place>,
    pub reached: bool,
    /// Only seen when the program was executed with these inputs, see
    /// [`ExecutedSql`]. Empty if the text of the program tells it.
    pub inputs: Vec<String>,
    /// The table, cursor or other store is only found from the part of the text of dynamic SQL
    /// which is known. Not set for the store of SQL which is not known itself.
    #[serde(default)]
    pub partial: bool,
    /// The texts of dynamic SQL which it was found from, see [`ExecutedSql::text`]: a part which
    /// is not known is U+FFFC. Empty if the text of the program tells it.
    #[serde(default)]
    pub texts: Vec<String>,
}

/// A dynamic SQL statement which was seen when a program was executed. The
/// command line tool writes these with `cobaltite sql -o`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutedSql {
    /// The file of the program, and which one in there it is.
    pub file: String,
    pub program: usize,
    /// Where the EXECUTE, EXECUTE IMMEDIATE or FETCH is, which can be in a copybook.
    pub resource: String,
    pub line: i32,
    pub column: i32,
    /// Which one it is of those at this place, from 0: the program can copy the
    /// copybook more than once.
    pub nth: usize,
    pub text: String,
    /// The name of the input which led to it.
    pub input: String,
}

/// The flow of control between the sections and paragraphs of a program, and
/// that of data into it and out of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgramFlow {
    pub program: String,
    /// In source order.
    pub nodes: Vec<FlowNode>,
    pub links: Vec<FlowLink>,
    pub stores: Vec<DataStore>,
    pub transfers: Vec<DataTransfer>,
    /// If not, some text or names are missing, or were not understood: there
    /// may be more links.
    pub complete: bool,
}

/// What the names in a file stand for, the layout of its records, and the
/// problems found while working this out.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Semantics {
    pub definitions: Vec<DefinitionInfo>,
    pub uses: Vec<NameUse>,
    pub layouts: Vec<ProgramLayout>,
    /// Of the programs which have statements.
    pub flows: Vec<ProgramFlow>,
    /// Certain problems are errors. Warnings may be due to something we did
    /// not see (a missing copybook) or do not support.
    pub messages: Vec<Message>,
    pub elapsed_ms: u64,
    /// Why the storage rules of the settings are not known, where they are not (T0415,
    /// `cobaltite_project::storage_unknown`): the layouts then have no offsets or lengths.
    #[serde(default)]
    pub storage_unknown: Option<String>,
}

// ---------------------------------------------------------------------------
// Batch parsing
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileStatus {
    Ok,
    Warning,
    Error,
}

/// One row of the batch "parsing overview" table.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BatchRow {
    pub file: String,
    pub name: String,
    pub dir: String,
    pub status: FileStatus,
    pub errors: usize,
    pub warnings: usize,
    pub metrics: Metrics,
    pub elapsed_ms: u64,
    /// Values for `ParserSettings::custom_columns`, same order.
    pub custom: Vec<Option<String>>,
    /// The messages, for the details table under the overview.
    pub messages: Vec<Message>,
}

/// Progress event emitted once per parsed file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BatchProgress {
    pub done: usize,
    pub total: usize,
    pub row: BatchRow,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchSummary {
    pub total: usize,
    pub ok: usize,
    pub warnings: usize,
    pub errors: usize,
    pub cancelled: bool,
    pub elapsed_ms: u64,
}

// ---------------------------------------------------------------------------
// Projects
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProjectFileKind {
    Program,
    Copybook,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectFile {
    /// Absolute path.
    pub path: String,
    /// Relative to the project folder, with forward slashes; `None` for a
    /// copybook outside of it.
    pub relative: Option<String>,
    pub kind: ProjectFileKind,
}

/// A program, or another entry point which can be called.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgramEntry {
    /// Upper case.
    pub name: String,
    /// It is contained in another program, or an ENTRY of such a one, so other files cannot call it.
    #[serde(default)]
    pub is_nested: bool,
    /// The names of the programs around it, the outermost first, upper case; empty for a separate program. Those of an ENTRY are
    /// those around its program.
    #[serde(default)]
    pub around: Vec<String>,
    pub place: Place,
}

/// A name of a CALL which goes to a program that is contained in another one, in the file of the CALL.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContainedEntry {
    pub name: String,
    /// [`ProgramEntry::around`] of that program.
    pub around: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CallEntry {
    /// The names of the programs it can be, upper case: several if it depends on
    /// what was moved to an item. None if only known at run time. With [`CallEntry::unknown`]
    /// these are only some of them: at least these.
    pub programs: Vec<String>,
    /// The program as in the statement: a literal or an identifier.
    pub text: String,
    pub place: Place,
    /// The program the statement is in, upper case.
    #[serde(default)]
    pub caller: String,
    /// [`ProgramEntry::around`] of the program the statement is in.
    #[serde(default)]
    pub caller_around: Vec<String>,
    /// Those of `programs` which go to a contained program. Another one goes to a separate program or to none, also where a
    /// contained program has its name: the statement does not reach that one.
    #[serde(default)]
    pub contained: Vec<ContainedEntry>,
    /// Why the programs are not known, if they are not.
    #[serde(default)]
    pub unknown: Option<String>,
}

impl CallEntry {
    /// The programs around the one which a name of the call goes to, if that is a contained program.
    pub fn around(&self, name: &str) -> Option<&[String]> {
        self.contained.iter().find(|c| c.name == name).map(|c| c.around.as_slice())
    }
}

/// A COPY or EXEC SQL INCLUDE statement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CopyEntry {
    pub name: String,
    pub library: Option<String>,
    /// The copybook; `None` if it was not found.
    pub path: Option<String>,
    pub place: Place,
}

/// A table which an EXEC SQL statement names, see
/// `cobaltite_semantics::dataflow::sql_tables`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableEntry {
    /// The program the statement is in, upper case.
    pub program: String,
    /// Upper case, as it is written, also with its schema.
    pub table: String,
    /// As `SELECT` or `INSERT`.
    pub operation: String,
    pub place: Place,
}

/// Text which the grammar does not know.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkippedEntry {
    /// What it is part of: the first words of the statement or entry.
    pub within: String,
    pub text: String,
    pub words: usize,
    /// Lines it spans.
    pub lines: u32,
    pub place: Place,
}

/// What a project's index has about a program file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FileIndex {
    pub row: BatchRow,
    /// Lines of the file itself. (The metrics count those of copybooks too.)
    pub lines: usize,
    pub programs: Vec<ProgramEntry>,
    pub calls: Vec<CallEntry>,
    pub copies: Vec<CopyEntry>,
    pub skipped: Vec<SkippedEntry>,
    /// The tables which the EXEC SQL statements name.
    #[serde(default)]
    pub tables: Vec<TableEntry>,
    /// Problems with names and data descriptions, as in [`Semantics`].
    pub names: Vec<Message>,
    /// What only shows together with other files, see [`crate::Backend::link`].
    pub between: Vec<Message>,
    /// What indexing the file read besides the file itself.
    #[serde(default)]
    pub read: ReadInputs,
}

/// The folders listed to find copybooks, the files read or looked for (also those which were not
/// there) and the environment variables used while a file was indexed (`cobaltite_core::inputs`).
/// What was found in the file is still right while these and the file are the same.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadInputs {
    pub folders: Vec<String>,
    pub files: Vec<String>,
    pub variables: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IndexJob {
    pub file: String,
    pub settings: ParserSettings,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IndexProgress {
    pub done: usize,
    pub total: usize,
    pub entry: FileIndex,
}

// ---------------------------------------------------------------------------
// Misc
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BackendInfo {
    pub name: String,
    pub version: String,
    /// True for the mock backend, so the GUI can show a banner.
    pub mock: bool,
}

/// For which compiler a source was written, by what is in it, as `cobaltite detect`
/// tells. Shown in the status bar of the desktop application.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DetectedDialect {
    /// The dialect of the settings, which it was not parsed with.
    pub configured: Dialect,
    pub verdict: DetectVerdict,
    /// For [`DetectVerdict::Certain`] and [`DetectVerdict::Probable`]: the name of the
    /// syntax, such as `MF`, and its title.
    pub syntax: Option<String>,
    pub title: Option<String>,
    /// The syntaxes which are left, by their names. For [`DetectVerdict::Open`].
    pub candidates: Vec<String>,
    /// The dialects of the settings which fit: those of the syntax, or of the
    /// candidates. Empty when nothing tells.
    pub fits: Vec<Dialect>,
    /// What tells it, such as `SCREEN (screen section)`, with its line.
    pub why: Option<String>,
    pub line: Option<i32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DetectVerdict {
    /// Something in the source is only for this one.
    Certain,
    /// The others are excluded, or hints tell it.
    Probable,
    /// One of several.
    Open,
    /// Nothing tells any compiler apart.
    Common,
    /// The source could not be parsed.
    Unknown,
}

/// Grammar source for the grammar view.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GrammarText {
    pub name: String,
    pub text: String,
    /// Rule name -> 1-based line where it is defined.
    pub rules: Vec<(String, u32)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiError {
    pub message: String,
}

impl ApiError {
    pub fn new(message: impl Into<String>) -> Self {
        ApiError { message: message.into() }
    }
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ApiError {}

impl From<std::io::Error> for ApiError {
    fn from(e: std::io::Error) -> Self {
        ApiError::new(e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// IDX-029: an entry without the fields of contained programs reads as one which has none.
    #[test]
    fn index_entries_without_the_programs_around() {
        let program: ProgramEntry = serde_json::from_str(r#"{"name":"INNER","is_nested":true,"place":{}}"#).unwrap();
        assert_eq!(program, ProgramEntry { name: "INNER".into(), is_nested: true, around: Vec::new(), place: Place::default() });
        let call: CallEntry = serde_json::from_str(r#"{"programs":["INNER"],"text":"'INNER'","place":{},"caller":"OUTER","unknown":null}"#).unwrap();
        assert!(call.contained.is_empty() && call.caller_around.is_empty() && call.around("INNER").is_none(), "{call:?}");
    }
}
