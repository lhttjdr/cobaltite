use std::any::Any;
use std::collections::VecDeque;
use std::rc::Rc;

use cobaltite_core::data::{tokens, Report, SourceLine};
use cobaltite_core::sources::{Source, Unseen};
use cobaltite_core::trees::Tree;
use cobaltite_core::util::encoded_length;
use cobaltite_core::{Data, Tag, TokenRef};

use super::{RefusedLine, SourceFormat};
use crate::util::{byte_encoding, char_index_for_source_column, column_after, is_utf16, width_in_source_columns, TabStops};

const AREA_TAGS: [Tag; 4] = [Tag::PROGRAM_TEXT_AREA, Tag::COMMENT, Tag::SKIPPED, Tag::COMPILER_DIRECTIVE];
const COBOL_AREA_TAGS: [Tag; 3] = [Tag::SEQUENCE_NUMBER_AREA, Tag::INDICATOR_AREA, Tag::IDENTIFICATION_AREA];

/// Takes individual lines and splits them up into the different program
/// areas, as defined by their [`SourceFormat`]
/// (`koopa.cobol.sources.ProgramArea`).
pub struct ProgramArea {
    source: Box<dyn Source>,
    unseen: Unseen,
    tab_length: i32,
    tab_stops: TabStops,
    pending: VecDeque<Data>,
    cheap_tabs: bool,
    /// See [`ProgramArea::with_comments_by_sequence_numbers`].
    star_in_sequence: bool,
    /// See [`ProgramArea::with_comment_directives`].
    comment_directives: Option<Box<dyn Fn(&Rc<Tree>, bool) -> bool>>,
    /// See [`ProgramArea::with_pipe_comments`].
    pipe_comments: bool,
    /// See [`ProgramArea::with_pipe_directives`].
    pipe_directives: Option<Box<dyn Fn(&Rc<Tree>, bool) -> bool>>,
    /// See [`ProgramArea::cut_lines`].
    cut: Cut,
    /// The encoding whose bytes are the columns of the line at hand, if any: see [`ProgramArea::with_byte_columns`].
    /// That of its file, which may be a copybook with an encoding of its own ([`crate::util::file_encoding`]).
    encoding: Option<String>,
    /// That of the source, which a file without an encoding of its own has.
    source_encoding: Option<String>,
    last_file: crate::util::LastFile,
    /// See [`ProgramArea::problems`].
    problems: Vec<AreaProblem>,
    /// See [`ProgramArea::with_free_lines_of_250`].
    free_lines_of_250: bool,
    /// See [`ProgramArea::with_dialect`].
    dialect: Option<&'static str>,
    /// In the dialects IBM and MF, whether the last line of program text left a literal open, the first
    /// character of more than one byte in it if it has one, and its prefix N or G (else a space): see [`ProgramArea::check_continued_literal`].
    open_literal: Option<(Option<char>, char)>,
    /// The letter X, N, G or H which stands alone at the end of the program text of the last line: a hyphen on the next one would join
    /// a quotation mark to it.
    open_prefix: Option<char>,
    /// See [`ProgramArea::with_dollar_column`].
    dollar_column: Option<Box<dyn Fn(SourceFormat) -> Option<i32>>>,
    /// A kept double-byte space at the end of a directive, by the file and number of its line, its column and
    /// itself: the rest of the line comes after the directive ([`ProgramArea::check_kept_spaces_in_directive`]).
    kept_after_directive: Option<(Option<String>, i32, i32, TokenRef)>,
}

/// The last column of the program text in the format VARIABLE: "this implementation restricts the
/// maximum length of a source line to 250 single-byte or 125 double-byte characters" (Micro Focus,
/// HRLHLHINTR01U999; Visual COBOL 12.0, Variable Format, OBGYGeKWSP4ZyaeXvNcpBQ), counted in bytes;
/// cobc 3.2 of GnuCOBOL ignores the text after it (measured with -fformat=variable).
pub const VARIABLE_LAST_COLUMN: i32 = 250;

/// Lines of program text in fixed format with text past column 72.
#[derive(Default)]
struct Cut {
    /// With an END-EXEC which is not all in columns 8 to 72.
    end_exec: usize,
    /// With text past column 72.
    past: usize,
    /// The first with such an END-EXEC, as `file: line n`.
    first: Option<SourceLine>,
}

/// A line of [`ProgramArea::problems`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AreaProblem {
    /// The file of the line, as its tokens have it.
    pub resource: Option<String>,
    /// Its number.
    pub line: i32,
    /// `across`, `bytes`, `UTF-16`, `beyond` (text after column 250 of variable format), `convspace` or `continued`
    /// (a literal with a multibyte character continued, in the dialect IBM).
    pub kind: &'static str,
    /// The remark, `file: line n: ...`.
    pub text: String,
}

/// Does the character, found in the indicator area, mark a comment line ?
pub fn indicates_comment(c: char) -> bool {
    matches!(c, '*' | '/' | '$' | 'D' | 'd')
}

/// Whether each character is one byte, and takes one column.
fn is_plain(text: &str) -> bool {
    text.bytes().all(|b| (b' '..=b'~').contains(&b))
}

/// Where the `>>D` starting a line ends, if there is one.
fn debugging_indicator_end(text: &str, program_text_from: usize) -> Option<usize> {
    if !text.contains(">>") {
        return None;
    }
    let chars: Vec<char> = text.chars().collect();
    let start = chars.windows(2).position(|w| w == ['>', '>'])?;
    let blank_before = chars.get(program_text_from..start)?.iter().all(|c| c.is_whitespace());
    let is_d = matches!(chars.get(start + 2), Some('D' | 'd'));
    let blank_after = chars.get(start + 3).is_none_or(|c| c.is_whitespace());
    (blank_before && is_d && blank_after).then_some(start + 3)
}

/// Takes the sequence number, the indicator and the whitespace which a
/// directive starts with out of its tree; for a `$SET` in a comment line (DIRECTIVES-IN-COMMENTS of Micro
/// Focus, HRCDRHCDIR2S) the `*` in column 7 and the `$` after it (`inComment` of the Directives grammar).
fn strip_leading_areas(node: &Rc<Tree>, stripped: &mut Vec<TokenRef>) {
    while let Some(child) = node.child(0) {
        if child.is_node_named("sequenceNumber") || child.is_node_named("indicator") || child.is_node_named("inComment") {
            stripped.extend(child.tokens());
        } else if let Some(t) = child.token() {
            if !t.has_tag(Tag::WHITESPACE) {
                return;
            }
            stripped.push(t.clone());
        } else {
            strip_leading_areas(&child, stripped);
            if child.has_children() {
                return;
            }
        }
        node.remove_child(0);
    }
}

/// The columns on the line before the token.
fn columns_before(token: &TokenRef) -> i32 {
    (token.start().column() - 1).max(0)
}

impl ProgramArea {
    pub fn new(source: Box<dyn Source>, tab_length: i32, tab_stops: TabStops) -> ProgramArea {
        let cheap_tabs = tab_length == 1 && tab_stops.undefined();
        ProgramArea {
            source,
            unseen: Unseen::default(),
            tab_length,
            tab_stops,
            pending: VecDeque::new(),
            cheap_tabs,
            star_in_sequence: false,
            comment_directives: None,
            pipe_comments: false,
            pipe_directives: None,
            cut: Cut::default(),
            encoding: None,
            source_encoding: None,
            last_file: Default::default(),
            problems: Vec::new(),
            dialect: None,
            free_lines_of_250: false,
            open_literal: None,
            open_prefix: None,
            dollar_column: None,
            kept_after_directive: None,
        }
    }

    /// In fixed and variable format a line with `*` in its first column is a comment line, as
    /// with the directive MFCOMMENT of Micro Focus, which is on by default. So is one with a
    /// control character there, below the space in ASCII (the sequence number in HRLHLHINTR01U905
    /// and HRLHLHCPRO01U979 of Visual COBOL 8.0, and in lrintr and lrcpro of Net Express 3.0 to 4.0
    /// and Server Express 2.0). A tab is one too, where NO-SOURCETABSTOP keeps it as one character;
    /// with SOURCETABSTOP, the default, it has become spaces before the first column is looked at
    /// (see [`crate::sources::SourceCharacters`]), so the line is program text. No page tells this
    /// order outright; the evidence is that tabs as expanded by SOURCETABSTOP decide whether code
    /// starts in columns one to seven or in column eight ("Building the project" of Upgrading to
    /// Visual COBOL for Visual Studio 10.0, p. 15, GUID-66D06BD6; GUID-52F3D647), see the test
    /// `control_characters_by_sequence_numbers`.
    pub fn with_comments_by_sequence_numbers(self, yes: bool) -> ProgramArea {
        ProgramArea { star_in_sequence: yes, ..self }
    }

    /// In fixed format the program text ends at column 72, and columns 73 to 80 are the
    /// identification area. An END-EXEC which goes on past column 72 is cut, so its statement has
    /// no end: the source may be meant for a compiler which reads longer lines. A remark on where
    /// and how many, with the lines which have text past column 72, and how to tell the format,
    /// or `None` if no END-EXEC was cut. It changes nothing. Words which only seem to go on past
    /// column 72 are not taken: in many programs a word ends there and the sequence number begins
    /// at once (`TIME-RECEIVEDCM1034.2` in CM103M of the COBOL 85 test suite).
    pub fn cut_lines(&self) -> Option<Report> {
        let line = self.cut.first.clone()?;
        let first = format!("{}line {}", line.0.as_deref().map(|r| format!("{r}: ")).unwrap_or_default(), line.1);
        let Cut { end_exec, past, .. } = self.cut;
        let lines = |n: usize| if n == 1 { "1 line".to_string() } else { format!("{n} lines") };
        let more = if end_exec > 1 { format!(" (on {} in all)", lines(end_exec)) } else { String::new() };
        let text = format!(
            "{first}: END-EXEC goes on past column 72{more}, which fixed format leaves out (columns 73 to 80 are the \
             identification area), so the statement has no end; {} of program text {} text past column 72. If the \
             compiler reads longer lines, tell Cobaltite so: --format VARIABLE, format = \"variable\" in [source] of a \
             cobaltite.toml, or SOURCEFORMAT\"VARIABLE\" as a directive of Micro Focus: $SET at the start of the \
             source, --directives, directives in [source] of a cobaltite.toml, or cobol.dir.",
            lines(past),
            if past == 1 { "has" } else { "have" }
        );
        Some(Report { text, line: Some(line) })
    }

    /// Takes note of a line of program text in fixed format with this identification area.
    fn note_cut(&mut self, text: Option<&TokenRef>, identification: &TokenRef, line: &TokenRef) {
        if identification.text().chars().all(char::is_whitespace) {
            return;
        }
        self.cut.past += 1;
        let text: Vec<char> = text.map(|t| t.text().chars().collect()).unwrap_or_default();
        let all: Vec<char> = text.iter().copied().chain(identification.text().chars()).map(|c| c.to_ascii_uppercase()).collect();
        let end_exec: Vec<char> = "END-EXEC".chars().collect();
        let cut = (0..all.len()).any(|i| {
            all[i..].starts_with(&end_exec) && i + end_exec.len() > text.len() && (i == 0 || all[i - 1].is_whitespace())
        });
        if cut {
            self.cut.end_exec += 1;
            if self.cut.first.is_none() {
                self.cut.first = Some(line.start().line_of_file());
            }
        }
    }

    /// Lines in fixed or variable format of which it is not known in which area some of their text
    /// is, one remark each, as `file: line n: …`. A program with them is not executed; they are only
    /// taken note of, and the line is still split into areas, a character across the end of an area
    /// going to the area before. A whole line of comment by `*` or a control character in column 1
    /// ([`ProgramArea::with_comments_by_sequence_numbers`]) has none.
    /// - A character other than a space or a tab across the end of an area: in fixed format after
    ///   column 6, 7 or 72 (not 72 in a comment line, whose text is all comment, nor an ideographic
    ///   space U+3000 across 72, which is blank on both sides, where no literal is open: none which the line
    ///   leaves open, and not a continuation line), in variable format after column 6, 7 or 250 (6 or 7 in a comment line),
    ///   in TANDEM after column 1. Where the columns are bytes ([`ProgramArea::with_byte_columns`]),
    ///   no page found tells in which area the compiler takes a character split so (docs/evidence/README.md,
    ///   characters-across-the-end-of-an-area; Micro Focus searched from Object COBOL 4.1 to Visual COBOL
    ///   12.0): Micro Focus says only that the programmer keeps the two halves of a DBCS code together
    ///   (HRLHLHDBCS01S015; Server Express 4.0 SP2, lhdbcs01.htm) and that area B ends at column 72 in
    ///   bytes (COBCH0570, qfg1742953180060); Enterprise COBOL lets no DBCS word, literal or comment run
    ///   onto the next line (SC27-8713-03, pp. 12, 48, 58 and 117); for GnuCOBOL,
    ///   cobc 3.2 rejects such a line after column 6 or 7 and keeps the bytes up to column 72 of one split there (then no character), measured with -std=default, mf and ibm, and compiles it in a
    ///   comment line. In UTF-8, whose bytes are the columns of the same dialects (docs/evidence/README.md,
    ///   utf8-source-columns), a character split so is refused as well: IBM COBOL for Linux on x86 lets
    ///   no word or literal with a multibyte character run onto the next line (SC28-3117-01, pp. 12 and
    ///   48), and cobc 3.2 rejects one split after column 6 or 7 and keeps the bytes of one split after
    ///   column 72 up to there, which are then no character (measured). Elsewhere the columns are
    ///   Cobaltite's own convention, two for a character of full width, which no page of the dialect
    ///   gives: the refusal rests on that convention.
    /// - Where the columns are bytes, a character whose bytes are not known
    ///   ([`crate::util::source_columns`]: U+FFFD for bytes which were no character, also of UTF-8, one
    ///   which the encoding does not have, one of JIS X 0212 in EUC-JP) before the end of the last area, unless
    ///   only blanks follow it and it ends before that area ends however long it is: the area of the
    ///   text after it is not known.
    /// - Text after column 250 of a line of variable format, but for GnuCOBOL: [`ProgramArea::check_beyond`].
    /// - A line of directives (`$SET`, `$IF`, ...) whose `$` is not where the dialect takes it:
    ///   [`ProgramArea::with_dollar_column`].
    /// - In the dialect IBM, a literal with a multibyte character continued, and with Micro Focus a line with a hyphen which its
    ///   pages forbid: [`ProgramArea::check_continued_literal`].
    /// - With Micro Focus, a line of free format which is too long: [`ProgramArea::check_long_line`].
    /// - A double-byte space which CONVSPACE and NODBSPACE would convert in a source in UTF-8, where the number
    ///   of single-byte spaces matters (kind `convspace`): [`ProgramArea::check_kept_spaces`].
    /// - Where the columns are bytes, a source in UTF-16: no page found tells what a column of fixed or
    ///   variable format is there, where a character has two or four bytes. Micro Focus reads such a
    ///   source (SOURCE-ENCODING"UTF16", GUID-8D8BB85B), and its page says nothing of columns; its only
    ///   measure of a Unicode source line is 256 bytes of UTF-8 in free format (qEqyn_rdUHZxTI1S~ofKyA,
    ///   Visual COBOL 12.0). Once.
    pub fn problems(&self) -> &[AreaProblem] {
        &self.problems
    }

    /// The texts of [`ProgramArea::problems`], with the message of the precompiler instead where it
    /// refuses the same line for the same reason, as
    /// [`crate::sources::CompilerDirectives::precompiler_refused_lines`] tells: Pro*COBOL refuses a
    /// character across the end of an area in a block of EXEC SQL in FIXED (kind `multibyte`) and a
    /// character of unknown bytes on any line it reads (kind `bytes`), and from 11.1 on any character
    /// which is not ASCII in a source in UTF-8 (kind `unicode`, GUID-E8EED541), whatever its columns.
    /// When `executing`, the problems of the precompiler are told on their own, so such a line has no
    /// text here at all.
    ///
    /// A character across the end of an area on a line of a block in fixed format which the precompiler
    /// read (`block`, [`crate::sources::CompilerDirectives::precompiler_block_lines`]) is the
    /// precompiler's alone: it comments the lines of a block out before the compiler reads the source, and
    /// its check refuses such a character only where it changes what the precompiler reads. For Pro*COBOL
    /// that leaves out comment lines, the end of area A, and the end of area B in a comment of SQL
    /// (docs/using/input/procobol-options.md, procobol-block-area-ends); one rule, so the two checks cannot differ.
    pub fn problems_but(&self, refused: &[RefusedLine], block: &[(Option<String>, i32)], executing: bool) -> Vec<Report> {
        let same = |p: &AreaProblem, r: &RefusedLine| {
            r.resource == p.resource
                && r.line == p.line
                && matches!((p.kind, r.kind), ("across", "multibyte") | ("bytes", "bytes") | ("across" | "bytes", "unicode") | ("beyond", "IRECLEN"))
        };
        let mut out: Vec<Report> = Vec::new();
        for p in &self.problems {
            match refused.iter().find(|r| same(p, r)) {
                None if p.kind == "across" && block.iter().any(|(resource, line)| *resource == p.resource && *line == p.line) => {}
                None => out.push(Report { text: p.text.clone(), line: Some((p.resource.clone(), p.line)) }),
                Some(_) if executing => {}
                Some(r) => {
                    if !out.iter().any(|told| told.text == r.text) {
                        out.push(Report { text: r.text.clone(), line: Some((r.resource.clone(), r.line)) });
                    }
                }
            }
        }
        out
    }

    /// Whether a line of free format has at most 250 single-byte characters, as before 3.0 of Micro Focus, and not 256 bytes.
    pub fn with_free_lines_of_250(self, yes: bool) -> ProgramArea {
        ProgramArea { free_lines_of_250: yes, ..self }
    }

    /// The dialect, by its name, for the evidence which [`ProgramArea::problems`] names.
    pub fn with_dialect(self, name: &'static str) -> ProgramArea {
        ProgramArea { dialect: Some(name), ..self }
    }

    /// Why no page tells the area of a character across the end of one, where the columns are bytes.
    /// In UTF-8 (docs/evidence/README.md, utf8-source-columns) Micro Focus has no rule for a split sequence of UTF-8
    /// either; IBM COBOL for Linux on x86 lets no word or literal with a multibyte character run onto the
    /// next line (SC28-3117-01, pp. 12 and 48); cobc 3.2 rejects a character split after column 6
    /// or 7 ("invalid indicator") and keeps the bytes of one split after column 72 or 250 up to there, in UTF-8, Shift_JIS and EUC-JP, which are
    /// then no character (measured): Cobaltite executes no such bytes.
    fn across_evidence(&self, end: i32) -> String {
        let utf8 = self.encoding.as_deref() == Some("UTF-8");
        match (self.dialect, utf8) {
            (Some("MF"), false) => "Micro Focus says only that the programmer keeps the two halves of a DBCS code together (HRLHLHDBCS01S015; Server Express 4.0 SP2, lhdbcs01.htm) and that area B ends at column 72 counted in bytes (COBCH0570, qfg1742953180060); no page found tells in which area the compiler takes a character split at the end of an area",
            (Some("MF"), true) => "Micro Focus says only that the programmer keeps the two halves of a DBCS code together (HRLHLHDBCS01S015; Server Express 4.0 SP2, lhdbcs01.htm), nothing of a split sequence of UTF-8, and that area B ends at column 72 counted in bytes (COBCH0570, qfg1742953180060); no page found tells in which area the compiler takes a character split at the end of an area",
            (Some("IBM"), false) => "Enterprise COBOL lets no DBCS word, literal or comment run onto the next line (SC27-8713-03, pp. 12, 48, 58 and 117), and no page found tells what the compiler does with a character split at the end of an area",
            (Some("IBM"), true) => "IBM COBOL for Linux on x86 lets no word or literal with a multibyte character run onto the next line (SC28-3117-01, pp. 12 and 48), and no page found tells what the compiler does with a character split at the end of an area",
            // Measured with -std=default, mf and ibm in UTF-8, Shift_JIS and EUC-JP: the first bytes stay up to
            // the end of the area; outside a literal they are "not defined", in a literal which goes on they are
            // compiled (output X'C3', X'82' or X'A5' before the continuation).
            (Some("GC"), _) if end == 72 || end == VARIABLE_LAST_COLUMN => {
                let encoding = self.encoding.as_deref().unwrap_or("UTF-8");
                return format!(
                    "cobc 3.2 of GnuCOBOL keeps the bytes of the character up to column {end} and drops the others (measured), \
                     which leaves bytes that are no character of {encoding}: outside a literal it rejects them as a word which \
                     is not defined, in a literal which goes on it compiles them, and Cobaltite executes no such bytes"
                );
            }
            // "invalid indicator" after column 6 or 7 (measured).
            (Some("GC"), _) => "cobc 3.2 of GnuCOBOL rejects such a line (measured)",
            _ => "no page found tells in which area the compiler takes it",
        }
        .to_string()
    }

    /// Where the columns of the dialect are said to be bytes.
    fn bytes_evidence(&self) -> &'static str {
        let utf8 = self.encoding.as_deref() == Some("UTF-8");
        match (self.dialect, utf8) {
            (Some("MF"), false) => "Micro Focus HRCDRHCDIRCH and HRLHLHINTR01U999",
            (Some("MF"), true) => "Micro Focus, on indirect evidence: 256 bytes of source in UTF8 in free format, qEqyn_rdUHZxTI1S~ofKyA, and a column as the storage of one character, UlZubuEfG3a7MzmmzMWEYg; docs/evidence/README.md, utf8-source-columns",
            (Some("IBM"), false) => "IBM SC27-8713-03, p. 809",
            (Some("IBM"), true) => "IBM COBOL for Linux on x86 1.2, SC28-3117-01, p. 648, with a source in UTF-8, SC28-3118-01, p. 205",
            (Some("GC"), _) => "cobc 3.2 of GnuCOBOL, measured",
            _ => "for Pro*COBOL by the user's decision of 2026-12-22",
        }
    }

    /// Takes note of what [`ProgramArea::problems`] tells about a line of the format, `offset` columns
    /// on in its line, in a comment line by `*`, `/` or `|` if `comment`, a continuation line (`-` in the
    /// indicator area) if `continued`.
    fn check_columns(&mut self, line: &TokenRef, format: SourceFormat, offset: i32, comment: bool, continued: bool) {
        let text = line.text();
        let name = match format {
            SourceFormat::FIXED => "FIXED",
            SourceFormat::VARIABLE => "VARIABLE",
            _ => "TANDEM",
        };
        let resource = line.start().resource_name().map(str::to_string);
        let number = line.start().linenumber;
        let at = format!("{}line {number}", resource.as_deref().map(|r| format!("{r}: ")).unwrap_or_default());
        let note = |problems: &mut Vec<AreaProblem>, kind: &'static str, text: String| {
            problems.push(AreaProblem { resource: resource.clone(), line: number, kind, text: format!("{at}: {text}") })
        };
        let encoding = self.encoding.clone();
        if let Some(e) = encoding.as_deref().filter(|e| is_utf16(e)) {
            if self.problems.is_empty() {
                let text = format!(
                    "not supported: the format {name} in a source in {e}: the columns of this dialect are bytes of the \
                     encoding ({}), and no page found tells what a column of fixed or variable format is in UTF-16, where \
                     a character has two or four bytes (SOURCE-ENCODING\"UTF16\" of Micro Focus, GUID-8D8BB85B, says \
                     nothing of columns; docs/evidence/README.md, characters-across-the-end-of-an-area); read the source with \
                     --format FREE",
                    self.bytes_evidence()
                );
                note(&mut self.problems, "UTF-16", text);
            }
            return;
        }
        if is_plain(text) {
            return;
        }
        // The last column of each area but the last.
        let ends: &[i32] = match format {
            SourceFormat::FIXED if comment => &[6, 7],
            SourceFormat::FIXED => &[6, 7, 72],
            SourceFormat::TANDEM => &[1],
            SourceFormat::VARIABLE if !comment => &[6, 7, VARIABLE_LAST_COLUMN],
            _ => &[6, 7],
        };
        let areas = match format {
            SourceFormat::FIXED => "1 to 6, 7, 8 to 72 and 73 to 80",
            SourceFormat::TANDEM => "1 and from 2",
            _ if comment => "1 to 6, 7 and from 8",
            _ => "1 to 6, 7, 8 to 250 and from 251",
        };
        let last = ends[ends.len() - 1];
        let chars: Vec<char> = text.chars().collect();
        let mut columns = offset;
        // The delimiter of the literal which is open in the program text, if one is, and whether a
        // floating comment (`*>`) has begun.
        let (mut open, mut floating) = (None, false);
        for (i, &c) in chars.iter().enumerate() {
            let start = columns;
            if start >= last {
                return;
            }
            columns = self.advance(start, c);
            if start >= 7 && !floating {
                match open {
                    Some(d) if c == d => open = None,
                    Some(_) => {}
                    None if c == '\'' || c == '"' => open = Some(c),
                    None if c == '*' && chars.get(i + 1) == Some(&'>') => floating = true,
                    None => {}
                }
            }
            if let Some(e) = encoding.as_deref().filter(|e| !c.is_ascii() && encoded_length(c, Some(e)).is_none()) {
                // Only blanks after it, and it ends before the last area does with as many bytes as a
                // character has at most (four, in GB18030): no text after it can change its area.
                if chars[i + 1..].iter().all(|&c| c == ' ' || c == '\t') && start + 4 <= last {
                    return;
                }
                let what = match e {
                    "UTF-8" => "bytes which are no character of UTF-8".to_string(),
                    e => format!(
                        "bytes which are no character of {e}, a character which {e} does not have, or one which sequences \
                         of bytes of different lengths stand for (as JIS X 0208 and JIS X 0212 in EUC-JP)"
                    ),
                };
                let text = format!(
                    "not supported: U+{:04X} in column {} of a line in the format {name}, {what}: how many bytes it has, \
                     and so in which area the text after it is, is not known, as the columns of this dialect are bytes \
                     of the encoding ({}; docs/using/input/README.md, the encoding of the source)",
                    c as u32,
                    start + 1,
                    self.bytes_evidence()
                );
                note(&mut self.problems, "bytes", text);
                return;
            }
            if c == ' ' || c == '\t' {
                continue;
            }
            let Some(&end) = ends.iter().find(|&&end| start < end && columns > end) else { continue };
            // Blank on both sides, so in either area the same, unless a literal is open there, which fixed
            // format takes up to column 72: one which the line opens and does not close, or one which a
            // continuation line may go on with.
            if c == '\u{3000}' && (end == 72 || end == VARIABLE_LAST_COLUMN) && open.is_none() && !continued {
                continue;
            }
            let why = match encoding.as_deref() {
                Some(e) => format!("counted in bytes of {e}, across the end of column {end}, where an area of the format {name} ends (columns {areas}): {}", self.across_evidence(end)),
                None => format!(
                    "as Cobaltite counts them by its own convention, two for a character of full width, across the end of \
                     column {end}, where an area of the format {name} ends (columns {areas}): no page of the dialect gives \
                     the columns of such a character, so its area is not known"
                ),
            };
            let text = format!(
                "not supported: U+{:04X} in columns {} to {}, {why} (docs/evidence/README.md, characters-across-the-end-of-an-area)",
                c as u32,
                start + 1,
                columns
            );
            note(&mut self.problems, "across", text);
            return;
        }
    }

    /// Takes note of a double-byte space, U+3000, which CONVSPACE and NODBSPACE of Micro Focus would convert
    /// to single-byte spaces, kept as it is in a source in UTF-8 ([`Tag::KEPT_DOUBLE_BYTE_SPACES`]): CONVSPACE
    /// "converts double-byte space characters in COBOL source files to single-byte spaces on input"
    /// (HRCDRHCDIR26), two, x"2020", for the two bytes of a DBCS code (HRCDRHCDIR2J), and no page tells how
    /// many it becomes in UTF-8, where it has three bytes (docs/evidence/README.md, convspace-utf8). With fewer than three
    /// the text after it moves left by one or two columns. That matters, and the line is refused, where the
    /// space is
    /// - in the sequence number or indicator area (columns 1 to 7 of fixed and variable format): the
    ///   indicator, and so what the line is, moves;
    /// - in a literal, in any format: what the literal holds;
    /// - in the program text before other text of the line which is not a floating comment (`*>`), also
    ///   text in the two columns after the program text ends, 73 and 74 in fixed format, which would move
    ///   into it. Free format has no areas, so there only a literal counts.
    ///
    /// Not in a comment line (`*` or `/` as indicator), after a floating comment, in the identification area,
    /// or with only blanks, a floating comment or the identification area after it: the rest of the line is
    /// then comment or not read either way.
    ///
    /// Also where another problem was noted for the line: `across` is left out in a block of the
    /// precompiler ([`ProgramArea::problems_but`]), and this one is not.
    fn check_kept_spaces(&mut self, line: &TokenRef, format: SourceFormat, offset: i32, comment: bool) {
        let (number, resource) = (line.start().linenumber, line.start().resource_name());
        if self.problems.iter().any(|p| p.kind == "convspace" && p.line == number && p.resource.as_deref() == resource) {
            return;
        }
        let areas = matches!(format, SourceFormat::FIXED | SourceFormat::VARIABLE);
        let last = match format {
            SourceFormat::FIXED => 72,
            SourceFormat::VARIABLE => VARIABLE_LAST_COLUMN,
            _ => i32::MAX,
        };
        let chars: Vec<char> = line.text().chars().collect();
        let mut columns = offset;
        // The delimiter of the open literal, whether a floating comment has begun, and the column of a kept
        // space in the program text outside a literal, which counts if text follows it.
        let (mut open, mut floating, mut pending) = (None, false, None);
        let mut found = None;
        for (i, &c) in chars.iter().enumerate() {
            let start = columns;
            columns = self.advance(start, c);
            if c == '\u{3000}' {
                if areas && start < 7 {
                    found = Some((start + 1, "in the sequence number or indicator area", "in which column the indicator and the rest of the line are"));
                    break;
                }
                if comment || floating || start >= last {
                    continue;
                }
                if open.is_some() {
                    found = Some((start + 1, "in a literal", "what the literal holds"));
                    break;
                }
                if areas {
                    pending = pending.or(Some(start + 1));
                }
                continue;
            }
            if c == ' ' || c == '\t' {
                continue;
            }
            let program = !comment && !floating && start < last && (!areas || start >= 7);
            let starts_comment = program && open.is_none() && c == '*' && chars.get(i + 1) == Some(&'>');
            if let Some(column) = pending {
                // The first text after it decides: program text, or text of the identification area which
                // would move into the program text, counts; a floating comment, or text further on, does not.
                if (program && !starts_comment) || (start >= last && start < last + 2) {
                    found = Some((column, "before other text of the line", "in which column and area the text after it is"));
                }
                break;
            }
            if program {
                match open {
                    Some(d) if c == d => open = None,
                    Some(_) => {}
                    None if c == '\'' || c == '"' => open = Some(c),
                    None if starts_comment => floating = true,
                    None => {}
                }
            }
        }
        let Some((column, place, what)) = found else { return };
        let text = format!(
            "not supported: the double-byte space U+3000 in column {column}, {place}, in a source in UTF-8 with CONVSPACE and \
             NODBSPACE: CONVSPACE converts it to single-byte spaces (HRCDRHCDIR26), two, x\"2020\", for the two bytes of a \
             DBCS code (HRCDRHCDIR2J), but in UTF-8 it has three bytes, and no page tells how many it becomes, so {what} is \
             not known; NOCONVSPACE or DBSPACE keep it (docs/evidence/README.md, convspace-utf8)"
        );
        self.note(line, "convspace", text);
    }

    /// [`ProgramArea::check_kept_spaces`] for a directive (`$SET`, `>>`, ...), which was parsed before the areas
    /// were taken out of its line, so that only its leading areas reach `tokenize_line`: by its tokens, each
    /// of which has its columns. A kept space in the sequence number or indicator area, in a literal (such as
    /// the value of `$SET CONSTANT`), or before other text of the directive, which is not a comment, in the
    /// program text or the two columns after it, is refused; one in the text after the program text ends is
    /// not.
    fn check_kept_spaces_in_directive(&mut self, tree: &Rc<Tree>) {
        let all = tree.tokens();
        if !all.iter().any(|t| t.has_tag(Tag::KEPT_DOUBLE_BYTE_SPACES) && t.text().contains('\u{3000}')) {
            return;
        }
        let mut pending: Option<(TokenRef, i32)> = None;
        let mut found = None;
        for t in &all {
            let format = SourceFormat::for_token(t);
            let areas = matches!(format, SourceFormat::FIXED | SourceFormat::VARIABLE);
            let last = match format {
                SourceFormat::FIXED => 72,
                SourceFormat::VARIABLE => VARIABLE_LAST_COLUMN,
                _ => i32::MAX,
            };
            let column = t.start().column();
            if t.has_tag(Tag::END_OF_LINE) {
                pending = None;
                continue;
            }
            if let Some(i) = t.text().chars().position(|c| c == '\u{3000}').filter(|_| t.has_tag(Tag::KEPT_DOUBLE_BYTE_SPACES)) {
                let at = tokens::subtoken(t, i, i + 1).start().column();
                if areas && at <= 7 {
                    found = Some((t.clone(), at, "in the sequence number or indicator area", "in which column the indicator and the rest of the line are"));
                    break;
                }
                if at > last {
                    continue;
                }
                // Inside quotes of the token before it, as a literal is one token; else text after it in the
                // same token, or in a later one, counts.
                let chars: Vec<char> = t.text().chars().collect();
                let mut open = None;
                for &c in &chars[..i] {
                    match open {
                        Some(d) if c == d => open = None,
                        None if c == '"' || c == '\'' => open = Some(c),
                        _ => {}
                    }
                }
                if open.is_some() || (t.has_tag(Tag::STRING) && i > 0) {
                    found = Some((t.clone(), at, "in a literal", "what the literal holds"));
                    break;
                }
                let rest = &chars[i + 1..];
                let comment = rest.iter().collect::<String>().trim_start().starts_with("*>");
                // Free format has no areas: there only a literal counts, as in `check_kept_spaces`.
                if !areas {
                    continue;
                }
                if !comment && rest.iter().any(|&c| c != '\u{3000}' && !c.is_whitespace()) {
                    found = Some((t.clone(), at, "before other text of the line", "in which column and area the text after it is"));
                    break;
                }
                pending = pending.or(Some((t.clone(), at)));
                continue;
            }
            if t.has_tag(Tag::WHITESPACE) || t.text().trim().is_empty() {
                continue;
            }
            if let Some((space, at)) = pending.take() {
                // `column` counts from 1: the program text and the two columns after it, 73 and 74 in fixed
                // format, as `check_kept_spaces`, which counts from 0, has them.
                if !t.has_tag(Tag::COMMENT) && !t.text().starts_with("*>") && column <= last + 2 {
                    found = Some((space, at, "before other text of the line", "in which column and area the text after it is"));
                }
                break;
            }
        }
        // The rest of the line, if any, comes after the directive: see `check_kept_after_directive`.
        if found.is_none() {
            // Only in fixed and variable format, where a kept space can be pending.
            if let Some((space, at)) = pending {
                let start = space.start();
                self.kept_after_directive = Some((start.resource_name().map(str::to_string), start.linenumber, at, space.clone()));
            }
        }
        let Some((t, column, place, what)) = found else { return };
        if self.problems.iter().any(|p| p.kind == "convspace" && p.line == t.start().linenumber && p.resource.as_deref() == t.start().resource_name()) {
            return;
        }
        let text = format!(
            "not supported: the double-byte space U+3000 in column {column}, {place}, in a source in UTF-8 with CONVSPACE and \
             NODBSPACE: CONVSPACE converts it to single-byte spaces (HRCDRHCDIR26), two, x\"2020\", for the two bytes of a \
             DBCS code (HRCDRHCDIR2J), but in UTF-8 it has three bytes, and no page tells how many it becomes, so {what} is \
             not known; NOCONVSPACE or DBSPACE keep it (docs/evidence/README.md, convspace-utf8)"
        );
        self.note(&t, "convspace", text);
    }

    /// The rest of a line after a directive which ended with a kept double-byte space
    /// ([`ProgramArea::check_kept_spaces_in_directive`]): its first text other than blanks is refused as in
    /// [`ProgramArea::check_kept_spaces`] if it starts in the program text, but for a floating comment, or in
    /// the two columns after it (73 and 74 in fixed format).
    fn check_kept_after_directive(&mut self, t: &TokenRef) {
        let Some((resource, number, at, space)) = self.kept_after_directive.take() else { return };
        if t.start().linenumber != number || t.start().resource_name() != resource.as_deref() {
            return;
        }
        let last = if SourceFormat::for_token(t) == SourceFormat::VARIABLE { VARIABLE_LAST_COLUMN } else { 72 };
        let chars: Vec<char> = t.text().chars().collect();
        let mut columns = columns_before(t);
        for (i, &c) in chars.iter().enumerate() {
            let start = columns;
            columns = self.advance(start, c);
            if c == ' ' || c == '\t' || c == '\u{3000}' {
                continue;
            }
            let comment = start < last && c == '*' && chars.get(i + 1) == Some(&'>');
            let known = self.problems.iter().any(|p| p.kind == "convspace" && p.line == number && p.resource == resource);
            if !comment && start < last + 2 && !known {
                let text = format!(
                    "not supported: the double-byte space U+3000 in column {at}, before other text of the line, in a source in \
                     UTF-8 with CONVSPACE and NODBSPACE: CONVSPACE converts it to single-byte spaces (HRCDRHCDIR26), two, \
                     x\"2020\", for the two bytes of a DBCS code (HRCDRHCDIR2J), but in UTF-8 it has three bytes, and no page \
                     tells how many it becomes, so in which column and area the text after it is is not known; NOCONVSPACE or \
                     DBSPACE keep it (docs/evidence/README.md, convspace-utf8)"
                );
                self.note(&space, "convspace", text);
            }
            return;
        }
        // Only blanks: the rest of the line may still come.
        self.kept_after_directive = Some((resource, number, at, space));
    }

    /// Whether a problem was noted for the line already.
    fn noted(&self, line: &TokenRef) -> bool {
        let resource = line.start().resource_name().map(str::to_string);
        self.problems.iter().any(|p| p.line == line.start().linenumber && p.resource == resource)
    }

    /// Notes a problem of the line.
    fn note(&mut self, line: &TokenRef, kind: &'static str, text: String) {
        let resource = line.start().resource_name().map(str::to_string);
        let number = line.start().linenumber;
        let at = format!("{}line {number}", resource.as_deref().map(|r| format!("{r}: ")).unwrap_or_default());
        self.problems.push(AreaProblem { resource, line: number, kind, text: format!("{at}: {text}") });
    }

    /// Takes note of text after column 250 of a line of program text in the format VARIABLE, `offset`
    /// columns on in its line, which is not read as program text ([`VARIABLE_LAST_COLUMN`]). Blanks there
    /// are no text. For GnuCOBOL it is all: cobc 3.2 ignores the text after column 250 (measured with
    /// -fformat=variable and -std=default, mf and ibm). Elsewhere [`ProgramArea::problems`] tells it:
    /// - Micro Focus restricts the line to "250 single-byte or 125 double-byte characters"
    ///   (HRLHLHINTR01U999; Visual COBOL 12.0, OBGYGeKWSP4ZyaeXvNcpBQ), and no page found tells what
    ///   the compiler does with text after that (docs/evidence/README.md, variable-format-column-250);
    /// - IBM has no format VARIABLE; its extended source format, whose area B ends at column 252
    ///   (COBOL for Linux on x86 1.2, SC28-3117-01, p. 45), is another format, not supported;
    /// - for the other dialects no page found gives the length of a line in the format VARIABLE.
    fn check_beyond(&mut self, line: &TokenRef, offset: i32) {
        if self.dialect == Some("GC") || self.noted(line) {
            return;
        }
        let mut columns = offset;
        let mut beyond = None;
        for c in line.text().chars() {
            let start = columns;
            columns = self.advance(start, c);
            if start >= VARIABLE_LAST_COLUMN && c != ' ' && c != '\t' {
                beyond = Some(start + 1);
                break;
            }
        }
        let Some(column) = beyond else { return };
        let why = match self.dialect {
            Some("MF") => "Micro Focus restricts a line of variable format to \"250 single-byte or 125 double-byte characters\" (HRLHLHINTR01U999; Visual COBOL 12.0, Variable Format, OBGYGeKWSP4ZyaeXvNcpBQ), and no page found tells what the compiler does with text after that",
            Some("IBM") => "IBM has no format VARIABLE: its extended source format, whose area B ends at column 252 (COBOL for Linux on x86 1.2, SC28-3117-01, p. 45, SRCFORMAT), is another format, which Cobaltite does not support",
            _ => "no page of the dialect found gives the length of a line in the format VARIABLE, whose program text Cobaltite ends at column 250, as Micro Focus does (HRLHLHINTR01U999)",
        };
        let text = format!(
            "not supported: text in column {column} of a line in the format VARIABLE, after column 250, where its program \
             text ends: {why} (docs/evidence/README.md, variable-format-column-250)"
        );
        self.note(line, "beyond", text);
    }

    /// Takes note of a line of free format which is too long for Micro Focus, `offset` columns on in its line:
    /// - from 3.0 on "this implementation restricts the maximum length of a source line to 256 bytes of source when represented in
    ///   UTF8 encoding" (HRLHLHINTR01U008 of Visual COBOL 3.0 to 11.0; qEqyn_rdUHZxTI1S~ofKyA of 12.0);
    /// - before, to "250 single-byte or 125 double-byte characters" (the same page of Enterprise Developer 2.1 to 2.3).
    ///
    /// Blanks at its end are no text, and a comment line is not looked at.
    fn check_long_line(&mut self, line: &TokenRef, offset: i32) {
        let text = line.text();
        let is_comment = offset == 0 && text.starts_with(['*', '/']) || text.trim_start().starts_with("*>");
        if self.dialect != Some("MF") || is_comment || self.noted(line) {
            return;
        }
        let text = text.trim_end();
        let before = usize::try_from(offset).unwrap_or(0);
        let (length, longest, page) = if self.free_lines_of_250 {
            let width = |c: char| encoded_length(c, self.encoding.as_deref()).map_or(2, |n| n.min(2));
            (text.chars().map(width).sum::<usize>(), 250, "250 single-byte or 125 double-byte characters before Visual COBOL 3.0 (HRLHLHINTR01U008 of Enterprise Developer 2.1)")
        } else {
            (text.len(), 256, "256 bytes in UTF-8 (HRLHLHINTR01U008)")
        };
        let length = before + length;
        if length > longest {
            self.note(line, "beyond", format!("not supported: a line of free format with {length} bytes, as a source line has at most {page}"));
        }
    }

    /// Takes note of a continuation line (`continued`) which goes on with a literal that may not be
    /// continued:
    /// - IBM: one with a character of more than one byte in the encoding of the source, before or after
    ///   the line break: "The following items cannot be continued: ... DBCS literals, Alphanumeric literals
    ///   containing multibyte characters, National literals containing multibyte characters" (COBOL for
    ///   Linux on x86 1.2, SC28-3117-01, p. 48; national literals also p. 35); "DBCS literals, Alphanumeric
    ///   literals containing DBCS characters" (Enterprise COBOL 6.4, SC27-8713-03, p. 58). A DBCS literal
    ///   (`G"`) in any case. A literal in hexadecimal notation, which may be continued, has no such character.
    /// - Micro Focus: an N literal "can not be split over two lines" (HRLHLHDBCS01S012), a DBCS literal (`G"`)
    ///   "cannot be continued across lines" (HRLHLHDBCS01S013; Enterprise Developer 2.1, and the same in the
    ///   Japanese pages up to Visual COBOL 11.0). A mixed literal, an alphanumeric one with DBCS characters,
    ///   may be: "This restriction has been removed" (HRLHLHDBCS01S015). And of any continuation line (HRLHLHCPRO01U070): "Area A of
    ///   a continuation line must be blank", and the two characters of `X"`, `G"`, `H"` and `N"` "must be on the same line".
    ///
    /// `comment` lines are skipped, and so are blank lines, which may be anywhere (SC28-3117-01, p. 51);
    /// any other line ends what the line before left open. The program text ends at column 72, or 250 in
    /// the format VARIABLE.
    fn check_continued_literal(&mut self, line: &TokenRef, format: SourceFormat, offset: i32, comment: bool, continued: bool) {
        let ibm = match self.dialect {
            Some("IBM") => true,
            Some("MF") => false,
            _ => return,
        };
        if comment || !matches!(format, SourceFormat::FIXED | SourceFormat::VARIABLE) {
            return;
        }
        let chars: Vec<char> = line.text().chars().collect();
        // A blank line, from the indicator area on.
        let indicator_at = self.character_index_for_column(line, 6 - offset);
        if chars.get(indicator_at..).is_none_or(|rest| rest.iter().all(|c| c.is_whitespace())) {
            return;
        }
        let before = self.open_literal.take();
        let letter = self.open_prefix.take().filter(|_| continued);
        let end = if format == SourceFormat::FIXED { 72 } else { VARIABLE_LAST_COLUMN };
        let encoding = self.encoding.clone();
        let multibyte = |c: char| !c.is_ascii() && encoding.as_deref().is_none_or(|e| encoded_length(c, Some(e)).is_none_or(|n| n > 1));
        let mut columns = offset;
        // Micro Focus: the first character in area A and in the program text, and the last two with the one before them.
        let (mut in_area_a, mut first, mut last, mut second_last) = (false, None, ' ', ' ');
        // The delimiter of the open literal, its prefix (`N` or `G`, else a space), the first character of
        // more than one byte in it, the delimiter which closed the last one (a doubled one goes on with it),
        // how many literals were opened, and the first character of more than one byte in the first, which
        // goes on with the line before.
        let (mut open, mut prefix, mut wide, mut closed, mut opened, mut first_wide) = (None, ' ', None, None, 0, None);
        for (i, &c) in chars.iter().enumerate() {
            let start = columns;
            if start >= end {
                break;
            }
            columns = self.advance(start, c);
            if start < 7 {
                continue;
            }
            if !c.is_whitespace() {
                in_area_a |= start < 11;
                first = first.or(Some(c));
            }
            match open {
                Some(d) if c == d => {
                    open = None;
                    closed = Some(d);
                }
                Some(_) => {
                    if wide.is_none() && multibyte(c) {
                        wide = Some(c);
                        if opened == 1 {
                            first_wide = first_wide.or(Some(c));
                        }
                    }
                }
                None if c == '\'' || c == '"' => {
                    if closed != Some(c) {
                        opened += 1;
                        wide = None;
                        // N" or G", not as the end of a word such as XN".
                        let p = i.checked_sub(1).map(|j| chars[j].to_ascii_uppercase());
                        let word_before = i.checked_sub(2).is_some_and(|j| chars[j].is_alphanumeric() || chars[j] == '-');
                        prefix = match p {
                            Some(p @ ('N' | 'G')) if !word_before => p,
                            _ => ' ',
                        };
                    }
                    open = Some(c);
                    closed = None;
                }
                None if c == '*' && chars.get(i + 1) == Some(&'>') => break,
                None => closed = None,
            }
            if !c.is_whitespace() {
                let j = i.checked_sub(1).filter(|_| start > 7);
                (last, second_last) = (if open.is_none() && closed.is_none() { c.to_ascii_uppercase() } else { ' ' }, j.map_or(' ', |j| chars[j]));
            }
        }
        self.open_literal = open.map(|_| (wide, prefix));
        if !ibm {
            let is_alone = !second_last.is_alphanumeric() && !matches!(second_last, '-' | '_');
            self.open_prefix = Some(last).filter(|l| is_alone && matches!(l, 'X' | 'N' | 'G' | 'H'));
            let why = match (letter, first) {
                _ if continued && in_area_a => Some("not supported: text in area A, columns 8 to 11, of a line with a hyphen: \"Area A of a continuation line must be blank\" (HRLHLHCPRO01U070)".to_string()),
                (Some(l), Some(quote @ ('"' | '\''))) => Some(format!("not supported: {l} and {quote} of a literal on two lines: both characters must be on one line (HRLHLHCPRO01U070)")),
                _ => None,
            };
            if let Some(why) = why.filter(|_| !self.noted(line)) {
                self.note(line, "continued", why);
                return;
            }
        }
        let Some((before_wide, before_prefix)) = before.filter(|_| continued) else { return };
        if self.noted(line) {
            return;
        }
        let why = match (ibm, before_prefix) {
            (true, 'G') => "IBM lets no DBCS literal be continued (COBOL for Linux on x86 1.2, SC28-3117-01, p. 48; Enterprise COBOL 6.4, SC27-8713-03, p. 58)".to_string(),
            (true, _) => {
                let Some(c) = before_wide.or(first_wide) else { return };
                let encoding = encoding.as_deref().unwrap_or("UTF-8");
                format!(
                    "the literal has U+{:04X}, a character of more than one byte in {encoding}: IBM lets no alphanumeric or \
                     national literal containing multibyte characters be continued (COBOL for Linux on x86 1.2, \
                     SC28-3117-01, p. 48; of DBCS characters, Enterprise COBOL 6.4, SC27-8713-03, p. 58)",
                    c as u32
                )
            }
            (false, 'N') => "Micro Focus says that an N literal \"can not be split over two lines\" (HRLHLHDBCS01S012)".to_string(),
            (false, 'G') => "Micro Focus says that a DBCS literal \"cannot be continued across lines\" (HRLHLHDBCS01S013)".to_string(),
            (false, _) => return,
        };
        let text = format!("not supported: a continuation line which goes on with a literal that may not be continued: {why}; write the literal on one line");
        self.note(line, "continued", text);
    }

    /// With `yes`, the columns of a source are its bytes ([`crate::util::byte_encoding`]), as the dialect
    /// counts them: a katakana of half width in EUC takes two columns, § in Shift_JIS two, é in UTF-8 two
    /// and あ three. Micro Focus (HRCDRHCDIRCH, HRLHLHINTR01U999; in UTF-8 on indirect evidence,
    /// qEqyn_rdUHZxTI1S~ofKyA), IBM (Enterprise COBOL 6.4 Language Reference, SC27-8713-03, p. 809: "a byte
    /// position"; COBOL for Linux on x86 1.2, SC28-3117-01, p. 648) and cobc 3.2 of GnuCOBOL, measured, do
    /// so; docs/evidence/micro-focus.md, euc-halfwidth-kana-columns and utf8-source-columns. Without it the columns of Koopa,
    /// one for a character of half width and two for one of full width.
    pub fn with_byte_columns(self, yes: bool) -> ProgramArea {
        let encoding = if yes { byte_encoding() } else { None };
        ProgramArea { encoding: encoding.clone(), source_encoding: encoding, ..self }
    }

    /// Tabs in one column, whatever the project tells: those of Micro Focus, which are padded with
    /// spaces before, as SOURCETABSTOP tells, or else are one column (NO-SOURCETABSTOP, HRCDRHCDIRCE).
    pub fn with_tabs_in_one_column(self, yes: bool) -> ProgramArea {
        if !yes {
            return self;
        }
        ProgramArea { tab_length: 1, tab_stops: TabStops::new(), cheap_tabs: true, ..self }
    }

    /// Whether a line with `*` in its first column is a comment line after each directive, when
    /// it was or was not before: MFCOMMENT and NOMFCOMMENT in `$SET` of Micro Focus.
    pub fn with_comment_directives(self, after: impl Fn(&Rc<Tree>, bool) -> bool + 'static) -> ProgramArea {
        ProgramArea { comment_directives: Some(Box::new(after)), ..self }
    }

    /// A line with `|` in its indicator area is a comment line, the first column in free format:
    /// the directive ACUCOMMENT of Micro Focus.
    pub fn with_pipe_comments(self, yes: bool) -> ProgramArea {
        ProgramArea { pipe_comments: yes, ..self }
    }

    /// Whether a line with `|` in its indicator area is a comment line after each directive, when
    /// it was or was not before: ACUCOMMENT and NOACUCOMMENT in `$SET` of Micro Focus.
    pub fn with_pipe_directives(self, after: impl Fn(&Rc<Tree>, bool) -> bool + 'static) -> ProgramArea {
        ProgramArea { pipe_directives: Some(Box::new(after)), ..self }
    }

    /// The column in which the dialect takes the `$` of a line of directives (`$SET`, `$IF`, `$ELSE`, `$END`,
    /// `$DISPLAY`) in each format, if it has one. A directive with its `$` elsewhere is noted in
    /// [`ProgramArea::problems`]: Micro Focus takes such a line only with the `$` in column 7 in fixed and
    /// variable format and in column 1, its indicator area, in free format (`cobaltite_rules::cobsql::dollar_column`),
    /// and no page tells what its compiler does with one elsewhere. Without it a `$` may be further right, as
    /// cobc 3.2 of GnuCOBOL takes it (measured with -std=default and mf, in fixed and free format).
    pub fn with_dollar_column(self, column: impl Fn(SourceFormat) -> Option<i32> + 'static) -> ProgramArea {
        ProgramArea { dollar_column: Some(Box::new(column)), ..self }
    }

    /// Takes note of the `$` of a directive which is not in the column of [`ProgramArea::with_dollar_column`].
    fn check_dollar(&mut self, dollar: &TokenRef, format: SourceFormat) {
        let Some(column) = self.dollar_column.as_ref().and_then(|c| c(format)) else { return };
        let found = columns_before(dollar) + 1;
        if found == column || self.noted(dollar) {
            return;
        }
        let text = format!(
            "not supported: a line of directives with its $ in column {found}, in the format {}: Micro Focus takes a line \
             of $SET, $IF, $ELSE, $END or $DISPLAY only with the $ in column 7 in fixed and variable format (\"the $ \
             character must be in column 7\", HHBUCHCOMP08 of Visual COBOL 11.0; \"a dollar ($) in column 7 in \
             fixed-format source, or column 1 in free-format source\", Conditional Compilation, HRLHLHCOMP0J of Enterprise \
             Developer 2.1, dWJcfTu5q8~Ds0KaT3rEyw of Visual COBOL 11.0) and in column 1, the indicator area, in free \
             format (Free Format, qEqyn_rdUHZxTI1S~ofKyA of Visual COBOL 12.0); no page tells what the compiler does with \
             such a line (docs/evidence/micro-focus.md, mf-dollar-column)",
            format.name()
        );
        self.note(dollar, "dollar", text);
    }

    fn nxt1(&mut self) -> Option<Data> {
        if let Some(d) = self.pending.pop_front() {
            return Some(d);
        }

        let d = self.source.next()?;
        // The columns of a line are bytes of the encoding of its file (a copybook may have one of its own).
        let first = match &d {
            Data::Token(t) => Some(t.clone()),
            Data::Tree(tree) => tree.start_token(),
            _ => None,
        };
        if let Some(first) = first {
            self.encoding = self.last_file.byte_encoding(first.start().resource(), &self.source_encoding);
        }
        let t = match &d {
            Data::Token(t) => t.clone(),
            // A directive was parsed before the split into program areas, and
            // so still holds some of these.
            Data::Tree(tree) if tree.end_token().is_some_and(|t| t.has_tag(Tag::COMPILER_DIRECTIVE)) => {
                // For the lines after it; it is read before its areas are taken out of it.
                let star_in_sequence = self.comment_directives.as_ref().map_or(self.star_in_sequence, |after| after(tree, self.star_in_sequence));
                let pipe_comments = self.pipe_directives.as_ref().map_or(self.pipe_comments, |after| after(tree, self.pipe_comments));
                // Its text does not reach `tokenize_line`, only its leading areas do.
                self.check_kept_spaces_in_directive(tree);
                // The `$` of a `$SET` in a comment line follows the `*` of column 7 (HRCDRHCDIR2S).
                let in_comment = tree.descendant(&["mf", "set", "inComment"]).is_some();
                let mut stripped = Vec::new();
                strip_leading_areas(tree, &mut stripped);
                for t in stripped {
                    // The $ of $SET etc. need not be in the indicator area (column 7, or 1 in free
                    // format), and is no program text then; the dialect may not take it there.
                    let format = SourceFormat::for_token(&t);
                    let indicator = if format == SourceFormat::FREE { 0 } else { 6 };
                    if t.text() == "$" && columns_before(&t) > indicator {
                        if !in_comment {
                            self.check_dollar(&t, format);
                        }
                        self.pending.push_back(Data::Token(t));
                        continue;
                    }
                    self.tokenize_line(&t.without_tags(&[
                        Tag::PROGRAM_TEXT_AREA,
                        Tag::COMPILER_DIRECTIVE,
                        Tag::SOURCE_FORMAT_DIRECTIVE,
                        Tag::SOURCE_LISTING_DIRECTIVE,
                    ]));
                }
                self.star_in_sequence = star_in_sequence;
                self.pipe_comments = pipe_comments;
                self.pending.push_back(d);
                return self.pending.pop_front();
            }
            _ => return Some(d),
        };

        // End of lines are marked as program text, as they count towards
        // whitespace.
        if t.has_tag(Tag::END_OF_LINE) {
            self.kept_after_directive = None;
            return Some(Data::Token(t.with_tags(&[Tag::PROGRAM_TEXT_AREA])));
        }
        if self.kept_after_directive.is_some() {
            self.check_kept_after_directive(&t);
        }

        // Anything which already has program area information gets passed
        // along as-is (e.g. parts of a line seen again after a COPY).
        if t.has_any_tag(&AREA_TAGS) || t.has_any_tag(&COBOL_AREA_TAGS) {
            return Some(d);
        }

        self.tokenize_line(&t);
        self.pending.pop_front()
    }

    /// The token need not start the line: it may also be what follows a
    /// directive. Areas are set by the position on the line.
    fn tokenize_line(&mut self, line: &TokenRef) {
        let text = line.text();
        if text.is_empty() {
            // No text. Shouldn't really happen; but better safe than sorry.
            self.pending.push_back(Data::Token(line.clone()));
            return;
        }

        let format = SourceFormat::for_token(line);
        let offset = columns_before(line);

        // The debugging indicator of GnuCOBOL. It may be anywhere on the
        // line, and works in all formats. (Java did not know it.)
        let program_text_from =
            if format == SourceFormat::FREE { 0 } else { self.character_index_for_column(line, 7 - offset) };
        if let Some(end) = debugging_indicator_end(text, program_text_from).filter(|_| offset < 7) {
            let indicator = tokens::subtoken(line, 0, end);
            self.pending.push_back(Data::Token(indicator.with_tags(&[Tag::INDICATOR_AREA, format.tag()])));
            if end < line.len() {
                let rest = tokens::subtoken_from(line, end);
                self.pending.push_back(Data::Token(rest.with_tags(&[Tag::COMMENT, format.tag()])));
            }
            return;
        }

        if format == SourceFormat::FREE && line.has_tag(Tag::KEPT_DOUBLE_BYTE_SPACES) {
            let comment = offset == 0 && matches!(text.chars().next(), Some('*' | '/'));
            self.check_kept_spaces(line, format, offset, comment);
        }

        match format {
            // An indicator can only be at the start of the line.
            SourceFormat::FREE if offset > 0 => {
                self.check_long_line(line, offset);
                self.extract_all(line, Tag::PROGRAM_TEXT_AREA)
            }
            SourceFormat::FREE => {
                self.check_long_line(line, 0);
                let mut chars = text.chars();
                let c = chars.next().unwrap_or(' ');
                if c == 'D' || c == 'd' {
                    // Only an indicator if followed by a space. (Java would
                    // throw on a line holding just "D"; here that line is
                    // program text.)
                    if chars.next() == Some(' ') {
                        self.extract(line, 0, 1, Tag::INDICATOR_AREA, format);
                        self.extract(line, 1, None, Tag::COMMENT, format);
                    } else {
                        self.extract_all(line, Tag::PROGRAM_TEXT_AREA);
                    }
                } else if indicates_comment(c) || (c == '|' && self.pipe_comments) {
                    self.extract(line, 0, 1, Tag::INDICATOR_AREA, format);
                    self.extract(line, 1, None, Tag::COMMENT, format);
                } else {
                    self.extract_all(line, Tag::PROGRAM_TEXT_AREA);
                }
            }
            SourceFormat::FIXED | SourceFormat::VARIABLE | SourceFormat::TANDEM => {
                let indicator_column = if format == SourceFormat::TANDEM { 0 } else { 6 };
                let (indicator_from, text_from, text_to) =
                    (indicator_column - offset, indicator_column + 1 - offset, 72 - offset);
                self.extract(line, -offset, indicator_from, Tag::SEQUENCE_NUMBER_AREA, format);
                let indicator = self.extract(line, indicator_from, text_from, Tag::INDICATOR_AREA, format);
                let first = text.chars().next().filter(|_| self.star_in_sequence && offset == 0 && format != SourceFormat::TANDEM);
                // A tab too, below the space, where it was kept as one character: see [`ProgramArea::with_comments_by_sequence_numbers`].
                let is_starred = matches!(first, Some(c) if c == '*' || c < ' ');
                let line_is_comment =
                    is_starred || indicator.as_ref().and_then(|i| i.char_at(0)).is_some_and(|c| indicates_comment(c) || (c == '|' && self.pipe_comments));
                let area = if line_is_comment { Tag::COMMENT } else { Tag::PROGRAM_TEXT_AREA };
                // Not a debugging line, which is program text WITH DEBUGGING MODE.
                let all_comment = is_starred || indicator.as_ref().and_then(|i| i.char_at(0)).is_some_and(|c| matches!(c, '*' | '/') || (c == '|' && self.pipe_comments));
                if !is_starred {
                    let continued = indicator.as_ref().and_then(|i| i.char_at(0)) == Some('-');
                    self.check_columns(line, format, offset, all_comment, continued);
                    if format == SourceFormat::VARIABLE && !all_comment {
                        self.check_beyond(line, offset);
                    }
                    self.check_continued_literal(line, format, offset, all_comment, continued);
                    if line.has_tag(Tag::KEPT_DOUBLE_BYTE_SPACES) {
                        self.check_kept_spaces(line, format, offset, all_comment);
                    }
                }
                if format == SourceFormat::VARIABLE && !all_comment {
                    // The program text ends at column 250; the text after it is no program text.
                    let last = VARIABLE_LAST_COLUMN - offset;
                    self.extract(line, text_from, Some(last), area, format);
                    self.extract(line, last.max(text_from), None, Tag::IDENTIFICATION_AREA, format);
                } else if format == SourceFormat::FIXED {
                    let program_text = self.extract(line, text_from, Some(text_to), area, format);
                    let identification = self.extract(line, text_to, None, Tag::IDENTIFICATION_AREA, format);
                    if let Some(identification) = identification.filter(|_| !line_is_comment) {
                        self.note_cut(program_text.as_ref(), &identification, line);
                    }
                } else {
                    self.extract(line, text_from, None, area, format);
                }
            }
        }
    }

    /// Columns are relative to the start of the token. Without an end this
    /// takes the rest of it.
    fn extract(&mut self, line: &TokenRef, start: i32, end: impl Into<Option<i32>>, tag: Tag, format: SourceFormat) -> Option<TokenRef> {
        let columns = self.width_in_columns(line);
        let end = end.into();
        if start >= columns || end.is_some_and(|e| e <= 0) {
            return None;
        }
        let start_index = self.character_index_for_column(line, start);
        let end_index = end.map_or(line.len(), |e| self.character_index_for_column(line, e));
        if end_index <= start_index {
            return None;
        }
        let extracted = tokens::subtoken(line, start_index, end_index).tagged(&[tag, format.tag()]);
        self.pending.push_back(Data::Token(extracted.clone()));
        Some(extracted)
    }

    fn extract_all(&mut self, line: &TokenRef, tag: Tag) {
        self.pending.push_back(Data::Token(line.with_tags(&[tag])));
    }

    /// How many columns wide is the line, applying tab stops and tab length
    /// to tab characters ? Tab stops take precedence.
    fn width_in_columns(&self, line: &TokenRef) -> i32 {
        let text = line.text();
        if is_plain(text) {
            return text.len() as i32;
        }
        if self.cheap_tabs {
            return width_in_source_columns(text, self.encoding.as_deref());
        }
        let offset = columns_before(line);
        text.chars().fold(offset, |columns, c| self.advance(columns, c)) - offset
    }

    /// Tab stops are counted from the start of the line.
    fn advance(&self, columns: i32, c: char) -> i32 {
        column_after(columns, c, self.tab_length, &self.tab_stops, self.encoding.as_deref())
    }

    /// The inverse of `width_in_columns`: which character index matches the
    /// given column ?
    fn character_index_for_column(&self, line: &TokenRef, column: i32) -> usize {
        if column <= 0 {
            return 0;
        }
        let text = line.text();
        if is_plain(text) {
            return (column as usize).min(text.len());
        }
        if self.cheap_tabs {
            let encoding = self.encoding.as_deref();
            return if column < width_in_source_columns(text, encoding) { char_index_for_source_column(text, column, encoding) } else { line.len() };
        }
        let offset = columns_before(line);
        let mut columns = offset;
        for (i, c) in text.chars().enumerate() {
            if column + offset <= columns {
                return i;
            }
            columns = self.advance(columns, c);
        }
        line.len()
    }
}

impl Source for ProgramArea {
    fn next(&mut self) -> Option<Data> {
        match self.unseen.pop() {
            Some(d) => Some(d),
            None => self.nxt1(),
        }
    }

    fn unshift(&mut self, data: Data) {
        self.unseen.push(data)
    }

    fn close(&mut self) {
        self.source.close()
    }

    fn inner(&mut self) -> Option<&mut dyn Source> {
        Some(self.source.as_mut())
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cobaltite_core::sources::ListSource;
    use cobaltite_core::{Position, Token};

    /// A kept double-byte space (CONVSPACE and NODBSPACE in UTF-8, HRCDRHCDIR26, HRCDRHCDIR2J) in columns 6 to 8 of
    /// a line of a block of EXEC SQL in fixed format: `across` is left out there for the precompiler
    /// (`problems_but`), and `convspace` still refuses the line (T0218).
    #[test]
    fn kept_spaces_across_an_area_in_a_block_hrcdrhcdir26() {
        let text = "     \u{3000}EXEC SQL DELETE FROM T";
        let n = text.chars().count() as i32;
        let line = Token::new(text, Position::new(None, 0, 1, 1), Position::new(None, n - 1, 1, n), &[Tag::FIXED, Tag::KEPT_DOUBLE_BYTE_SPACES]);
        let source = ListSource::new([Data::Token(line)]);
        let mut area = ProgramArea::new(Box::new(source), 1, TabStops::new()).with_byte_columns(true).with_dialect("MF");
        while area.next().is_some() {}
        let kinds: Vec<&str> = area.problems().iter().map(|p| p.kind).collect();
        assert_eq!(kinds, ["across", "convspace"]);
        let block = [(None, 1)];
        let told = area.problems_but(&[], &block, true);
        assert_eq!(told.len(), 1, "{told:?}");
        assert!(told[0].text.starts_with("line 1: not supported: the double-byte space U+3000 in column 6, in the sequence number or indicator area"), "{told:?}");
    }
}
