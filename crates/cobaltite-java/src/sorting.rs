//! SORT and MERGE. RELEASE and RETURN are like WRITE and READ, see `files.rs`.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_ir::{Expression, FileId, Operation, SortKey};
use cobaltite_runtime::files::Organization;
use cobaltite_runtime::Kind;

use crate::numbers::Type;
use crate::stored::{decimal, Format};
use crate::syntax::{unsupported, Result};
use crate::Translator;

impl Translator<'_> {
    pub fn sort(&mut self, s: &Rc<Tree>) -> Result<()> {
        let keys = self.operations(s).into_iter().find_map(|o| match o {
            Operation::SortRecords { file, keys } => Some((*file, keys)),
            _ => None,
        });
        let Some((file, keys)) = keys else { return unsupported(s) };
        let name = self.fields.files[file].clone();
        let keys = keys.iter().map(|k| self.sort_key(k)).collect::<Result<Vec<_>>>()?;
        let program = |f: &cobaltite_ir::File| f.outer.map(|o| o.0);
        let of_program = program(&self.ir.files[file]);
        let others = self.ir.files.iter().enumerate().filter(|(i, f)| *i != file && f.is_for_sort && program(f) == of_program);
        let others: Vec<&str> = others.map(|(i, _)| self.fields.files[i].as_str()).collect();
        let alone = if others.is_empty() || self.ir.rules.sorts_without_files { String::new() } else { format!("alone({}).", others.join(", ")) };
        self.method.line(format!("{name}.{alone}begin({});", keys.join(", ")));
        self.sort_files(s, "using", &name)?;
        self.sort_procedure(s, "input")?;
        self.method.line(format!("{name}.sort();"));
        self.sort_files(s, "giving", &name)?;
        self.sort_procedure(s, "output")?;
        self.method.line(format!("{name}.end();"));
        Ok(())
    }

    /// What compares two records by a key.
    fn sort_key(&self, k: &SortKey) -> Result<String> {
        let (position, length) = (k.place.start + 1, k.place.len());
        // That of the program, or of the statement.
        let order = k.collation.as_deref().map(|order| match (&self.ir.collation, self.collation()) {
            (Some(own), Some((name, _))) if **own == *order => name.to_string(),
            _ => self.order_of(order),
        });
        let x = self.method.names.clone().add("x");
        let code = match &*k.kind {
            // As the interpreter reads it, also if it is not a number.
            Kind::Number(n) => match decimal(n, length, &x, &k.name) {
                Some(value) => format!("CobolSort.number({position}, {length}, {x} -> {})", self.key_with_half(n, &x, value)),
                None => return self.no(format!("SORT by {}", k.name)),
            },
            // [MF] An external floating-point key is refused by the IR (slice 1b).
            Kind::ExternalFloat(_) => return self.no(format!("SORT by {}, an external floating-point item", k.name)),
            // By the value (HRLHLHPDFC04 of Micro Focus, the only one for which the lowering takes such a key).
            Kind::Floating(f) => match Format::Floating(*f).decoded(length, &x, &k.name) {
                Some(value) if !f.is_hexadecimal() => format!("CobolSort.floating({position}, {length}, {x} -> {value})"),
                _ => return self.no(format!("SORT by {}, which is in floating point", k.name)),
            },
            _ => match order {
                Some(order) => format!("CobolSort.text({position}, {length}, {order})"),
                None => format!("CobolSort.text({position}, {length})"),
            },
        };
        Ok(if k.descends { code + ".reversed()" } else { code })
    }

    /// The files of USING and GIVING.
    fn sort_files(&mut self, s: &Rc<Tree>, phrase: &str, name: &str) -> Result<()> {
        for n in s.child_named(phrase).map(|p| p.children_named("fileName")).unwrap_or_default() {
            let mut operations = self.operations(&n);
            operations.retain(|o| !matches!(o, Operation::SortDeclared { .. }));
            let (file, method) = match operations[..] {
                [&Operation::SortUsing { from, merges: None, .. }] => (from, "addAll"),
                [&Operation::SortUsing { from, merges: Some(_), .. }] => (from, "merge"),
                [&Operation::SortGiving { to, .. }] => (to, "writeTo"),
                _ => return unsupported(s),
            };
            if self.ir.files[file].organization == Organization::Print {
                return self.no("SORT with a file for which a WRITE has ADVANCING");
            }
            // The runtime gets the declaratives with the file, for each step which can fail.
            let declares = self.ir.rules.sort_performs_use() && self.declares(file);
            let goes_on = self.ir.rules.lines_of_micro_focus;
            let method_of_file = if goes_on { "declaringInSort(" } else { "endingSort(" };
            let declared = if declares { format!(".{}", self.declaring(file).replacen("declaring(", method_of_file, 1)) } else { String::new() };
            let used = declared.trim_end_matches('.');
            // The interpreter tells the place of the file, not of the statement.
            self.at_part(&n, |t| -> Result<()> {
                let length = if method == "writeTo" { t.length_given(file)? } else { String::new() };
                let status = t.ir.files[file].status.as_ref().filter(|_| t.ir.rules.sort_sets_status).and_then(|p| t.area_which_can_miss(p));
                let status = status.map_or_else(String::new, |area| format!(".statusInSort({area})"));
                let code = format!("{name}.{method}({}{status}{used}{length});", t.to_open(file)?);
                t.method.line(code);
                if t.ir.rules.sort_sets_status {
                    t.set_status(file)?;
                }
                Ok(())
            })?;
            if declares && goes_on {
                // [MF] The SORT goes on after it (HRLHLHPDFC04, HRLHLHPDFA01).
                let field = self.fields.files[file].clone();
                self.method.open(&format!("while ({field}.declare())"));
                let is_merge = s.is_node_named("mergeStatement");
                // A refusal is told at the file here too.
                self.at_part(&n, |t| -> Result<()> {
                    let code = format!("{name}.goOn({field}, {is_merge}, new String[] {{{}}});", t.decided_point("UFI043"));
                    t.method.line(code);
                    Ok(())
                })?;
                self.set_status(file)?;
                self.method.close("");
            } else if declares {
                let text = cobaltite_runtime::sorting::after_use_text(&self.ir.files[file].name);
                self.method.open(&format!("if ({}.declare())", self.fields.files[file]));
                self.method.line(format!("throw new IllegalStateException({});", crate::encoded::quoted_text(&text)));
                self.method.close("");
            }
        }
        Ok(())
    }

    /// For GnuCOBOL the records of GIVING are as long as an item says, if the
    /// file has one.
    fn length_given(&mut self, file: FileId) -> Result<String> {
        let Some(place) = self.ir.files[file].length.as_ref().filter(|_| self.ir.rules.sorts_whole_area) else {
            return Ok(String::new());
        };
        let n = self.number(&Expression::Item(place.clone()))?;
        Ok(if n.kind == Type::Big { format!(", {}.longValue()", n.primary()) } else { format!(", {}", n.code) })
    }

    fn sort_procedure(&mut self, s: &Rc<Tree>, phrase: &str) -> Result<()> {
        let Some(phrase) = s.child_named(phrase) else { return Ok(()) };
        let Some(range) = self.performed_by(&phrase)? else { return unsupported(s) };
        if let Some(call) = self.call_of(&phrase, range)? {
            self.method.line(call);
        }
        Ok(())
    }
}
