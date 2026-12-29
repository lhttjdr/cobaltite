//! JSON GENERATE, XML GENERATE and JSON PARSE. What a statement does is in `CobolMarkup`, which has
//! the rules of `cobaltite_description::markup` in Java, method for method. The tests of the
//! interpreter run in Java as well and keep the two the same (crates/cobaltite-java/tests/markup.rs).
//! XML PARSE is refused.
//!
//! The statement is a constant of the class: that of `cobaltite_runtime::markup` with [`InJava`] as
//! its parts, in the JSON which serde makes of it. An item of the group or table is told by where it
//! is in that, so the code only gives `CobolMarkup` the `Cobol.Area` of the group. The records are
//! areas for that (`areas.rs`).

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_ir::{misplaced, Cut, Expression, InProgram, Markup, Operand, Operation, Place, Subscript, Table};
use cobaltite_runtime::markup::{Element, Generate, Indicator, ParseJson, Parts, Shape, XmlForm};
use cobaltite_runtime::{Decimal, Kind};
use cobaltite_semantics::{Definition, ItemId};
use serde::Serialize;

use crate::statements::Reach;
use crate::syntax::{body, Result};
use crate::encoded::quoted_text;
use crate::texts::quoted;
use crate::Translator;

/// The special registers which Java has for the statements, and their fields.
pub(crate) const REGISTERS: [(&str, &str); 3] = [("JSON-CODE", "jsonCode"), ("JSON-STATUS", "jsonStatus"), ("XML-CODE", "xmlCode")];

/// The field of a special register.
pub(crate) fn register(p: &Place) -> Option<&'static str> {
    REGISTERS.iter().find(|r| p.item.is_none() && p.name == r.0).map(|r| r.1)
}

/// The statements which are translated here.
pub(crate) fn is_one(s: &Tree) -> bool {
    ["jsonGenerateStatement", "xmlGenerateStatement", "jsonParseStatement"].iter().any(|n| s.is_node_named(n))
}

/// The statements as `CobolMarkup` reads them.
#[derive(Clone, Debug)]
enum InJava {}

impl Parts for InJava {
    /// `None` for a special register, which is a field of the class.
    type Item = Option<ItemOf>;
    type Text = NameOf;
    type Table = TableOf;
}

#[derive(Clone, Debug, Serialize)]
struct ItemOf {
    name: String,
    kind: Kind,
    /// The symbols of an edited item, as `Cobol.edit` has them.
    codes: Option<String>,
    /// Which of the items outside the group or table it is: an indicator of JSON PARSE.
    outside: Option<usize>,
    /// Where it is in the group or table of the statement, or from the first occurrence of an item outside it: its first occurrence, and how far apart
    /// those of each table in it are.
    offset: usize,
    strides: Vec<usize>,
    size: usize,
}

/// A literal, each character of which is a byte, or which of the items it is.
#[derive(Clone, Debug, Serialize)]
struct NameOf {
    text: Option<String>,
    which: usize,
    is_national: bool,
}

/// How many occurrences there always are, or which of the numbers tells it.
#[derive(Clone, Debug, Serialize)]
struct TableOf {
    count: Option<u64>,
    which: usize,
    min: u64,
    max: u64,
}

/// What `CobolMarkup.generateOf` reads.
#[derive(Serialize)]
struct Generating {
    is_gnucobol: bool,
    statement: Generate<InJava>,
}

/// Makes a statement for Java, with what its code has to find.
#[derive(Default)]
struct Maker<'a> {
    counts: Vec<&'a Expression>,
    names: Vec<&'a Place>,
    /// The indicators which are not in the group.
    outside: Vec<&'a Place>,
}

/// An item of its own.
fn item(p: &Place) -> Option<ItemOf> {
    item_in(p, p)
}

/// An item of a group or table.
fn item_in(p: &Place, root: &Place) -> Option<ItemOf> {
    p.item?;
    Some(ItemOf {
        name: p.name.clone(),
        kind: (*p.kind).clone(),
        codes: match &*p.kind {
            Kind::Edited(e) | Kind::NationalEdited(e) => Some(e.symbol_codes()),
            _ => None,
        },
        outside: None,
        offset: p.address - root.address,
        strides: p.subscripts.iter().skip(root.subscripts.len()).map(|s| s.stride).collect(),
        size: p.size,
    })
}

impl<'a> Maker<'a> {
    fn table(&mut self, t: &'a Table) -> TableOf {
        let count = match &t.count {
            Expression::Number(n) => n.to_integer().and_then(|n| u64::try_from(n).ok()),
            _ => None,
        };
        if count.is_none() {
            self.counts.push(&t.count);
        }
        TableOf { count, which: self.counts.len().saturating_sub(1), min: t.min, max: t.max }
    }

    fn element(&mut self, e: &'a Element<InProgram>, root: &Place) -> Element<InJava> {
        Element {
            name: e.name.clone(),
            is_exact: e.is_exact,
            place: item_in(&e.place, root),
            is_alphabetic: e.is_alphabetic,
            occurs: e.occurs.as_ref().map(|t| self.table(t)),
            items: e.items.as_ref().map(|all| all.iter().map(|i| self.element(i, root)).collect()),
            role: e.role,
            is_suppressed: e.is_suppressed,
            unless: e.unless.clone(),
            boolean: e.boolean.clone(),
            nulls: e.nulls.clone(),
            indicators: e.indicators.iter().map(|i| Indicator { place: self.indicator(&i.place, root), flag: i.flag.clone() }).collect(),
            indicator_names: e.indicator_names.clone(),
            ignores_null: e.ignores_null,
        }
    }

    /// An indicator, which can be outside the group for JSON PARSE.
    fn indicator(&mut self, p: &'a Place, root: &Place) -> Option<ItemOf> {
        let size = root.cut.as_ref().map_or(root.size, |c| root.size.max(c.max as usize * c.stride));
        let is_inside = p.area == root.area && root.address <= p.address && p.address + p.size <= root.address + size;
        if is_inside {
            return item_in(p, root);
        }
        self.outside.push(p);
        let which = self.outside.len() - 1;
        let item = item_in(p, &Place { address: p.address, ..root.clone() })?;
        Some(ItemOf { outside: Some(which), ..item })
    }

    fn shape(&mut self, s: &'a Shape<InProgram>) -> Shape<InJava> {
        Shape { place: item(&s.place), element: self.element(&s.element, &s.place), is_omitted: s.is_omitted }
    }

    fn name(&mut self, o: &'a Operand) -> NameOf {
        let literal = |t: &[u8], is_national| NameOf { text: Some(t.iter().map(|b| *b as char).collect()), which: 0, is_national };
        match o {
            Operand::Text(t) => literal(t, false),
            Operand::National(t) => literal(t, true),
            Operand::Figurative(f) => literal(&cobaltite_runtime::figurative_bytes(f, 1), false),
            Operand::Item(p) => {
                self.names.push(p);
                NameOf { text: None, which: self.names.len() - 1, is_national: p.kind.is_national() }
            }
            _ => unreachable!("the lowering takes only literals and items for a namespace and its prefix (`name_of_namespace`)"),
        }
    }

    fn generate(&mut self, g: &'a Generate<InProgram>) -> Generate<InJava> {
        Generate {
            xml: g.xml.as_ref().map(|f| XmlForm {
                has_declaration: f.has_declaration,
                namespace: f.namespace.as_ref().map(|o| self.name(o)),
                prefix: f.prefix.as_ref().map(|o| self.name(o)),
                suppresses: f.suppresses,
            }),
            into: item(&g.into),
            count: g.count.as_ref().map(item),
            code: None,
            from: self.shape(&g.from),
            point: g.point,
            micro_focus: g.micro_focus,
            unsettled: g.unsettled.clone(),
        }
    }

    fn parse(&mut self, p: &'a ParseJson<InProgram>) -> ParseJson<InJava> {
        ParseJson { text: item(&p.text), into: self.shape(&p.into), code: None, status: None, micro_focus: p.micro_focus, encoding: p.encoding.clone(), detail: p.detail, indicating: p.indicating, unsettled: p.unsettled.clone() }
    }
}

// -- the places of a statement ------------------------------------------------------------------

fn element_places<'p>(e: &'p Element<InProgram>, out: &mut Vec<&'p Place>) {
    out.push(&e.place);
    out.extend(e.indicators.iter().map(|i| &i.place));
    e.items.iter().flatten().for_each(|i| element_places(i, out));
}

/// What a statement changes.
pub(crate) fn changed(m: &Markup) -> Vec<&Place> {
    match m {
        Markup::Generate(g) => std::iter::once(&g.into).chain(&g.count).chain([&g.code]).collect(),
        Markup::ParseJson(p) => {
            let mut out = vec![&p.into.place, &p.code, &p.status];
            element_places(&p.into.element, &mut out);
            out
        }
        Markup::StartXml(_) => Vec::new(),
    }
}

/// The numbers of occurrences of its tables.
pub(crate) fn counts(m: &Markup) -> Vec<&Expression> {
    fn of<'p>(e: &'p Element<InProgram>, out: &mut Vec<&'p Expression>) {
        out.extend(e.occurs.as_ref().map(|t| &t.count));
        e.items.iter().flatten().for_each(|i| of(i, out));
    }
    let mut out = Vec::new();
    match m {
        Markup::Generate(g) => of(&g.from.element, &mut out),
        Markup::ParseJson(p) => of(&p.into.element, &mut out),
        Markup::StartXml(_) => {}
    }
    out
}

/// The items with a namespace and its prefix.
pub(crate) fn names(m: &Markup) -> Vec<&Operand> {
    match m {
        Markup::Generate(g) => g.xml.iter().flat_map(|f| f.namespace.iter().chain(&f.prefix)).collect(),
        _ => Vec::new(),
    }
}

/// All items of a statement, without the special registers.
pub(crate) fn items(m: &Markup) -> Vec<&Place> {
    let mut out = Vec::new();
    match m {
        Markup::Generate(g) => {
            out.extend(std::iter::once(&g.into).chain(&g.count).chain([&g.from.place]));
            element_places(&g.from.element, &mut out);
        }
        Markup::ParseJson(p) => {
            out.extend([&p.text, &p.into.place]);
            element_places(&p.into.element, &mut out);
        }
        Markup::StartXml(_) => {}
    }
    out
}

/// The records whose bytes the statements of a program use, and whether they get characters.
pub(crate) fn records(program: &crate::nest::Program, ir: &cobaltite_ir::Program) -> Vec<(ItemId, bool)> {
    let root = |mut item: ItemId| {
        while let Some(p) = program.items[item].parent {
            item = p;
        }
        item
    };
    let mut out = Vec::new();
    for (o, _) in ir.blocks.iter().flat_map(|b| &b.operations) {
        let Operation::Markup(m) = o else { continue };
        let named = names(m).into_iter().filter_map(|o| if let Operand::Item(p) = o { Some(p) } else { None });
        out.extend(items(m).into_iter().chain(named).filter_map(|p| p.item).map(|i| (root(i), false)));
        out.extend(changed(m).into_iter().filter_map(|p| p.item).map(|i| (root(i), true)));
    }
    // Those which get characters first.
    out.sort_unstable_by_key(|(i, is_set)| (*i, !is_set));
    out.dedup_by_key(|r| r.0);
    out
}

impl<'a> Translator<'a> {
    /// JSON GENERATE, XML GENERATE or JSON PARSE, and what follows ON EXCEPTION and NOT ON EXCEPTION.
    pub(crate) fn markup(&mut self, s: &Rc<Tree>) -> Result<Reach> {
        let mut is_xml = false;
        for o in self.operations(s) {
            match o {
                Operation::Markup(m) => {
                    is_xml = matches!(&**m, Markup::Generate(g) if g.xml.is_some());
                    self.markup_operation(m)?;
                }
                other => self.operation(other, s)?,
            }
        }
        let rules = &self.ir.rules;
        let (failed, mut succeeded) = (body(s, "onException"), body(s, "notOnException"));
        // A phrase which the grammar gives to a DISPLAY before it, as `exceptions` of the IR has it.
        if succeeded.is_none() && !rules.display_has_exceptions {
            succeeded = failed.as_ref().and_then(misplaced).and_then(|p| p.child_named("nestedStatements"));
        }
        let (test, inverse) = match (is_xml, rules.markup_is_gnucobol) {
            // The hexadecimal digits for what XML cannot have are no exception for GnuCOBOL.
            (true, true) => ("xmlCode != 0 && xmlCode != 417", "xmlCode == 0 || xmlCode == 417"),
            (true, false) => ("xmlCode != 0", "xmlCode == 0"),
            (false, _) => ("jsonCode != 0", "jsonCode == 0"),
        };
        self.branch(test, inverse, failed.as_ref(), succeeded.as_ref())
    }

    fn markup_operation(&mut self, m: &'a Markup) -> Result<()> {
        let mut maker = Maker::default();
        let constant = format!("{}_{}", if matches!(m, Markup::Generate(g) if g.xml.is_some()) { "XML" } else { "JSON" }, self.sql_statements.len() + 1);
        let (about, class, json) = match m {
            Markup::Generate(g) => {
                let statement = maker.generate(g);
                let about = format!("{} GENERATE {} FROM {}", if g.xml.is_some() { "XML" } else { "JSON" }, g.into.name, g.from.place.name);
                (about, "Generate", serde_json::to_string(&Generating { is_gnucobol: self.ir.rules.markup_is_gnucobol, statement }))
            }
            Markup::ParseJson(p) => (format!("JSON PARSE {} INTO {}", p.text.name, p.into.place.name), "Parse", serde_json::to_string(&maker.parse(p))),
            Markup::StartXml(_) => return self.no("XML PARSE"),
        };
        let json = json.expect("it is made of what serde writes");
        // A constant of Java has 65535 bytes at most, and one of these two for a character: `CobolMarkup` joins them.
        let json = json.as_bytes().chunks(20_000).map(quoted).collect::<Vec<_>>().join(", ");
        self.sql_statements.push(format!("    /** {about} */\n    private static final CobolMarkup.{class} {constant} = CobolMarkup.{}Of({json});", class.to_lowercase()));

        let outer = self.sql_indices.replace(Vec::new());
        let arguments = self.markup_arguments(m, &maker);
        let captured = std::mem::replace(&mut self.sql_indices, outer).unwrap_or_default();
        let arguments = arguments?.join(", ");
        for (local, expression) in &captured {
            self.method.line(format!("final int {local} = {expression};"));
        }
        match m {
            Markup::Generate(g) => {
                let code = self.markup_register(&g.code)?;
                let order = self.collation().map_or("null", |o| o.0).to_string();
                self.method.line(format!("{code} = CobolMarkup.generate({constant}, {order}, {arguments});"));
            }
            Markup::ParseJson(p) => {
                let code = self.markup_register(&p.code)?;
                // The field itself, not what the program reads (`Translator::path`).
                self.markup_register(&p.status)?;
                let status = register(&p.status).expect("JSON-STATUS is one");
                self.method.line(format!("{code} = CobolMarkup.parse({constant}, {arguments});"));
                self.method.line(format!("{status} = CobolMarkup.status();"));
            }
            Markup::StartXml(_) => {}
        }
        Ok(())
    }

    /// What `CobolMarkup` gets after the statement: its items, and what finds the numbers of
    /// occurrences and the names when it uses them.
    fn markup_arguments(&mut self, m: &'a Markup, maker: &Maker<'a>) -> Result<Vec<String>> {
        let mut out = Vec::new();
        match m {
            Markup::Generate(g) => {
                out.push(self.markup_area(&g.into)?);
                out.push(self.shape_area(&g.from)?);
                out.push(g.count.as_ref().map_or(Ok("null".into()), |c| self.markup_area(c))?);
            }
            Markup::ParseJson(p) => {
                out.push(self.markup_area(&p.text)?);
                out.push(self.shape_area(&p.into)?);
            }
            Markup::StartXml(_) => {}
        }
        let mut counts = Vec::new();
        for &e in &maker.counts {
            let number = self.number(e)?;
            // The variable of a loop, which is a local one, cannot be read in a lambda.
            let is_local = matches!(e, Expression::Item(p) if p.item.is_some_and(|i| self.fields.locals.contains(&Definition::Item(i))));
            if is_local {
                let name = self.method.names.add("occurrences");
                self.method.line(format!("final BigDecimal {name} = {};", number.big()));
                counts.push(name);
            } else {
                counts.push(number.argument());
            }
        }
        out.push(found_by_number(&counts));
        if matches!(m, Markup::ParseJson(_)) {
            // The first occurrence after the subscripts of the statement; `Item.in` goes on from there.
            let outside = maker.outside.iter().map(|p| self.markup_area(p)).collect::<Result<Vec<_>>>()?;
            out.push(found_by_number(&outside));
        }
        if matches!(m, Markup::Generate(_)) {
            let names = maker.names.iter().map(|p| self.markup_area(p)).collect::<Result<Vec<_>>>()?;
            out.push(found_by_number(&names));
        }
        Ok(out)
    }

    fn markup_register(&mut self, p: &Place) -> Result<String> {
        match register(p) {
            Some(_) => self.path(p),
            None => self.no(format!("{} here", p.name)),
        }
    }

    /// The group or table which is generated or parsed: of a whole table all occurrences.
    fn shape_area(&mut self, s: &'a Shape<InProgram>) -> Result<String> {
        let Some(table) = &s.element.occurs else { return self.markup_area(&s.place) };
        let Some(item) = s.place.item else { return self.no(format!("{} here", s.place.name)) };
        let mut first = Place { cut: None, ..s.place.clone() };
        first.subscripts.push(Subscript { value: Expression::Number(Decimal::new(1, 0)), max: table.max, stride: table.stride, within: None });
        let first = self.area_of(item, &first)?;
        let size = match &s.place.cut {
            Some(cut) => self.markup_length(&s.place, cut)?,
            None => s.place.size.to_string(),
        };
        Ok(format!("{first}.within(0, {size})"))
    }

    fn markup_area(&mut self, p: &Place) -> Result<String> {
        let Some(item) = p.item else { return self.no(format!("{} here", p.name)) };
        let Some(cut) = &p.cut else { return self.area_of(item, p) };
        if p.part.is_some() {
            return self.no(format!("a part of {}, whose length depends on an item, here", p.name));
        }
        let area = self.area_of(item, &Place { cut: None, ..p.clone() })?;
        let size = self.markup_length(p, cut)?;
        Ok(format!("{area}.within(0, {size})"))
    }

    /// The length of a group with an OCCURS DEPENDING ON at its end, after a check of the number of
    /// occurrences, which can have a sign.
    fn markup_length(&mut self, p: &Place, cut: &Cut) -> Result<String> {
        let count = self.integer(&cut.count)?.argument();
        let fixed = self.whole_size(p) - cut.max as usize * cut.stride;
        Ok(format!("{fixed} + {} * Cobol.occurrences({count}, {}, {}, {}, {})", cut.stride, cut.least, cut.max, crate::texts::point_of_count(cut.is_point, cut.least), quoted_text(&p.name)))
    }
}

/// A lambda which gives each of these for its number; `null` if there are none.
fn found_by_number(all: &[String]) -> String {
    let Some((last, before)) = all.split_last() else { return "null".into() };
    if before.is_empty() {
        return format!("which -> {last}");
    }
    let cases: String = before.iter().enumerate().map(|(i, code)| format!("case {i} -> {code}; ")).collect();
    format!("which -> switch (which) {{ {cases}default -> {last}; }}")
}
