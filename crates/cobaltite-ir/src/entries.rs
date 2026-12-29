//! [MF] The ENTRY statement of Micro Focus, format 1, which sets another entry point of the program
//! which is called (HRLHLHPDF902 of Visual COBOL 11.0). ENTRY 'DLITCBL' of IMS is in `dli.rs`.

use std::rc::Rc;

use cobaltite_core::trees::Tree;

use crate::calls::is_blank;
use crate::lower::Lowerer;
use crate::syntax::{below, error, nodes, text_of, Result};
use crate::*;

/// "The content of the literal must follow the rules for formation of program-names" (HRLHLHPDFX02 of Enterprise Developer 2.1),
/// which the names of entry points have too (HRLHLHPDF902): so there is a name, and no control character in it, as `C"SUB\n"` has.
/// For IBM the rules are those of Enterprise COBOL 6.4 Language Reference, p. 102; cobc 3.2 says of `X"00"` that the "name cannot be
/// empty", and makes C of `X"5355420A"` which does not compile. `source` is what tells it.
fn follows_the_rules_of_names(name: &str, what: &str, source: &str, literal: &Rc<Tree>) -> Result<()> {
    let written = text_of(literal);
    let source = if source.is_empty() { String::new() } else { format!(" ({source})") };
    match name.chars().find(|c| c.is_control()) {
        _ if name.is_empty() => error(literal, format!("{what} {}: the literal has no character of a name{source}", written.trim())),
        Some(c) => error(literal, format!("{what} {}: a name cannot have the character X\"{:02X}\"{source}", written.trim(), u32::from(c))),
        None => Ok(()),
    }
}

impl Lowerer<'_> {
    /// The name in PROGRAM-ID where it is a literal with a prefix: `Z"SUB"`, whose null is no part of it, as in a CALL, `C"SUB"`
    /// or `X"535542"` (HRLHLHPDFX02, HRLHLHCLANU014F001; the control literal of 12.0, 8kfo6_Dgq24rHRNIhKKfRg).
    pub(crate) fn name_with_prefix(&self, heading: &Rc<Tree>) -> Result<Option<String>> {
        let literal = below(heading, "programName").and_then(|n| below(&n, "alphanumericLiteral"));
        let Some(literal) = literal.filter(|l| text_of(l).trim().starts_with(['Z', 'z', 'C', 'c', 'X', 'x'])) else { return Ok(None) };
        let name = match cobaltite_semantics::calls::name_with_prefix(&self.program.settings, &text_of(&literal)) {
            Some(name) => name,
            // Bytes which are characters of another encoding, or a literal which is refused.
            None => match self.literal(&literal)? {
                Operand::Text(bytes) => self.name_of(&bytes, "PROGRAM-ID", &literal)?.trim_matches([' ', '\0']).to_string(),
                _ => return crate::syntax::unsupported(&literal),
            },
        };
        let source = match self.program.library() {
            Some(cobaltite_rules::libraries::Library::MicroFocus) => "HRLHLHPDFX02",
            Some(cobaltite_rules::libraries::Library::Ibm) => "Enterprise COBOL 6.4 Language Reference, p. 102",
            Some(cobaltite_rules::libraries::Library::GnuCobol) => "cobc 3.2 does not take it",
            _ => "",
        };
        follows_the_rules_of_names(&name, "PROGRAM-ID", source, &literal)?;
        Ok(Some(name))
    }

    /// An entry point: a CALL of the name of literal-1 goes on at the next executable statement after
    /// the ENTRY statement (HRLHLHPDF902). What happens when control reaches the statement
    /// itself, from the statement before it, none of the pages which were read tells, so that is
    /// refused when it happens: the ENTRY statement of HRLHLHPDF902 and the restrictions of
    /// HRPGRHPROG03 (Visual COBOL 11.0).
    pub(crate) fn micro_focus_entry(&mut self, s: &Rc<Tree>) -> Result<()> {
        if !self.dialect().entry_points {
            return crate::syntax::unsupported(s);
        }
        // A program which is in another one cannot have an ENTRY statement (HRLHLHPDF902, HRPGRHPROG03).
        if self.program.parent.is_some() {
            return error(s, "ENTRY in a program which is in another program, which the ENTRY statement does not allow (HRLHLHPDF902)");
        }
        let parts = nodes(s);
        let Some(literal) = parts.iter().find(|n| n.is_node_named("literal")) else { return crate::syntax::unsupported(s) };
        // The convention is that of the program, whose CALL is the same (HRLHLHPDF902, HRLHLHPDF804).
        for convention in parts.iter().filter(|n| n.is_node_named("mnemonicName")) {
            if self.has_returning_first(Some(convention), s)? != self.returning_is_first {
                return error(s, "not supported: ENTRY with another call convention than that of the PROCEDURE DIVISION header");
            }
        }
        let named = match self.entry_names.remove(&Rc::as_ptr(s)) {
            Some(Some(named)) => named,
            // Its errors are told already.
            Some(None) => return Ok(()),
            None if self.cics_area.is_some() || self.starts_at_entry => match parts.len() {
                1 => Default::default(),
                _ => return error(s, "not supported: ENTRY with a calling convention or USING in a program for CICS or IMS"),
            },
            None => return error(s, "internal error: an ENTRY statement whose names were not read"),
        };
        let name = match self.literal(literal)? {
            Operand::Text(t) => t,
            _ => return error(literal, "the name of an entry point is not to be numeric (HRLHLHPDF902)"),
        };
        // The bytes are those of the characters in the encoding of the source, which a CALL with a
        // literal of the same characters passes: the name is these characters, and the bytes which
        // are no character of it are refused.
        // Without the spaces and nulls around it, which a CALL does not have either: Z"E1" is E1 (HRLHLHCLANU014F001).
        let name = name.iter().position(|b| !is_blank(*b)).map_or(Vec::new(), |from| {
            let to = name.iter().rposition(|b| !is_blank(*b)).map_or(from, |i| i + 1);
            name[from..to].to_vec()
        });
        let text = self.name_of(&name, "ENTRY", literal)?.trim_matches([' ', '\0']).to_string();
        follows_the_rules_of_names(&text, "ENTRY", "HRLHLHPDF902, HRLHLHPDFX02", literal)?;
        // MAPNAME changes the names of ENTRY in the outermost programs as those of the programs and
        // of CALL with a literal (HRCDRHCDIR8X); as the name is changed already, not_cut does not
        // refuse it, as it does the name of CANCEL.
        let (text, name) = match self.program.settings.maps_names {
            true => {
                self.refuses_mapname(&self.bytes_of_name(&text, "ENTRY", literal)?, &text, "ENTRY", literal)?;
                let mapped = cobaltite_rules::options::mapped_name(text.trim_matches([' ', '\0']));
                let bytes = self.bytes_of_name(&mapped, "ENTRY", literal)?;
                (mapped, bytes)
            }
            false if self.is_ebcdic() => (text.clone(), text.into_bytes()),
            false => (text, name),
        };
        let Operand::Text(name) = self.not_cut(Operand::Text(name), s, "ENTRY")? else { unreachable!("a literal stays one") };
        // The names of all entry points are cut to 127 bytes (HRPGRHPROG03): what a CALL of a longer
        // name then finds is not told. These are the bytes in the encoding of the source.
        if name.trim_ascii_end().len() > 127 {
            return error(s, format!("not supported: ENTRY {text}, a name of more than 127 bytes, which is cut to 127 bytes (HRPGRHPROG03), so that it is not known what a CALL of the whole name finds"));
        }
        let name = self.rules.program_names.defined(&text, true);
        if self.entries.iter().any(|e| e.name == name) {
            return error(s, format!("ENTRY {text} twice in the program"));
        }
        let reached = format!("not supported: control reaches ENTRY {text} from the statement before it, which none of the pages which were read tells of (HRLHLHPDF902, HRPGRHPROG03)");
        self.add(Operation::Fail(reached.clone()), s);
        let start = self.block();
        self.end(End::Jump(start), s, start);
        self.copies_of_parameters(named.copied, s);
        let takes = self.takes_of(&named.items)?;
        self.entries.push(Entry { name, start, reached, takes });
        Ok(())
    }
}
