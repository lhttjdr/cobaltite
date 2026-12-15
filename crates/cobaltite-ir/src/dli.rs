//! EXEC DLI. Each command is the end of a block, as it can go to a label of
//! HANDLE ABEND.
//!
//! What a command has is after "EXEC DLI commands" in IMS Application
//! Programming APIs. Subset pointers, which only Fast Path has, and logical
//! relationships are refused by their options.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_runtime::{Kind, Number, Repr};
use cobaltite_semantics::{Definition, ItemId, Outcome, Section};

use crate::lower::Lowerer;
use crate::operands::Value;
use crate::syntax::{below, error, nodes, only, text_of, unsupported, upper, Result};
use crate::*;

#[derive(Clone, Debug)]
pub struct Dli {
    /// As it is written, without EXEC DLI, and with single spaces.
    pub text: String,
    pub command: DliCommand,
    /// USING PCB
    pub pcb: Option<Expression>,
    pub segments: Vec<DliSegment>,
    /// Those which are not for a segment, by their names.
    pub options: Vec<(&'static str, DliValue)>,
    /// The DL/I interface block of the program.
    pub block: Place,
}

/// SEGMENT, with what follows it.
#[derive(Clone, Debug, Default)]
pub struct DliSegment {
    pub name: DliValue,
    /// FIRST and LAST
    pub is_first: bool,
    pub is_last: bool,
    /// CURRENT
    pub is_current: bool,
    /// The lock class, of LOCKCLASS or LOCKED.
    pub lock: Option<DliValue>,
    /// SETPARENT
    pub sets_parent: bool,
    /// INTO or FROM
    pub area: Option<Argument>,
    /// SEGLENGTH
    pub length: Option<Expression>,
    /// WHERE: sets of conditions with AND, between which there is OR.
    pub conditions: Vec<Vec<DliCondition>>,
    /// KEYS and KEYLENGTH
    pub keys: Option<(Argument, Option<Expression>)>,
}

#[derive(Clone, Debug)]
pub struct DliCondition {
    pub field: String,
    /// As in a segment search argument: EQ, NE, GT, GE, LT or LE.
    pub operator: &'static str,
    pub value: Operand,
    /// FIELDLENGTH
    pub length: Option<Expression>,
}

#[derive(Clone, Debug, Default)]
pub enum DliValue {
    #[default]
    None,
    Text(Operand),
    Area(Argument),
    Number(Expression),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DliCommand {
    Accept,
    Checkpoint,
    Delete,
    Dequeue,
    GetNext,
    GetNextInParent,
    GetUnique,
    Insert,
    Load,
    Log,
    Query,
    Refresh,
    Replace,
    Retrieve,
    RollBack,
    Roll,
    Schedule,
    SymbolicCheckpoint,
    Terminate,
    Restart,
}

/// What the value of an option is.
#[derive(Clone, Copy, PartialEq)]
enum Want {
    Bare,
    Text,
    Area,
    Count,
}

use Want::*;

struct Form {
    command: DliCommand,
    names: &'static [&'static str],
    has_pcb: bool,
    /// How many segments it has at least and at most.
    segments: (usize, usize),
    options: &'static [(&'static str, Want)],
    needs: &'static [&'static str],
}

const KEPT: &[(&str, Want)] = &[
    ("AREA1", Area), ("AREA2", Area), ("AREA3", Area), ("AREA4", Area), ("AREA5", Area), ("AREA6", Area), ("AREA7", Area),
    ("LENGTH1", Count), ("LENGTH2", Count), ("LENGTH3", Count), ("LENGTH4", Count), ("LENGTH5", Count), ("LENGTH6", Count),
    ("LENGTH7", Count), ("ID", Area), ("MAXLENGTH", Count),
];
const FEEDBACK: &[(&str, Want)] = &[("INTO", Area), ("KEYFEEDBACK", Area), ("FEEDBACKLEN", Count)];
const MANY: usize = 15;

const COMMANDS: &[Form] = &[
    Form { command: DliCommand::Accept, names: &["ACCEPT"], has_pcb: false, segments: (0, 0), options: &[("STATUSGROUP", Text)], needs: &["STATUSGROUP"] },
    Form { command: DliCommand::Checkpoint, names: &["CHKP", "CHECKPOINT"], has_pcb: false, segments: (0, 0), options: &[("ID", Text)], needs: &["ID"] },
    Form { command: DliCommand::Delete, names: &["DLET", "DELETE"], has_pcb: true, segments: (1, 1), options: &[], needs: &[] },
    Form { command: DliCommand::Dequeue, names: &["DEQ"], has_pcb: false, segments: (0, 0), options: &[("LOCKCLASS", Text)], needs: &["LOCKCLASS"] },
    Form { command: DliCommand::GetNext, names: &["GN", "GHN", "GET NEXT"], has_pcb: true, segments: (0, MANY), options: FEEDBACK, needs: &[] },
    Form { command: DliCommand::GetNextInParent, names: &["GNP", "GHNP", "GET NEXT IN PARENT"], has_pcb: true, segments: (0, MANY), options: FEEDBACK, needs: &[] },
    Form { command: DliCommand::GetUnique, names: &["GU", "GHU", "GET UNIQUE"], has_pcb: true, segments: (0, MANY), options: FEEDBACK, needs: &[] },
    Form { command: DliCommand::Insert, names: &["ISRT", "INSERT"], has_pcb: true, segments: (1, MANY), options: &[], needs: &[] },
    Form { command: DliCommand::Load, names: &["LOAD"], has_pcb: true, segments: (1, 1), options: &[], needs: &[] },
    Form { command: DliCommand::Log, names: &["LOG"], has_pcb: false, segments: (0, 0), options: &[("FROM", Area), ("LENGTH", Count)], needs: &["FROM"] },
    Form { command: DliCommand::Query, names: &["QUERY"], has_pcb: true, segments: (0, 0), options: &[], needs: &[] },
    Form { command: DliCommand::Refresh, names: &["REFRESH"], has_pcb: false, segments: (0, 0), options: &[("DBQUERY", Bare)], needs: &["DBQUERY"] },
    Form { command: DliCommand::Replace, names: &["REPL", "REPLACE"], has_pcb: true, segments: (1, MANY), options: &[], needs: &[] },
    Form { command: DliCommand::Retrieve, names: &["RETRIEVE"], has_pcb: true, segments: (0, 0), options: &[("KEYFEEDBACK", Area), ("FEEDBACKLEN", Count)], needs: &["KEYFEEDBACK"] },
    Form { command: DliCommand::RollBack, names: &["ROLB"], has_pcb: false, segments: (0, 0), options: &[], needs: &[] },
    Form { command: DliCommand::Roll, names: &["ROLL"], has_pcb: false, segments: (0, 0), options: &[], needs: &[] },
    Form { command: DliCommand::Schedule, names: &["SCHD", "SCHEDULE"], has_pcb: false, segments: (0, 0), options: &[("PSB", Text), ("SYSSERVE", Bare), ("NODHABEND", Bare)], needs: &["PSB"] },
    Form { command: DliCommand::SymbolicCheckpoint, names: &["SYMCHKP"], has_pcb: false, segments: (0, 0), options: KEPT, needs: &["ID"] },
    Form { command: DliCommand::Terminate, names: &["TERM", "TERMINATE"], has_pcb: false, segments: (0, 0), options: &[], needs: &[] },
    Form { command: DliCommand::Restart, names: &["XRST"], has_pcb: false, segments: (0, 0), options: KEPT, needs: &[] },
];

impl DliCommand {
    /// As the call of DL/I is called which does the same.
    pub fn name(self) -> &'static str {
        match self {
            DliCommand::GetNext => "GN",
            DliCommand::GetNextInParent => "GNP",
            DliCommand::GetUnique => "GU",
            other => COMMANDS.iter().find(|f| f.command == other).map_or("", |f| f.names[0]),
        }
    }
}

/// Its length, and that of its fields: name, start and bytes.
pub const DIB_SIZE: usize = 40;
pub const DIB_FIELDS: &[(&str, usize, usize)] = &[
    ("DIBVER", 0, 2), ("DIBSTAT", 2, 2), ("DIBSEGM", 4, 8), ("DIBSEGLV", 14, 2), ("DIBKFBL", 16, 2), ("DIBDBDNM", 18, 8), ("DIBDBORG", 26, 8),
];

fn operator(text: &str) -> Option<&'static str> {
    Some(match text {
        "=" | "EQ" => "EQ",
        ">=" | "=>" | "GE" => "GE",
        "<=" | "=<" | "LE" => "LE",
        "<>" | "NE" => "NE",
        ">" | "GT" => "GT",
        "<" | "LT" => "LT",
        _ => return None,
    })
}

/// Without the spaces inside.
fn squeezed(node: &Tree) -> String {
    upper(node).split_whitespace().collect()
}

impl Lowerer<'_> {
    pub fn dli(&mut self, exec: &Rc<Tree>) -> Result<()> {
        let Some(s) = exec.child_named("dliStatement") else { return unsupported(exec) };
        let Some(block) = self.dib.clone() else {
            return error(exec, "not supported: EXEC DLI in a program which is in another one");
        };
        let Some(name) = s.child_named("command").map(|c| upper(&c)) else { return unsupported(exec) };
        let Some(form) = COMMANDS.iter().find(|f| f.names.contains(&name.as_str())) else {
            return error(&s, format!("not supported: EXEC DLI {name}"));
        };
        let mut out = Dli { text: text_of(&s), command: form.command, pcb: None, segments: Vec::new(), options: Vec::new(), block };
        // CURRENT is before the SEGMENT it is for.
        let mut is_current = false;
        for option in s.children_named("option") {
            // A name of an option comes before its value.
            let Some(o) = nodes(&option).first().cloned() else { return unsupported(&option) };
            let value = o.child_named("value").or_else(|| option.child_named("value"));
            let what = match o.name().unwrap_or_default() {
                "using" => "USING PCB".to_string(),
                "segment" => "SEGMENT".to_string(),
                "into" => "INTO".to_string(),
                "from" => "FROM".to_string(),
                "where" => "WHERE".to_string(),
                _ => squeezed(&o),
            };
            let wrong = |text: &str| error(&option, format!("{what} of EXEC DLI {name} {text}"));
            if is_current && what != "SEGMENT" {
                return error(&option, "CURRENT has to be right before SEGMENT");
            }
            match what.as_str() {
                "USING PCB" => {
                    if !form.has_pcb {
                        return wrong("is not possible");
                    }
                    let Some(v) = value else { return wrong("needs a value") };
                    out.pcb = Some(self.dli_number(&v)?);
                }
                "CURRENT" => is_current = true,
                "SEGMENT" => {
                    if out.segments.len() == form.segments.1 {
                        return wrong(if form.segments.1 == 0 { "is not possible" } else { "is there too often" });
                    }
                    let Some(v) = value else { return wrong("needs a value") };
                    let words = upper(&o);
                    let before = words.split("SEGMENT").next().unwrap_or_default();
                    let has = |w: &str| before.split_whitespace().any(|x| x == w);
                    out.segments.push(DliSegment {
                        name: self.dli_name(&v, exec)?,
                        is_first: has("FIRST"),
                        is_last: has("LAST"),
                        is_current: std::mem::take(&mut is_current),
                        ..Default::default()
                    });
                }
                _ => {
                    if !out.segments.is_empty() && self.for_segment(&what, form, value.as_ref(), &option, &mut out.segments)? {
                        continue;
                    }
                    let Some(&(known, want)) = form.options.iter().find(|x| x.0 == what) else {
                        return error(&option, format!("not supported: the option {what} of EXEC DLI {name}"));
                    };
                    if out.options.iter().any(|x| x.0 == known) {
                        return wrong("is there twice");
                    }
                    let value = match (want, value) {
                        (Bare, None) => DliValue::None,
                        (Bare, Some(_)) => return wrong("has no value"),
                        (_, None) => return wrong("needs a value"),
                        (Text, Some(v)) => self.dli_name(&v, exec)?,
                        (Area, Some(v)) => DliValue::Area(self.dli_area(&v, exec)?),
                        (Count, Some(v)) => DliValue::Number(self.dli_number(&v)?),
                    };
                    out.options.push((known, value));
                }
            }
        }
        if is_current {
            return error(&s, "CURRENT has to be right before SEGMENT");
        }
        if let Some(missing) = form.needs.iter().find(|n| !out.options.iter().any(|o| o.0 == **n)) {
            return error(&s, format!("EXEC DLI {name} needs {missing}"));
        }
        if out.segments.len() < form.segments.0 {
            return error(&s, format!("EXEC DLI {name} needs SEGMENT"));
        }
        if matches!(form.command, DliCommand::Insert | DliCommand::Replace | DliCommand::Delete | DliCommand::Load)
            && out.segments.last().is_some_and(|l| l.area.is_none())
        {
            return error(&s, format!("EXEC DLI {name} needs FROM"));
        }
        let then = self.block();
        self.end(End::Dli { command: Box::new(out), then }, exec, then);
        Ok(())
    }

    /// Reads an option of the last segment. Gives whether it is one.
    fn for_segment(&mut self, what: &str, form: &Form, value: Option<&Rc<Tree>>, option: &Rc<Tree>, all: &mut [DliSegment]) -> Result<bool> {
        let last = all.last_mut().expect("there is one");
        let writes = matches!(form.command, DliCommand::Insert | DliCommand::Replace | DliCommand::Delete | DliCommand::Load);
        let is_get = matches!(form.command, DliCommand::GetNext | DliCommand::GetNextInParent | DliCommand::GetUnique);
        let is_qualified = is_get || form.command == DliCommand::Insert;
        let needed = || value.cloned().map_or_else(|| error(option, format!("{what} needs a value")), Ok);
        let is_twice = match what {
            "FROM" if writes => last.area.is_some(),
            "INTO" if is_get => last.area.is_some(),
            "SEGLENGTH" => last.length.is_some(),
            "WHERE" | "KEYS" if is_qualified => !last.conditions.is_empty() || last.keys.is_some(),
            "LOCKED" | "LOCKCLASS" if is_get => last.lock.is_some(),
            "SETPARENT" if is_get => last.sets_parent,
            "FIELDLENGTH" | "KEYLENGTH" if is_qualified => false,
            _ => return Ok(false),
        };
        if is_twice {
            return error(option, format!("{what} is there twice, or with another option which excludes it"));
        }
        match what {
            "FROM" | "INTO" => last.area = Some(self.dli_area(&needed()?, option)?),
            "SEGLENGTH" => last.length = Some(self.dli_number(&needed()?)?),
            "LOCKED" => last.lock = Some(DliValue::Text(Operand::Text(b"A".to_vec()))),
            "LOCKCLASS" => last.lock = Some(self.dli_name(&needed()?, option)?),
            "SETPARENT" => last.sets_parent = true,
            "KEYS" => last.keys = Some((self.dli_area(&needed()?, option)?, None)),
            "KEYLENGTH" => {
                let length = self.dli_number(&needed()?)?;
                match &mut last.keys {
                    Some((_, l)) => *l = Some(length),
                    None => return error(option, "KEYLENGTH needs KEYS before it"),
                }
            }
            "WHERE" => last.conditions = self.dli_conditions(&only(option)?)?,
            // One for each of the conditions.
            _ => {
                let v = needed()?;
                let given = text_of(&v);
                let lengths: Vec<Expression> = match given.contains(',') {
                    true => given
                        .split(',')
                        .map(|n| match n.trim().parse::<u16>() {
                            Ok(n) => Ok(Expression::Number(cobaltite_runtime::Decimal::new(n as i128, 0))),
                            Err(_) => unsupported(option),
                        })
                        .collect::<Result<_>>()?,
                    false => vec![self.dli_number(&v)?],
                };
                let conditions: Vec<&mut DliCondition> = last.conditions.iter_mut().flatten().collect();
                if conditions.len() != lengths.len() {
                    return error(option, "FIELDLENGTH needs a length for each condition of the WHERE before it");
                }
                conditions.into_iter().zip(lengths).for_each(|(c, l)| c.length = Some(l));
            }
        }
        Ok(true)
    }

    fn dli_conditions(&self, node: &Rc<Tree>) -> Result<Vec<Vec<DliCondition>>> {
        let mut out = vec![Vec::new()];
        let mut is_known = false;
        for p in crate::syntax::parts(node) {
            match p {
                crate::syntax::Part::Word(w) => match w.trim() {
                    "OR" | "|" => out.push(Vec::new()),
                    "AND" | "&" | "WHERE" | "(" | ")" => {}
                    _ => return unsupported(node),
                },
                crate::syntax::Part::Node(c) if c.is_node_named("fieldCondition") => {
                    is_known = true;
                    let (Some(field), Some(value)) = (c.child_named("fieldName"), nodes(&c).pop()) else { return unsupported(node) };
                    let signs: String = crate::syntax::parts(&c)
                        .into_iter()
                        .filter_map(|p| if let crate::syntax::Part::Word(w) = p { Some(w.trim().to_string()) } else { None })
                        .collect();
                    let Some(operator) = operator(&signs) else { return unsupported(&c) };
                    let value = match self.value(&value)? {
                        Value::Operand(o @ (Operand::Item(_) | Operand::Text(_))) => as_bytes(o),
                        _ => return error(&c, format!("not supported: the value in {}", text_of(&c))),
                    };
                    out.last_mut().expect("is never empty").push(DliCondition { field: upper(&field), operator, value, length: None });
                }
                crate::syntax::Part::Node(_) => return error(node, format!("not supported: {}", text_of(node))),
            }
        }
        if is_known && out.iter().all(|s| !s.is_empty()) { Ok(out) } else { error(node, format!("not supported: {}", text_of(node))) }
    }

    /// What is in the parentheses: an identifier or a literal.
    fn dli_value(&self, value: &Rc<Tree>) -> Result<Value> {
        match nodes(value).as_slice() {
            [one] if matches!(one.name(), Some("identifier" | "literal")) => self.value(one),
            _ => error(value, format!("not supported: {} in EXEC DLI, which has to be an item or a literal", text_of(value))),
        }
    }

    fn dli_number(&self, value: &Rc<Tree>) -> Result<Expression> {
        let v = self.dli_value(value)?;
        self.number_of(v, value)
    }

    /// A name: `(AREA)`, a literal, or the name itself, as that of a PSB or a segment.
    fn dli_name(&mut self, value: &Rc<Tree>, exec: &Tree) -> Result<DliValue> {
        let _ = exec;
        let text = text_of(value);
        let is_item = text.trim_start().starts_with('(');
        if !is_item && !text.starts_with(['\'', '"']) && self.is_plain_name(value) {
            return Ok(DliValue::Text(Operand::Text(text.trim().to_uppercase().into_bytes())));
        }
        match self.dli_value(value)? {
            Value::Operand(o @ (Operand::Item(_) | Operand::Text(_))) => Ok(DliValue::Text(as_bytes(o))),
            _ => unsupported(value),
        }
    }

    /// Whether it stands for itself, as in SEGMENT(PATIENT) and PSB(PSB1). In the other
    /// options a name is an item.
    fn is_plain_name(&self, value: &Rc<Tree>) -> bool {
        let Some(around) = value.parent() else { return false };
        if around.is_node_named("segment") {
            return true;
        }
        let option = if around.is_node_named("optionName") { around.parent() } else { Some(around) };
        option.and_then(|o| o.child_named("optionName")).is_some_and(|n| squeezed(&n) == "PSB")
    }

    fn dli_area(&mut self, value: &Rc<Tree>, exec: &Tree) -> Result<Argument> {
        match self.dli_value(value)? {
            Value::Operand(Operand::Item(p)) => {
                let end = self.end_of(&p);
                Ok(Argument { end, place: Place { kind: Rc::new(Kind::Text), ..p }, passing: Passing::Reference, is_copy: false })
            }
            Value::Operand(Operand::Text(t)) => {
                let place = self.temporary(&text_of(value), t.len());
                self.add(Operation::Move { from: Operand::Text(t), to: vec![place.clone()] }, exec);
                Ok(Argument { end: Some(place.address + place.size), place, passing: Passing::Reference, is_copy: false })
            }
            _ => unsupported(value),
        }
    }

    // -- the DL/I interface block --------------------------------------------

    /// Makes the DL/I interface block, if the translator does.
    pub fn describe_dib(&mut self, division: &Rc<Tree>) {
        let is_field = |n: &str| DIB_FIELDS.iter().any(|f| f.0 == n);
        let uses = self.program.references.iter().find(|r| r.outcome == Outcome::BuiltIn && is_field(&r.name));
        if self.program.parent.is_some() {
            // Where the translator puts it there is not known.
            if let Some(r) = uses {
                let text = format!("not supported: {} in a program which is in another one", r.name);
                self.fail(Error { position: crate::syntax::position(&r.node), text });
            }
        } else if uses.is_some() || has_command(division) {
            self.dib = Some(self.temporary("DL/I interface block", DIB_SIZE));
        }
    }

    /// Where a field of the DL/I interface block is, if it is one.
    pub fn dib_field(&self, name: &str) -> Option<Place> {
        let block = self.dib.as_ref()?;
        let &(_, start, size) = DIB_FIELDS.iter().find(|f| f.0 == name)?;
        let repr = if self.rules.cuts_binaries { Repr::Binary } else { Repr::WholeBinary };
        let kind = match name {
            "DIBKFBL" => Kind::Number(Number { repr, digits: 4, scale: 0, signed: true }),
            _ => Kind::Text,
        };
        Some(Place { name: name.into(), address: block.address + start, size, kind: Rc::new(kind), ..block.clone() })
    }

    // -- ENTRY 'DLITCBL' -----------------------------------------------------

    /// The PCBs after `ENTRY 'DLITCBL'`, where IMS starts a program. It has to be its
    /// first statement, so that it is the same as the start.
    pub fn dli_entry(&self, division: &Rc<Tree>) -> Result<Option<Vec<ItemId>>> {
        let Some(first) = below(division, "statement").and_then(|s| only(&s).ok()).filter(is_dli_entry) else { return Ok(None) };
        let mut out = Vec::new();
        for c in nodes(&first) {
            match c.name().unwrap_or_default() {
                "literal" => {}
                "byReference" => {}
                "dataName" => match self.definition(&c)? {
                    Some(Definition::Item(i)) if self.program.items[i].section == Section::Linkage => out.push(i),
                    _ => return error(&c, format!("{} is not in the LINKAGE SECTION", upper(&c))),
                },
                _ => return unsupported(&first),
            }
        }
        if upper(&first).contains("RETURNING") || upper(&first).contains("GIVING") {
            return unsupported(&first);
        }
        Ok(Some(out))
    }

    /// The statement itself does nothing.
    pub fn entry_statement(&self, s: &Rc<Tree>) -> Result<()> {
        if !is_dli_entry(s) {
            return unsupported(s);
        }
        if !self.starts_at_entry {
            return error(s, "not supported: ENTRY 'DLITCBL' which is not the first statement, or with parameters in the header as well");
        }
        Ok(())
    }
}

/// The bytes of an item as they are.
fn as_bytes(o: Operand) -> Operand {
    match o {
        Operand::Item(p) => Operand::Item(Place { kind: Rc::new(Kind::Text), ..p }),
        other => other,
    }
}

fn is_dli_entry(s: &Rc<Tree>) -> bool {
    s.is_node_named("entryStatement")
        && s.child_named("literal").is_some_and(|l| upper(&l).trim_matches(['\'', '"']) == "DLITCBL")
}

/// Not those of the programs in it.
fn has_command(node: &Rc<Tree>) -> bool {
    match node.name() {
        Some("execDLIStatement") => true,
        Some("sourceUnit") => false,
        _ => node.children().iter().any(has_command),
    }
}
