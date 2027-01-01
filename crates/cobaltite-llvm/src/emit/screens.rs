//! ACCEPT and DISPLAY on the screen: the runtime executes a statement with
//! `cobaltite_description::screens`, as the interpreter does. As for EXEC CICS, the code gives
//! with each statement a function of its own, `@scr<n>`, which finds where an item of it is,
//! or the value of a number, when the runtime uses it.

use cobaltite_ir::{Expression, Operand, Place};
use cobaltite_native::cics::CicsPlace;
use cobaltite_native::screens::{Located, ScreenMeta, ScreenNumber, ScreenStatement, TextOf};
use cobaltite_runtime::screen::program::{Colours, Corner, Form, Input, Piece, ScreenCall, Showing, Spot, Step, What, Window};
use cobaltite_runtime::Figurative;

use super::cics::Entry;
use super::Gen;

type InProgram = cobaltite_ir::InProgram;

/// The functions of the runtime for it.
pub(super) const DECLARATIONS: &str = "\
declare void @cbl_screen(ptr, i32, ptr, ptr)
declare void @cbl_accept_escape_key(ptr, i32, ptr, i64)
";

/// The places which the function of a statement finds.
#[derive(Default)]
struct Entries {
    all: Vec<Entry>,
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

    fn number(&mut self, e: &Expression) -> ScreenNumber {
        ScreenNumber { value: self.add(Entry::Number(e.clone())), is_literal: matches!(e, Expression::Number(_)) }
    }

    fn text(&mut self, o: &Operand) -> TextOf {
        match o {
            Operand::Item(p) => TextOf::Item(self.item(p)),
            Operand::Figurative(Figurative::All(t)) => TextOf::All(t.clone()),
            Operand::Figurative(f) => TextOf::Figurative(f.clone()),
            Operand::Text(t) | Operand::National(t) => TextOf::Bytes(t.clone()),
            _ => {
                self.refused = Some("a function on the screen".into());
                TextOf::Bytes(Vec::new())
            }
        }
    }

    fn step(&mut self, s: &Step<InProgram>) -> Step<Located> {
        match s {
            Step::To(e) => Step::To(self.number(e)),
            Step::By(e) => Step::By(self.number(e)),
        }
    }

    fn colours(&mut self, c: &Colours<InProgram>) -> Colours<Located> {
        Colours {
            foreground: c.foreground.as_ref().map(|e| self.number(e)),
            background: c.background.as_ref().map(|e| self.number(e)),
            is_bright: c.is_bright,
            blinks: c.blinks,
            is_reverse: c.is_reverse,
            is_underlined: c.is_underlined,
        }
    }

    fn piece(&mut self, p: &Piece<InProgram>) -> Piece<Located> {
        let spot = match &p.spot {
            Spot::Offset(n) => Spot::Offset(*n),
            Spot::Grid { line, column } => Spot::Grid { line: line.as_ref().map(|s| self.step(s)), column: column.as_ref().map(|s| self.step(s)) },
        };
        let what = match &p.what {
            What::Nothing => What::Nothing,
            What::Text { from, size } => What::Text { from: self.text(from), size: size.as_ref().map(|e| self.number(e)) },
            What::ClearToEnd => What::ClearToEnd,
            What::ClearToEndOfLine => What::ClearToEndOfLine,
            What::ClearAll => What::ClearAll,
            What::Field(input) => {
                What::Field(Box::new(Input { place: self.item(&input.place), to: input.to.iter().map(|p| self.item(p)).collect(), options: input.options }))
            }
        };
        Piece {
            spot,
            size: p.size,
            what,
            colours: self.colours(&p.colours),
            blank: p.blank,
            erase: p.erase,
            has_bell: p.has_bell,
            control: p.control.as_ref().map(|c| self.item(c)),
            clearing: p.clearing,
        }
    }

    fn showing(&mut self, s: &Showing<InProgram>) -> Showing<Located> {
        let at = match &s.at {
            Corner::First => Corner::First,
            Corner::Behind => Corner::Behind,
            Corner::Cursor => Corner::Cursor,
            Corner::Packed(p) => Corner::Packed(self.item(p)),
            Corner::Numbers(line, column) => Corner::Numbers(self.number(line), self.number(column)),
        };
        Showing { at, pieces: s.pieces.iter().map(|p| self.piece(p)).collect(), levels: s.levels.clone() }
    }

    fn form(&mut self, f: &Form<InProgram>) -> Form<Located> {
        Form {
            fields: self.showing(&f.fields),
            status: f.status.as_ref().map(|p| self.item(p)),
            cursor: f.cursor.as_ref().map(|p| self.item(p)),
            comma_is_point: f.comma_is_point,
            timeout: f.timeout.as_ref().map(|e| self.number(e)),
            is_time_out: f.is_time_out,
        }
    }
}

/// A statement on the screen, as the IR has it.
pub(super) enum OnScreen<'a> {
    Display(&'a [Showing<InProgram>]),
    Accept(&'a Form<InProgram>),
    Call(&'a ScreenCall<InProgram>),
}

impl Gen<'_> {
    pub(super) fn screen(&mut self, s: OnScreen) {
        let mut e = Entries::default();
        let statement = match s {
            OnScreen::Display(all) => ScreenStatement::Display(all.iter().map(|s| e.showing(s)).collect()),
            OnScreen::Accept(form) => ScreenStatement::Accept(Box::new(e.form(form))),
            OnScreen::Call(ScreenCall::Keys { function, group }) => ScreenStatement::Call(ScreenCall::Keys { function: e.item(function), group: e.item(group) }),
            OnScreen::Call(ScreenCall::Window(w)) => ScreenStatement::Call(ScreenCall::Window(Box::new(Window {
                line: w.line.as_ref().map(|n| e.number(n)),
                column: w.column.as_ref().map(|n| e.number(n)),
                columns: w.columns.as_ref().map(|n| e.number(n)),
                lines: w.lines.as_ref().map(|n| e.number(n)),
                erases: w.erases,
                is_reversed: w.is_reversed,
                foreground: w.foreground.as_ref().map(|n| e.number(n)),
                background: w.background.as_ref().map(|n| e.number(n)),
                colour: w.colour.as_ref().map(|n| e.number(n)),
                is_bright: w.is_bright,
                area: w.area.as_ref().map(|p| e.item(p)),
                levels: w.levels.clone(),
            }))),
            OnScreen::Call(ScreenCall::CloseWindow { area, levels }) => ScreenStatement::Call(ScreenCall::CloseWindow { area: e.item(area), levels: levels.clone() }),
        };
        if let Some(what) = e.refused {
            return self.refuse(&what);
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
        let index = self.t.meta.screens.len();
        self.t.meta.screens.push(ScreenMeta { statement, program: self.program as u32, places });
        let env = self.call_env();
        self.screen_locators.push((index, e.all));
        self.line(format!("call void @cbl_screen(ptr %ctx, i32 {index}, ptr @scr{index}, ptr {env})"));
    }
}
