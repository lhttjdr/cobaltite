//! Parsing one file, from settings to `koopa_api` results. A session owns
//! the (non-`Send`) grammars, so it lives on a single thread.

use std::path::{Path, PathBuf};
use std::time::Instant;

use koopa_api::{ApiError, Message, ParseResult, ParserSettings, Severity, SourceFormat as ApiFormat};
use koopa_cobol::{SourceFormat, TabStops};
use koopa_core::sources::line_endings;
use koopa_xpath::Mode;

use crate::convert::{self, Retained};
use crate::grammars::GrammarCache;
use crate::parser::{GrammarParser, ParseOptions, Parser};

#[derive(Default)]
pub struct Session {
    grammars: GrammarCache,
}

/// A parse result (with `parse_id` 0) and what is kept for queries.
pub struct Parsed {
    pub result: ParseResult,
    pub retained: Retained,
}

/// Reads a source file the way Koopa does (`Files.getReader`).
pub fn read_source(path: &str) -> Result<String, ApiError> {
    koopa_core::util::read_source_file(path).map_err(|e| ApiError::new(format!("{path}: {e}")))
}

fn has_extension(path: &str, extensions: &[String]) -> bool {
    let ext = Path::new(path).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    extensions.iter().any(|e| e.trim().trim_start_matches('.').to_lowercase() == ext)
}

/// Guesses the source format: fixed if (nearly) all non-blank lines have a
/// sequence number area of digits/spaces and a valid indicator.
pub fn guess_format(text: &str) -> SourceFormat {
    let (mut fixed, mut other) = (0usize, 0usize);
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let chars: Vec<char> = line.chars().take(7).collect();
        let seq_ok = chars.iter().take(6).all(|c| c.is_ascii_digit() || *c == ' ');
        let ind_ok = chars.len() < 7 || matches!(chars[6], ' ' | '*' | '/' | '-' | 'D' | 'd' | '$');
        if seq_ok && ind_ok {
            fixed += 1;
        } else {
            other += 1;
        }
    }
    if fixed >= other * 9 {
        SourceFormat::FIXED
    } else {
        SourceFormat::FREE
    }
}

/// The parse options for a file.
pub fn options(path: &str, text: &str, settings: &ParserSettings) -> Result<ParseOptions, ApiError> {
    let format = match settings.format {
        ApiFormat::Fixed => SourceFormat::FIXED,
        ApiFormat::Free => SourceFormat::FREE,
        ApiFormat::Variable => SourceFormat::VARIABLE,
        ApiFormat::Auto => guess_format(text),
    };
    let stops = settings.tab_stops.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(",");
    let tab_stops = TabStops::from_csv(&stops).map_err(ApiError::new)?;
    let line_endings = match settings.line_endings.trim() {
        "" => line_endings::defaults(),
        def => line_endings::decode_choices(def)
            .filter(|c| c.iter().any(|l| !l.is_empty()))
            .ok_or_else(|| ApiError::new(format!("Invalid line endings: {def}")))?,
    };
    Ok(ParseOptions {
        format,
        copybook: has_extension(path, &settings.copybook_extensions),
        tab_length: settings.tab_length.max(1) as i32,
        tab_stops,
        line_endings,
        sticky_line_endings: settings.sticky_line_endings,
        preprocessing: settings.preprocessing,
        copybook_paths: settings.copybook_paths.iter().map(PathBuf::from).collect(),
    })
}

impl Session {
    /// The parser to use for the given settings. This is the swap point for
    /// the `CobolParser` port (see the TODO in [`crate::parser`]).
    fn parser(&mut self, settings: &ParserSettings) -> Result<Box<dyn Parser>, ApiError> {
        let set = self.grammars.get(settings)?;
        Ok(Box::new(GrammarParser { grammars: set.grammars.clone(), cobol: set.ids.cobol }))
    }

    /// Parses `text` as the contents of `path`.
    pub fn parse_text(&mut self, path: &str, text: String, settings: &ParserSettings) -> Result<Parsed, ApiError> {
        let started = Instant::now();
        let opts = options(path, &text, settings)?;
        let parser = self.parser(settings)?;
        let outcome = parser.parse(&text, path, &opts);
        let accepted = outcome.accepted;
        let mode = if settings.java_xpath { Mode::Java } else { Mode::Standard };
        let mut c = convert::convert(outcome, path, mode);
        if opts.preprocessing {
            c.messages.push(Message {
                severity: Severity::Warning,
                text: "Preprocessing (COPY/REPLACE) is not supported by this backend yet; \
                       the file was parsed without it."
                    .into(),
                line: None,
                column: None,
                start: None,
                end: None,
                token_text: None,
                resource: Some(path.to_string()),
            });
        }
        let result = ParseResult {
            parse_id: 0,
            file: path.to_string(),
            name: Path::new(path).file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(),
            text,
            valid_input: accepted,
            tokens: c.tokens,
            tree: c.tree,
            outline: c.outline,
            messages: c.messages,
            metrics: c.metrics,
            elapsed_ms: started.elapsed().as_millis() as u64,
        };
        Ok(Parsed { result, retained: c.retained })
    }

    pub fn parse_file(&mut self, path: &str, settings: &ParserSettings) -> Result<Parsed, ApiError> {
        let text = read_source(path)?;
        self.parse_text(path, text, settings)
    }
}
