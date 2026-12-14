//! SORT and MERGE. RELEASE and RETURN are like WRITE and READ, see `files.rs`.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_ir::{Operation, SortKey};
use cobaltite_runtime::Kind;

use crate::stored::decimal;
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
        self.method.line(format!("{name}.begin({});", keys.join(", ")));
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
        if k.collation.is_some() {
            return self.no("COLLATING SEQUENCE");
        }
        let (position, length) = (k.place.start + 1, k.place.len());
        let x = self.method.names.clone().add("x");
        let code = match &*k.kind {
            Kind::Number(n) => match decimal(n, length, &x) {
                Some(value) => format!("CobolSort.number({position}, {length}, {x} -> {value})"),
                None => return self.no(format!("SORT by {}", k.name)),
            },
            _ => format!("CobolSort.text({position}, {length})"),
        };
        Ok(if k.descends { code + ".reversed()" } else { code })
    }

    /// The files of USING and GIVING.
    fn sort_files(&mut self, s: &Rc<Tree>, phrase: &str, name: &str) -> Result<()> {
        for n in s.child_named(phrase).map(|p| p.children_named("fileName")).unwrap_or_default() {
            let (file, method) = match self.operations(&n)[..] {
                [&Operation::SortUsing { from, merges: None, .. }] => (from, "addAll"),
                [&Operation::SortUsing { from, merges: Some(_), .. }] => (from, "merge"),
                [&Operation::SortGiving { to, .. }] => (to, "writeTo"),
                _ => return unsupported(s),
            };
            let code = format!("{name}.{method}({});", self.fields.files[file]);
            self.method.line(code);
            self.set_status(file)?;
        }
        Ok(())
    }

    fn sort_procedure(&mut self, s: &Rc<Tree>, phrase: &str) -> Result<()> {
        let Some(phrase) = s.child_named(phrase) else { return Ok(()) };
        let Some(range) = self.performed_by(&phrase)? else { return unsupported(s) };
        if let Some(call) = self.call(range) {
            self.method.line(call);
        }
        Ok(())
    }
}
