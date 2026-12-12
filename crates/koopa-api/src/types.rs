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
    /// Let the backend guess the format from the source text.
    Auto,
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
    /// Extensions (without dot, case-insensitive) of COBOL source files.
    pub source_extensions: Vec<String>,
    /// Extensions (without dot, case-insensitive) of copybooks.
    pub copybook_extensions: Vec<String>,
    /// Maximum length of a COBOL word (Java default 31).
    pub cobol_word_length: i32,
    /// Allow extra characters in COBOL words inside copybooks.
    pub extended_word_chars_in_copybooks: bool,
    /// The extra characters allowed when the above is set.
    pub extended_word_chars: String,
    /// Line ending choices, encoded as in Java `LineEndings`:
    /// comma-separated choices of dash-separated char codes,
    /// e.g. `"13-10,13,10"`.
    pub line_endings: String,
    pub sticky_line_endings: bool,
    pub tab_length: u32,
    /// Explicit tab stops (columns); empty means "every `tab_length`".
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
}

impl Default for ParserSettings {
    fn default() -> Self {
        ParserSettings {
            format: SourceFormat::Fixed,
            preprocessing: false,
            copybook_paths: Vec::new(),
            source_extensions: ["cbl", "cob", "cobol", "pco", "cpy", "copy"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
            copybook_extensions: ["cpy", "copy"].iter().map(|s| s.to_string()).collect(),
            cobol_word_length: 31,
            extended_word_chars_in_copybooks: false,
            extended_word_chars: String::new(),
            line_endings: "13-10,13,10".to_string(),
            sticky_line_endings: true,
            tab_length: 1,
            tab_stops: Vec::new(),
            custom_columns: Vec::new(),
            java_xpath: false,
            grammar_dir: String::new(),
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParseResult {
    pub parse_id: ParseId,
    /// Absolute path as given.
    pub file: String,
    /// File name only (for tab titles).
    pub name: String,
    pub text: String,
    /// False if the input could not be read, or was not accepted by the
    /// parser (Java `ParseResults.isValidInput`).
    pub valid_input: bool,
    /// Tokens, sorted by `start`, non-overlapping.
    pub tokens: Vec<TokenInfo>,
    pub tree: Option<TreeNode>,
    pub outline: Vec<OutlineItem>,
    /// Errors first, then warnings.
    pub messages: Vec<Message>,
    pub metrics: Metrics,
    pub elapsed_ms: u64,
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
// Misc
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BackendInfo {
    pub name: String,
    pub version: String,
    /// True for the mock backend, so the GUI can show a banner.
    pub mock: bool,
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
