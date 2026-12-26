//! What the translation has to know of a block of PL/SQL: which elements of host tables it has as arguments of calls which may
//! not run (T0686).

use cobaltite_runtime::sql::{PLSQL_NO_CALL, PLSQL_READ_ONLY};

/// The words and signs of a block, in upper case: a host variable with its colon, `:=`, and what is in quotes as one quote.
fn pieces(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let is_word = |c: char| c.is_alphanumeric() || matches!(c, '_' | '$' | '#');
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        let mut j = i + 1;
        if c.is_whitespace() {
            i = j;
            continue;
        }
        if c == '-' && next == Some('-') {
            i = (i..chars.len()).find(|&j| chars[j] == '\n').unwrap_or(chars.len());
            continue;
        }
        if c == '/' && next == Some('*') {
            i = (i + 2..chars.len()).find(|&j| chars[j] == '*' && chars.get(j + 1) == Some(&'/')).map_or(chars.len(), |j| j + 2);
            continue;
        }
        if c == '\'' || c == '"' {
            // A doubled quote is one of its characters.
            while j < chars.len() && (chars[j] != c || chars.get(j + 1) == Some(&c)) {
                j += if chars[j] == c { 2 } else { 1 };
            }
            out.push(c.to_string());
            i = j + 1;
            continue;
        }
        if c == ':' && next == Some('=') {
            j += 1;
        } else if c == ':' && next.is_some_and(is_word) {
            while j < chars.len() && (is_word(chars[j]) || matches!(chars[j], '-' | '.')) {
                j += 1;
            }
        } else if is_word(c) {
            while j < chars.len() && is_word(chars[j]) {
                j += 1;
            }
        }
        out.push(chars[i..j].iter().collect::<String>().to_uppercase());
        i = j;
    }
    out
}

/// The constructs of a block.
struct Block {
    pieces: Vec<String>,
    /// For each piece the BEGIN, IF, CASE or LOOP which it is right in, by its piece.
    within: Vec<Option<usize>>,
    /// The BEGINs of blocks with a handler, and of subprograms, whose statements may not run although the block ends well.
    perhaps: Vec<usize>,
    /// Whether a GOTO or RETURN can leave out what comes after it.
    leaves: bool,
}

impl Block {
    fn of(text: &str) -> Block {
        let pieces = pieces(text);
        let is = |p: usize, w: &str| pieces.get(p).is_some_and(|x| x == w);
        let mut within = vec![None; pieces.len()];
        let mut perhaps = Vec::new();
        let mut leaves = false;
        let mut open: Vec<usize> = Vec::new();
        // Whether a PROCEDURE or FUNCTION is being declared, and for each whose BEGIN is still to come how many constructs are open around it.
        let mut header = false;
        let mut coming: Vec<usize> = Vec::new();
        let mut p = 0;
        while p < pieces.len() {
            within[p] = open.last().copied();
            match pieces[p].as_str() {
                "PROCEDURE" | "FUNCTION" => header = true,
                ";" => header = false,
                "IS" | "AS" if header => {
                    coming.push(open.len());
                    header = false;
                }
                "BEGIN" => {
                    if coming.last() == Some(&open.len()) {
                        coming.pop();
                        perhaps.push(p);
                    }
                    open.push(p);
                }
                "IF" | "CASE" | "LOOP" => open.push(p),
                "EXCEPTION" => perhaps.extend(within[p]),
                "GOTO" => leaves = true,
                "RETURN" if is(p + 1, ";") => leaves = true,
                "END" => {
                    // END IF, END CASE and END LOOP. A LOOP after the END of a CASE expression begins a loop, WHILE X = CASE ... END LOOP.
                    let closed = open.pop();
                    if closed.is_some_and(|o| pieces[o] != "BEGIN" && is(p + 1, &pieces[o])) {
                        p += 1;
                        within[p] = open.last().copied();
                    }
                }
                _ => {}
            }
            p += 1;
        }
        Block { pieces, within, perhaps, leaves }
    }

    fn is(&self, p: usize, w: &str) -> bool {
        self.pieces.get(p).is_some_and(|x| x == w)
    }

    /// Whether the piece `p` surely runs when the block ends well.
    fn runs(&self, p: usize) -> bool {
        let Some(o) = self.within[p] else { return !self.leaves };
        let before = |w: &str| !(o..p).any(|q| self.within[q] == Some(o) && self.is(q, w));
        let here = match self.pieces[o].as_str() {
            "BEGIN" => !self.perhaps.contains(&o),
            // The condition of IF, and the selector of CASE.
            "IF" => before("THEN"),
            "CASE" => before("WHEN"),
            _ => self.counts(o) && !(o..self.pieces.len()).take_while(|&q| !(self.is(q, "END") && self.within[q] == Some(o))).any(|q| ["EXIT", "CONTINUE"].contains(&self.pieces[q].as_str())),
        };
        here && self.runs(o)
    }

    /// Whether the LOOP `o` is that of FOR I IN a .. b LOOP, of numbers with which it runs.
    fn counts(&self, o: usize) -> bool {
        let number = |p: usize| self.pieces[p].parse::<u32>().ok();
        o >= 7
            && self.is(o - 7, "FOR")
            && self.is(o - 5, "IN")
            && self.is(o - 3, ".")
            && self.is(o - 2, ".")
            && matches!((number(o - 4), number(o - 1)), (Some(a), Some(b)) if a <= b)
    }

    /// The name of the call which has the piece `p` as an argument, by the piece at which it begins; none for a function of SQL, which only reads.
    fn call(&self, p: usize) -> Option<usize> {
        let mut depth = 0;
        let mut q = p.checked_sub(1)?;
        while depth > 0 || !self.is(q, "(") {
            match self.pieces[q].as_str() {
                ")" => depth += 1,
                "(" => depth -= 1,
                ";" => return None,
                _ => {}
            }
            q = q.checked_sub(1)?;
        }
        let last = q.checked_sub(1)?;
        let is_name = |p: usize| self.pieces[p].starts_with(|c: char| c == '"' || c.is_alphanumeric() || c == '_');
        if !is_name(last) {
            return None;
        }
        let mut first = last;
        while first >= 2 && (self.is(first - 1, ".") || self.is(first - 1, "@")) && is_name(first - 2) {
            first -= 2;
        }
        let name = self.pieces[first..=last].concat();
        (!PLSQL_NO_CALL.contains(&name.as_str()) && !PLSQL_READ_ONLY.contains(&name.as_str())).then_some(first)
    }

    /// Whether AND or OR before the piece `p` in its statement can leave it out.
    fn short_circuit(&self, p: usize) -> bool {
        const STARTS: &[&str] = &[";", "BEGIN", "THEN", "ELSE", "LOOP", "IF", "ELSIF", "WHILE", "WHEN"];
        self.pieces[..p].iter().rev().take_while(|x| !STARTS.contains(&x.as_str())).any(|x| x == "AND" || x == "OR")
    }
}

/// The host tables, in upper case and without the colon, of which the static block of PL/SQL `text` has an element, `:E(1)`, as an argument of a
/// call which may not run although the block ends well: in a branch, a loop, a subprogram or a block with a handler, or after what can leave them.
/// Only with a number as subscript: with another one, as the index of a loop, `CobolDatabase.named` knows that the loop runs over all the
/// elements, or Java refuses an empty one after the block.
pub(crate) fn elements_of_calls_which_may_not_run(text: &str) -> Vec<String> {
    let block = Block::of(text);
    let mut found: Vec<String> = Vec::new();
    for (p, piece) in block.pieces.iter().enumerate() {
        let Some(name) = piece.strip_prefix(':').filter(|n| !n.is_empty() && *n != "=") else { continue };
        // After its indicator, :E:I(1) or :E INDICATOR :I(1).
        let mut q = p + 1;
        if block.is(q, "INDICATOR") {
            q += 1;
        }
        if block.pieces.get(q).is_some_and(|x| x.starts_with(':') && x.len() > 1 && x != ":=") {
            q += 1;
        }
        let number = block.is(q, "(") && block.pieces.get(q + 1).is_some_and(|x| x.chars().all(|c| c.is_ascii_digit())) && block.is(q + 2, ")");
        if !number || found.iter().any(|f| f == name) {
            continue;
        }
        if block.call(p).is_some_and(|first| !block.runs(first) || block.short_circuit(first)) {
            found.push(name.to_string());
        }
    }
    found
}
