//! A made up repository of Pro*COBOL programs for Micro Focus, as large as one likes, for measuring
//! how long a scan of a whole repository takes and how much memory it needs.
//!
//! - `copy/`: shared copybooks. `RECnn.cpy` are records whose names begin with `:TAG:`, each copied
//!   with `REPLACING ==:TAG:== BY ==...==` by many programs; `ERRnn.cpy` are paragraphs which
//!   handle an error of SQL, copied into the procedure division the same way.
//! - `PGMnnnn.pco`: programs of about the lines asked for, with `EXEC SQL` (SELECT INTO, cursors,
//!   INSERT, UPDATE, DELETE, COMMIT), nested statements, and CALLs of the other programs.
//!
//! - With [`write_corpus_with`] and `members`, the records which the SQL uses are members of
//!   `EXEC SQL INCLUDE`, `copy/Rnn<tag>.cob`, one for each record and prefix, as Pro*COBOL reads
//!   host variables only there ("files included with the COPY command should not contain definitions
//!   of Host variables", Programmer's Guide 26, 2.2.8, GUID-0499C071); one record of `PGM0000` stays
//!   a COPY, which `check` refuses where the SQL uses it. The error paragraphs are members too,
//!   `copy/Enn<number of the program>.cob`, as their EXEC SQL is not read in a copybook of COPY.
//!
//! Everything comes from the number of each program, so the same arguments give the same files.
//! Check it with `--dialect MF --sql oracle --preprocess -I copy`.

#![allow(dead_code)]

use std::fmt::Write as _;
use std::path::Path;

/// The number of shared record copybooks for that many programs: one for about each ten, at least 8.
pub fn records(programs: usize) -> usize {
    (programs / 10).max(8)
}

/// Writes the corpus to `dir`, and gives the number of lines written, those of the copybooks
/// counted once.
pub fn write_corpus(dir: &Path, programs: usize, lines: usize) -> usize {
    write_corpus_with(dir, programs, lines, false)
}

/// The same, with the records of the programs as members of `EXEC SQL INCLUDE` if `members`.
pub fn write_corpus_with(dir: &Path, programs: usize, lines: usize, members: bool) -> usize {
    let copy = dir.join("copy");
    std::fs::create_dir_all(&copy).unwrap();
    let mut written = 0;
    for n in 0..records(programs) {
        let text = record(n);
        written += text.lines().count();
        std::fs::write(copy.join(format!("REC{n:02}.cpy")), text).unwrap();
    }
    for n in 0..ERRORS {
        let text = error_paragraph(n);
        written += text.lines().count();
        std::fs::write(copy.join(format!("ERR{n:02}.cpy")), text).unwrap();
    }
    if members {
        // Each record with each prefix which a program gives it, once.
        let mut written_members = std::collections::BTreeSet::new();
        for n in 0..programs {
            let uses = tags(n, records(programs)).into_iter().chain([(linkage(n, programs), "LK".to_string())]);
            for (record, tag) in uses {
                if written_members.insert((record, tag.clone())) {
                    let text = record_member(record, &tag);
                    written += text.lines().count();
                    std::fs::write(copy.join(format!("{}.cob", member_name(record, &tag))), text).unwrap();
                }
            }
        }
    }
    if members {
        // The error paragraphs have EXEC SQL, which Pro*COBOL reads in members of EXEC SQL INCLUDE only.
        for (n, e) in (0..programs).flat_map(|n| (0..ERRORS).map(move |e| (n, e))) {
            let text = error_paragraph(e).replace(":TAG:", &format!("PGM{n:04}"));
            written += text.lines().count();
            std::fs::write(copy.join(format!("E{e:02}{n:04}.cob")), text).unwrap();
        }
    }
    for n in 0..programs {
        let text = program_with(n, programs, lines, members);
        written += text.lines().count();
        std::fs::write(dir.join(format!("PGM{n:04}.pco")), text).unwrap();
    }
    written
}

const ERRORS: usize = 4;

/// A small generator of numbers, the same for the same seed.
struct Numbers(u64);

impl Numbers {
    fn new(seed: usize) -> Numbers {
        Numbers((seed as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    fn below(&mut self, n: usize) -> usize {
        // xorshift64*
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 33) as usize % n
    }
}

/// The record copybook `n`: the fields every record has, which the SQL uses, and 10 to 60 more.
pub fn record(n: usize) -> String {
    let mut r = Numbers::new(1000 + n);
    let mut s = format!(
        "      * Record {n:02}, shared: COPY REC{n:02} REPLACING ==:TAG:== BY ==name==.
       01  :TAG:-RECORD.
           05  :TAG:-ID                 PIC S9(9) COMP.
           05  :TAG:-NAME               PIC X(30).
           05  :TAG:-AMOUNT             PIC S9(7)V99 COMP-3.
           05  :TAG:-STATE              PIC X.
               88  :TAG:-ACTIVE         VALUE 'A' 'B'.
               88  :TAG:-CLOSED         VALUE 'C' THRU 'F'.
           05  :TAG:-CHANGED            PIC X(10).
           05  :TAG:-LINES OCCURS 12 TIMES INDEXED BY :TAG:-IX.
               10  :TAG:-LINE-AMOUNT    PIC S9(5)V99 COMP-3.
               10  :TAG:-LINE-COUNT     PIC S9(4) COMP.
"
    );
    let extra = 10 + r.below(51);
    for i in 0..extra {
        let pic = match r.below(6) {
            0 => "PIC X(20)",
            1 => "PIC 9(6)",
            2 => "PIC S9(9) COMP",
            3 => "PIC S9(11)V99 COMP-3",
            4 => "PIC X(8)",
            _ => "PIC 9(4)V99",
        };
        let _ = writeln!(s, "           05  :TAG:-F{i:03}               {pic}.");
        if r.below(8) == 0 {
            let _ = writeln!(s, "           05  :TAG:-G{i:03}.\n               10  :TAG:-G{i:03}-A         PIC X(4).\n               10  :TAG:-G{i:03}-B         PIC 9(4).");
        }
    }
    s
}

/// The name of the member of `EXEC SQL INCLUDE` of the record copybook `n` with the prefix `tag`.
fn member_name(n: usize, tag: &str) -> String {
    format!("R{n:02}{tag}")
}

/// The record copybook `n` with its names beginning with `tag`, as a member of `EXEC SQL INCLUDE`,
/// which has no REPLACING.
pub fn record_member(n: usize, tag: &str) -> String {
    record(n).replace(":TAG:", tag)
}

/// The copybook `ERRnn`: a paragraph for an error of SQL, `:TAG:` the name of the program.
pub fn error_paragraph(n: usize) -> String {
    format!(
        "      * Error handling {n:02}, shared: COPY ERR{n:02} REPLACING ==:TAG:== BY ==name==.
       :TAG:-SQL-ERROR-{n:02}.
           MOVE SQLCODE TO WS-SQLCODE
           IF WS-SQLCODE < 0
               MOVE SQLERRMC TO WS-MESSAGE
               DISPLAY 'SQL ERROR ' WS-SQLCODE ' IN :TAG:'
               DISPLAY WS-MESSAGE
               EXEC SQL WHENEVER SQLERROR CONTINUE END-EXEC
               EXEC SQL ROLLBACK WORK END-EXEC
               MOVE 16 TO RETURN-CODE
           ELSE
               IF WS-SQLCODE = 100
                   ADD 1 TO WS-NOT-FOUND
               END-IF
           END-IF.
"
    )
}

/// The tags of the records of a program: the record copybook and the prefix of its names.
fn tags(n: usize, records: usize) -> Vec<(usize, String)> {
    let mut r = Numbers::new(n);
    let count = 3 + r.below(5);
    (0..count).map(|i| (r.below(records), format!("T{i}"))).collect()
}

/// The record copybook of the LINKAGE SECTION of the program `m`.
fn linkage(m: usize, programs: usize) -> usize {
    Numbers::new(700_000 + m).below(records(programs))
}

/// The program `n` of `programs`, of about `lines` lines.
pub fn program(n: usize, programs: usize, lines: usize) -> String {
    program_with(n, programs, lines, false)
}

/// The same, with its records as members of `EXEC SQL INCLUDE` if `members`, but the first record of
/// `PGM0000`, which stays a COPY.
pub fn program_with(n: usize, programs: usize, lines: usize, members: bool) -> String {
    let mut r = Numbers::new(500_000 + n);
    let tags = tags(n, records(programs));
    // The programs which take a record which this one has, most of which its CALLs call.
    let callees: Vec<(usize, &str)> = (0..programs)
        .filter(|&m| m != n)
        .filter_map(|m| tags.iter().find(|(record, _)| *record == linkage(m, programs)).map(|(_, tag)| (m, tag.as_str())))
        .collect();
    let name = format!("PGM{n:04}");
    let mut s = format!(
        "       IDENTIFICATION DIVISION.
       PROGRAM-ID. {name}.
      * A made up program of a repository of Pro*COBOL (corpus.rs).
       ENVIRONMENT DIVISION.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  WS-SQLCODE                   PIC S9(9) COMP.
       01  WS-MESSAGE                   PIC X(70).
       01  WS-NOT-FOUND                 PIC S9(9) COMP VALUE 0.
       01  WS-COUNT                     PIC S9(9) COMP VALUE 0.
       01  WS-INDEX                     PIC S9(4) COMP.
       01  WS-TOTAL                     PIC S9(11)V99 COMP-3 VALUE 0.
       01  WS-TEXT                      PIC X(80) VALUE SPACES.
       01  WS-DONE                      PIC X VALUE 'N'.
           88  WS-END                   VALUE 'Y'.
           EXEC SQL INCLUDE SQLCA END-EXEC.
"
    );
    for (i, (record, tag)) in tags.iter().enumerate() {
        match members && (n, i) != (0, 0) {
            true => _ = writeln!(s, "           EXEC SQL INCLUDE {} END-EXEC.", member_name(*record, tag)),
            false => _ = writeln!(s, "           COPY REC{record:02} REPLACING ==:TAG:== BY =={tag}==."),
        }
    }
    let lk = match members {
        true => format!("EXEC SQL INCLUDE {} END-EXEC.", member_name(linkage(n, programs), "LK")),
        false => format!("COPY REC{:02} REPLACING ==:TAG:== BY ==LK==.", linkage(n, programs)),
    };
    let _ = write!(
        s,
        "       LINKAGE SECTION.
           {lk}
       PROCEDURE DIVISION USING LK-RECORD.
       MAIN-PARAGRAPH.
           EXEC SQL WHENEVER SQLERROR
               DO PERFORM {name}-SQL-ERROR-00
           END-EXEC
           EXEC SQL WHENEVER NOT FOUND CONTINUE END-EXEC
           MOVE LK-ID TO T0-ID
"
    );
    // The paragraphs, then MAIN-PARAGRAPH performs each, and the error paragraphs come last.
    let mut body = String::new();
    let mut paragraphs = Vec::new();
    let mut count = s.lines().count() + 4 + ERRORS * 2;
    let mut k = 0;
    while count + paragraphs.len() < lines {
        let (tag, other) = (&tags[r.below(tags.len())].1, &tags[r.below(tags.len())].1);
        let table = format!("TAB{:02}", r.below(40));
        let paragraph = format!("P{k:04}-{}", KINDS[k % KINDS.len()]);
        let text = match k % KINDS.len() {
            0 => select(&paragraph, tag, &table),
            1 => cursor(&paragraph, tag, &table, k),
            2 => update(&paragraph, tag, other, &table),
            3 => compute(&paragraph, tag, other),
            4 => call(&paragraph, tag, &callees, &mut r, n, programs),
            _ => evaluate(&paragraph, tag, other),
        };
        count += text.lines().count();
        body.push_str(&text);
        paragraphs.push(paragraph);
        k += 1;
    }
    for p in &paragraphs {
        let _ = writeln!(s, "           PERFORM {p}");
    }
    s.push_str("           EXEC SQL COMMIT WORK END-EXEC\n           GOBACK.\n");
    s.push_str(&body);
    for e in 0..ERRORS {
        let _ = match members {
            true => writeln!(s, "           EXEC SQL INCLUDE E{e:02}{n:04} END-EXEC."),
            false => writeln!(s, "           COPY ERR{e:02} REPLACING ==:TAG:== BY =={name}==."),
        };
    }
    let _ = writeln!(s, "       END PROGRAM {name}.");
    s
}

const KINDS: [&str; 6] = ["SELECT", "CURSOR", "UPDATE", "COMPUTE", "CALL", "EVALUATE"];

fn select(p: &str, t: &str, table: &str) -> String {
    format!(
        "       {p}.
           EXEC SQL
               SELECT NAME, AMOUNT, STATE
                 INTO :{t}-NAME, :{t}-AMOUNT, :{t}-STATE
                 FROM {table}
                WHERE ID = :{t}-ID
                  AND STATE IN ('A', 'B')
           END-EXEC
           IF SQLCODE = 0
               ADD {t}-AMOUNT TO WS-TOTAL
               IF {t}-ACTIVE
                   MOVE {t}-NAME TO WS-TEXT
               ELSE
                   MOVE SPACES TO WS-TEXT
               END-IF
           ELSE
               ADD 1 TO WS-NOT-FOUND
           END-IF.
"
    )
}

fn cursor(p: &str, t: &str, table: &str, k: usize) -> String {
    format!(
        "       {p}.
           EXEC SQL DECLARE C{k:04} CURSOR FOR
               SELECT ID, NAME, AMOUNT
                 FROM {table}
                WHERE AMOUNT > :{t}-AMOUNT
                ORDER BY ID
           END-EXEC
           EXEC SQL OPEN C{k:04} END-EXEC
           MOVE 'N' TO WS-DONE
           PERFORM UNTIL WS-END
               EXEC SQL
                   FETCH C{k:04} INTO :{t}-ID, :{t}-NAME, :{t}-AMOUNT
               END-EXEC
               IF SQLCODE = 100
                   SET WS-END TO TRUE
               ELSE
                   ADD 1 TO WS-COUNT
                   ADD {t}-AMOUNT TO WS-TOTAL
               END-IF
           END-PERFORM
           EXEC SQL CLOSE C{k:04} END-EXEC.
"
    )
}

fn update(p: &str, t: &str, o: &str, table: &str) -> String {
    format!(
        "       {p}.
           EXEC SQL
               UPDATE {table}
                  SET AMOUNT = AMOUNT + :{t}-AMOUNT,
                      CHANGED = :{t}-CHANGED
                WHERE ID = :{t}-ID
           END-EXEC
           IF SQLERRD(3) = 0
               EXEC SQL
                   INSERT INTO {table} (ID, NAME, AMOUNT, STATE)
                   VALUES (:{t}-ID, :{o}-NAME, :{t}-AMOUNT, 'A')
               END-EXEC
           END-IF
           EXEC SQL
               DELETE FROM {table}
                WHERE STATE = 'C' AND ID = :{o}-ID
           END-EXEC.
"
    )
}

fn compute(p: &str, t: &str, o: &str) -> String {
    format!(
        "       {p}.
           MOVE ZERO TO {t}-AMOUNT
           PERFORM VARYING WS-INDEX FROM 1 BY 1 UNTIL WS-INDEX > 12
               COMPUTE {t}-AMOUNT ROUNDED =
                   {t}-AMOUNT
                   + {t}-LINE-AMOUNT (WS-INDEX)
                   * {t}-LINE-COUNT (WS-INDEX) / 100
                   ON SIZE ERROR
                       DISPLAY 'TOO LARGE ' {t}-ID
               END-COMPUTE
           END-PERFORM
           SET {o}-IX TO 1
           SEARCH {o}-LINES
               AT END MOVE 'NOTHING' TO WS-TEXT
               WHEN {o}-LINE-AMOUNT ({o}-IX) = ZERO
                   MOVE {o}-LINE-COUNT ({o}-IX) TO WS-INDEX
           END-SEARCH.
"
    )
}

/// A CALL of another program: nine times of ten one which takes a record of this one, if any does,
/// else any other, with a record of another size, which `check` remarks.
fn call(p: &str, t: &str, callees: &[(usize, &str)], r: &mut Numbers, n: usize, programs: usize) -> String {
    let (callee, t) = match r.below(10) {
        0 => ((n + 1 + r.below(programs.max(2) - 1)) % programs, t),
        _ if !callees.is_empty() => callees[r.below(callees.len())],
        _ => ((n + 1 + r.below(programs.max(2) - 1)) % programs, t),
    };
    format!(
        "       {p}.
           IF {t}-ID NOT = ZERO
               CALL 'PGM{callee:04}' USING {t}-RECORD
                   ON EXCEPTION
                       DISPLAY 'NO PGM{callee:04}'
               END-CALL
               MOVE RETURN-CODE TO WS-SQLCODE
           END-IF.
"
    )
}

fn evaluate(p: &str, t: &str, o: &str) -> String {
    format!(
        "       {p}.
           EVALUATE TRUE
               WHEN {t}-ACTIVE AND {t}-AMOUNT > 0
                   MOVE FUNCTION UPPER-CASE ({t}-NAME) TO WS-TEXT
                   STRING 'ACTIVE ' DELIMITED BY SIZE
                          {t}-NAME DELIMITED BY SPACE
                       INTO WS-TEXT
                   END-STRING
               WHEN {t}-CLOSED
                   INSPECT {t}-NAME REPLACING ALL 'A' BY 'B'
                   MOVE {t}-NAME (1:10) TO {o}-NAME (5:10)
               WHEN OTHER
                   IF WS-TOTAL IS NUMERIC AND (WS-INDEX = 1 OR 2)
                       DISPLAY 'WHAT IS IT ' {t}-ID
                   END-IF
           END-EVALUATE.
"
    )
}
