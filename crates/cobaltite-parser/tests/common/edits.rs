//! Random changes to programs, such as somebody makes in an editor.

/// Always gives the same numbers for the same start (xorshift).
pub struct Random(u64);

impl Random {
    pub fn new(start: u64) -> Random {
        Random(start.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1)
    }

    pub fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as usize % n.max(1)
    }

    pub fn pick<'a, T>(&mut self, all: &'a [T]) -> &'a T {
        &all[self.below(all.len())]
    }
}

const CHARACTERS: [&str; 26] = [
    ".", ".", ".", ". ", " ", " ", "'", "\"", "'", ",", ";", "-", "(", ")", ":", "=", "==", "*", "*>", "1", "9", "A", "X", "\t", "\n", "é",
];

const WORDS: [&str; 64] = [
    "MOVE", "TO", "IF", "ELSE", "END-IF", "PERFORM", "END-PERFORM", "ADD", "EVALUATE", "WHEN", "END-EVALUATE", "EXEC SQL", "END-EXEC",
    "EXEC CICS", "NOT", "THEN", "NEXT SENTENCE", "SECTION", "SECTION.", "DIVISION", "DIVISION.", "PROCEDURE DIVISION.", "DATA DIVISION.",
    "WORKING-STORAGE SECTION.", "EXIT", "EXIT.", "GO TO", "STOP RUN", "STOP RUN.", "END PROGRAM", "IDENTIFICATION DIVISION.", "PROGRAM-ID. X.",
    "DECLARATIVES.", "END DECLARATIVES.", "REPLACE ==A== BY ==B==.", "REPLACE OFF.", "COPY", "COPY SOME.", "REPLACING", "PIC", "PIC X(10).",
    "PIC 9(3)V99.", "VALUE", "01", "05", "77", "88", "66", "FILLER", "REDEFINES", "OCCURS", "TIMES", "ZERO", "FUNCTION", "UPON", "END",
    "COMPUTE", "ENTRY", "USE", "DECIMAL-POINT IS COMMA.", "SPECIAL-NAMES.", "AUTHOR.", "FD", "EJECT",
];

const LINES: [&str; 34] = [
    "",
    "      * A comment.",
    "      *",
    "      D    DISPLAY 'DEBUG'.",
    "      -    'GOES ON'.",
    "      -    GOES-ON.",
    "      /",
    "           .",
    "       NEW-PARAGRAPH.",
    "       NEW-SECTION SECTION.",
    "           MOVE 1 TO A.",
    "           MOVE 1 TO A",
    "           IF A = 1",
    "           ELSE",
    "           END-IF",
    "           DISPLAY 'TEXT', \"MORE\".",
    "           COPY SOME.",
    "           COPY MANY REPLACING ==:TAG:== BY ==WS==.",
    "           COPY MISSING.",
    "           REPLACE ==MOVE== BY ==ADD==.",
    "           REPLACE ==A== BY ==B, B==.",
    "           REPLACE OFF.",
    "           EXEC SQL INCLUDE SOME END-EXEC.",
    "           EXEC SQL SELECT A INTO :B FROM C END-EXEC.",
    "      $SET SOURCEFORMAT\"FREE\"",
    "      $SET SOURCEFORMAT\"FIXED\"",
    "       >>SOURCE FORMAT IS FREE",
    "       >>IF A DEFINED",
    "       >>END-IF",
    "       01  NEW-RECORD.",
    "           05  NEW-ITEM  PIC X(5) VALUE 'ABCDE'.",
    "       PROCEDURE DIVISION.",
    "       END PROGRAM X.",
    "           EJECT",
];

/// Makes one change.
pub fn change(text: &str, random: &mut Random) -> String {
    let mut lines: Vec<String> = text.split('\n').map(String::from).collect();
    let at = random.below(lines.len());
    match random.below(16) {
        0 | 1 => drop(lines.remove(at)),
        2 => lines.insert(at, lines[at].clone()),
        3 | 4 => lines.insert(at, random.pick(&LINES).to_string()),
        5 => lines[at] = random.pick(&LINES).to_string(),
        6 => {
            let line = lines.remove(at);
            lines.insert(random.below(lines.len() + 1), line);
        }
        7 => {
            let end = (at + random.below(12)).min(lines.len());
            let part = lines[at..end].to_vec();
            if random.below(2) == 0 {
                lines.drain(at..end);
            }
            let to = random.below(lines.len() + 1);
            lines.splice(to..to, part);
        }
        // Without its period, or with one.
        8 => {
            let line = lines[at].trim_end().to_string();
            lines[at] = line.strip_suffix('.').map(String::from).unwrap_or(line + ".");
        }
        kind => lines[at] = change_line(&lines[at], kind, random),
    }
    lines.join("\n")
}

fn change_line(line: &str, kind: usize, random: &mut Random) -> String {
    let mut characters: Vec<char> = line.chars().collect();
    // Mostly in the program text.
    let first = if random.below(8) == 0 { 0 } else { 7.min(characters.len()) };
    let at = first + random.below(characters.len() - first + 1);
    match kind {
        9 | 10 => drop(characters.splice(at..at, random.pick(&CHARACTERS).chars())),
        11 if at < characters.len() => drop(characters.remove(at)),
        12 => {
            let end = (at + 1 + random.below(8)).min(characters.len());
            drop(characters.splice(at.min(end)..end, random.pick(&CHARACTERS).chars()));
        }
        // A word, in place of another one or not.
        _ => {
            let is_word = |c: &char| c.is_alphanumeric() || *c == '-';
            let start = characters[..at].iter().rposition(|c| !is_word(c)).map_or(0, |i| i + 1);
            let length = characters[start..].iter().take_while(|c| is_word(c)).count();
            let replaced = if random.below(3) == 0 { 0 } else { length };
            let new = if random.below(5) == 0 { String::new() } else { format!("{} ", random.pick(&WORDS)) };
            drop(characters.splice(start..start + replaced, new.chars()));
        }
    }
    characters.into_iter().collect()
}

/// Goes on from a program by many changes, and back to it now and then.
pub struct Editor {
    first: String,
    pub text: String,
    random: Random,
}

impl Editor {
    pub fn new(program: &str, start: u64) -> Editor {
        let first = program.replace("\r\n", "\n");
        Editor { text: first.clone(), first, random: Random::new(start) }
    }

    /// `is_valid` tells what became of the text as it is now. Changes to one
    /// which cannot be parsed tell less, so these are mostly taken back.
    pub fn edit(&mut self, is_valid: bool) -> &str {
        if self.random.below(if is_valid { 12 } else { 3 }) == 0 {
            self.text = self.first.clone();
            if self.random.below(2) == 0 {
                return &self.text;
            }
        }
        for _ in 0..1 + self.random.below(6) / 5 {
            self.text = change(&self.text, &mut self.random);
        }
        &self.text
    }
}
