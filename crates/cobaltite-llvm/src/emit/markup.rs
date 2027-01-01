//! JSON GENERATE, JSON PARSE, XML GENERATE and XML PARSE: the runtime executes them with
//! `cobaltite_description::markup`, as the interpreter does. As for EXEC CICS, the code gives
//! with each statement a function of its own, `@mk<n>`, which finds where an item of it is, or
//! the value of a number, when the runtime uses it; that of an item of a group also gets the
//! numbers of its occurrences. The processing procedure of XML PARSE is performed by the code,
//! for each event which the runtime finds.

use std::rc::Rc;

use cobaltite_ir::{BlockId, Expression, InProgram, Markup, Operand, ParseXml, Place, Table};
use cobaltite_native::cics::CicsPlace;
use cobaltite_native::markup::{Located, MarkupMeta, MarkupStatement, MarkupTable, MarkupText};
use cobaltite_runtime::markup::{Element, Generate, Indicator, ParseJson, ParseXml as XmlItems, Shape, XmlForm};

use super::cics::Entry;
use super::Gen;

/// The functions of the runtime for them.
pub(super) const DECLARATIONS: &str = "\
declare void @cbl_markup(ptr, i32, ptr, ptr)
declare void @cbl_xml_start(ptr, ptr, i32, ptr, ptr)
declare i1 @cbl_xml_event(ptr, ptr, i32, i32, ptr, ptr)
declare i64 @cbl_given_occurrence(ptr, i64, i64, i32, ptr, i1 zeroext)
";

/// The places which the function of a statement finds.
#[derive(Default)]
struct Entries {
    all: Vec<Entry>,
    subscripts: Vec<(u32, Vec<u32>)>,
    /// Why the statement cannot be compiled.
    refused: Option<String>,
}

impl Entries {
    fn add(&mut self, e: Entry) -> u32 {
        self.all.push(e);
        self.all.len() as u32 - 1
    }

    fn item(&mut self, p: &Place) -> u32 {
        self.add(Entry::Place(p.clone()))
    }

    fn number(&mut self, e: &Expression) -> u32 {
        self.add(Entry::Number(e.clone()))
    }

    /// The place of a group, whose subscripts give the first numbers of the occurrences of
    /// its items.
    fn root(&mut self, p: &Place) -> u32 {
        let at = self.item(p);
        let values = p
            .subscripts
            .iter()
            .map(|s| match &s.index {
                Some(index) => self.add(Entry::Subscript {
                    value: s.value.clone(),
                    index: index.clone(),
                    max: s.max,
                    is_asked: s.is_asked,
                    table: p.name.clone(),
                }),
                None => self.number(&s.value),
            })
            .collect();
        self.subscripts.push((at, values));
        at
    }

    fn text(&mut self, o: &Operand) -> MarkupText {
        match o {
            Operand::Item(p) => MarkupText::Item(self.item(p)),
            Operand::Text(t) => MarkupText::Bytes(t.clone(), false),
            Operand::National(t) => MarkupText::Bytes(t.clone(), true),
            Operand::Figurative(f) => MarkupText::Figurative(f.clone()),
            _ => {
                self.refused = Some("a function as the namespace of XML GENERATE, or its prefix".into());
                MarkupText::Bytes(Vec::new(), false)
            }
        }
    }

    fn table(&mut self, t: &Table) -> MarkupTable {
        MarkupTable { count: self.number(&t.count), min: t.min, max: t.max, is_point: t.is_point }
    }

    fn element(&mut self, e: &Element<InProgram>) -> Element<Located> {
        Element {
            name: e.name.clone(),
            is_exact: e.is_exact,
            place: self.item(&e.place),
            is_alphabetic: e.is_alphabetic,
            occurs: e.occurs.as_ref().map(|t| self.table(t)),
            items: e.items.as_ref().map(|all| all.iter().map(|i| self.element(i)).collect()),
            role: e.role,
            is_suppressed: e.is_suppressed,
            unless: e.unless.clone(),
            boolean: e.boolean.clone(),
            nulls: e.nulls.clone(),
            indicators: e.indicators.iter().map(|i| Indicator { place: self.item(&i.place), flag: i.flag.clone() }).collect(),
            indicator_names: e.indicator_names.clone(),
            ignores_null: e.ignores_null,
        }
    }

    fn shape(&mut self, s: &Shape<InProgram>) -> Shape<Located> {
        Shape { place: self.root(&s.place), element: self.element(&s.element), is_omitted: s.is_omitted }
    }

    fn form(&mut self, f: &XmlForm<InProgram>) -> XmlForm<Located> {
        XmlForm {
            has_declaration: f.has_declaration,
            namespace: f.namespace.as_ref().map(|o| self.text(o)),
            prefix: f.prefix.as_ref().map(|o| self.text(o)),
            suppresses: f.suppresses,
        }
    }

    fn generate(&mut self, g: &Generate<InProgram>) -> Generate<Located> {
        Generate {
            xml: g.xml.as_ref().map(|f| self.form(f)),
            into: self.item(&g.into),
            count: g.count.as_ref().map(|c| self.item(c)),
            code: self.item(&g.code),
            from: self.shape(&g.from),
            point: g.point,
            micro_focus: g.micro_focus,
            all_suppressed_is_null: g.all_suppressed_is_null,
            unsettled: g.unsettled.clone(),
        }
    }

    fn parse_json(&mut self, p: &ParseJson<InProgram>) -> ParseJson<Located> {
        ParseJson { text: self.item(&p.text), into: self.shape(&p.into), code: self.item(&p.code), status: self.item(&p.status), micro_focus: p.micro_focus, encoding: p.encoding.clone(), detail: p.detail, indicating: p.indicating, unsettled: p.unsettled.clone() }
    }

    fn parse_xml(&mut self, p: &XmlItems<InProgram>) -> XmlItems<Located> {
        let mut item = |p: &Place| self.item(p);
        XmlItems {
            from: item(&p.from),
            is_unicode: p.is_unicode,
            code: item(&p.code),
            event: item(&p.event),
            information: item(&p.information),
            texts: [0, 1, 2].map(|i| (item(&p.texts[i].0), item(&p.texts[i].1))),
            empty: [0, 1, 2].map(|i| item(&p.empty[i])),
            micro_focus: p.micro_focus,
            unsettled: p.unsettled.clone(),
        }
    }
}

impl Gen<'_> {
    /// Puts a statement into the metadata, with the function which finds its places. `None`
    /// if it is refused.
    fn markup_statement(&mut self, e: Entries, statement: MarkupStatement) -> Option<usize> {
        if let Some(what) = e.refused {
            self.refuse(&what);
            return None;
        }
        let places = e
            .all
            .iter()
            .map(|e| match e {
                Entry::Place(p) | Entry::Area(cobaltite_ir::Argument { place: p, .. }) => CicsPlace { name: p.name.clone(), kind: self.t.kind(&p.kind), size: p.size as u64 },
                // A number has no kind of its own.
                Entry::Number(_) | Entry::Subscript { .. } => CicsPlace { name: String::new(), kind: u32::MAX, size: 0 },
            })
            .collect();
        let index = self.t.meta.markup.len();
        self.t.meta.markup.push(MarkupMeta { statement, program: self.program as u32, places, subscripts: e.subscripts });
        self.markup_locators.push((index, e.all));
        Some(index)
    }

    pub(super) fn markup(&mut self, m: &Markup) {
        let mut e = Entries::default();
        let statement = match m {
            Markup::Generate(g) => MarkupStatement::Generate(e.generate(g)),
            Markup::ParseJson(p) => MarkupStatement::ParseJson(e.parse_json(p)),
            Markup::StartXml(p) => {
                let Some(index) = self.xml_statement(p) else { return };
                let env = self.call_env();
                self.line(format!("call void @cbl_xml_start(ptr %ctx, ptr %perf, i32 {index}, ptr @mk{index}, ptr {env})"));
                return;
            }
        };
        let Some(index) = self.markup_statement(e, statement) else { return };
        let env = self.call_env();
        self.line(format!("call void @cbl_markup(ptr %ctx, i32 {index}, ptr @mk{index}, ptr {env})"));
    }

    /// The number of XML PARSE in the metadata, which its start and its events share.
    fn xml_statement(&mut self, p: &Rc<ParseXml>) -> Option<usize> {
        if let Some(index) = self.xml_statements.get(&Rc::as_ptr(p)) {
            return Some(*index);
        }
        let mut e = Entries::default();
        let items = e.parse_xml(&p.items);
        let index = self.markup_statement(e, MarkupStatement::ParseXml(items, p.ask as u32))?;
        self.xml_statements.insert(Rc::as_ptr(p), index);
        Some(index)
    }

    /// The end of the block `at`, where XML PARSE looks for the next event: if there is one, it
    /// performs the processing procedure, and comes back here after it; else it goes on.
    pub(super) fn xml_event(&mut self, at: BlockId, p: &Rc<ParseXml>) {
        let Some(index) = self.xml_statement(p) else { return };
        let env = self.call_env();
        let more = self.call("i1", "cbl_xml_event", &format!("ptr %ctx, ptr %perf, i32 {at}, i32 {index}, ptr @mk{index}, ptr {env}"));
        let (perform, done) = (self.label(), self.to(p.done));
        self.line(format!("br i1 {more}, label %{perform}, label %{done}"));
        self.start(&perform);
        self.line(format!("call void @cbl_perform(ptr %perf, i32 {at}, i32 {}, i32 {})", p.last, p.ask));
        let first = self.to(p.first);
        self.line(format!("br label %{first}"));
    }
}
