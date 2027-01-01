//! ACCEPT and DISPLAY on the screen, and the SCREEN SECTION, as Micro Focus has
//! them, and in [`gnucobol`] as GnuCOBOL has them. See [`Screens`].

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::unspecified::registry;
use cobaltite_rules::Screens;
use cobaltite_runtime::screen::program as generic;
use cobaltite_runtime::screen::program::unsettled;
use cobaltite_runtime::screen::{can_edit, FieldOptions};
use cobaltite_runtime::{figurative_bytes, Decimal, Figurative, Kind, Repr, SignPlace};
use cobaltite_semantics::{Category, Definition, ItemId, OtherName, Target};

use crate::environment::all_below;
use crate::length::Length;
use crate::lower::{zero_or_space, Lowerer};
use crate::operands::{binary, shape, Value};
use crate::rules::most_digits;
use crate::statements::{check_move, is_number_for_de_edit, Context};
use crate::syntax::{below, error, nodes, only, parts, text_of, unsupported, upper, Result};
use crate::*;

type Part = crate::syntax::Part;

mod gnucobol;

/// The longest item which can be on the screen.
const MAX_SIZE: usize = 8191;
/// Longer numbers are typed in another way.
const MAX_FIXED: usize = 32;

pub use cobaltite_runtime::screen::program::{Blank, Clearing, Erase};

impl generic::Parts for crate::cics::InProgram {
    type Text = Operand;
    type Number = Expression;
    type Item = Place;
}

/// What one operand of DISPLAY does, or all of ACCEPT.
pub type Showing = generic::Showing<crate::cics::InProgram>;
pub type Corner = generic::Corner<crate::cics::InProgram>;
pub type Piece = generic::Piece<crate::cics::InProgram>;
pub type Spot = generic::Spot<crate::cics::InProgram>;
pub type Step = generic::Step<crate::cics::InProgram>;
pub type What = generic::What<crate::cics::InProgram>;
pub type Input = generic::Input<crate::cics::InProgram>;
pub type Colours = generic::Colours<crate::cics::InProgram>;
/// ACCEPT. Fails if it was ended by a key for that.
pub type Form = generic::Form<crate::cics::InProgram>;
pub type ScreenCall = generic::ScreenCall<crate::cics::InProgram>;

/// What a statement or a clause tells of an item.
#[derive(Clone, Default)]
struct Options {
    colours: Colours,
    blank: Option<Blank>,
    erase: Option<Erase>,
    has_bell: bool,
    field: FieldOptions,
    size: Option<Expression>,
    control: Option<Place>,
    /// BEFORE TIME of the window syntax, in hundredths of a second (BKUIUIWNSYS003F001).
    time: Option<Expression>,
    /// TIME-OUT AFTER, in seconds or tenths of a second (HRLHLHPDF801).
    time_out: Option<Expression>,
    /// Two of these phrases, one of them TIME-OUT.
    has_two_times: bool,
}

/// An entry of the SCREEN SECTION.
pub(crate) struct Entry {
    /// Its place in the other names of the program, if it has one.
    other: Option<usize>,
    level: u32,
    node: Rc<Tree>,
    line: Option<Rc<Tree>>,
    column: Option<Rc<Tree>>,
    options: Rc<Vec<Rc<Tree>>>,
    size: usize,
    content: Content,
}

enum Content {
    Nothing,
    Text(Operand),
    /// With FROM, TO or USING: the characters which are on the screen.
    Work { place: Place, from: Option<Rc<Tree>>, to: Option<Rc<Tree>> },
}

fn number(n: i128) -> Expression {
    Expression::Number(Decimal::new(n, 0))
}

fn level_of(entry: &Rc<Tree>) -> u32 {
    entry.child_named("levelNumber").and_then(|l| text_of(&l).parse().ok()).unwrap_or_default()
}

/// What a group has for the items in it: "a clause that appears in the description of a group screen item applies to all the
/// elementary subordinate items in that group in whose descriptions it would be allowed" (HRLHLHPDF501 of Micro Focus).
#[derive(Clone, Default)]
struct Handed {
    options: Rc<Vec<Rc<Tree>>>,
    /// The clause BLANK WHEN ZERO, see `Program::takes_blank_when_zero_of_group`. Only [by the pages](Lowerer::is_by_pages).
    blank_when_zero: Option<Rc<Tree>>,
    /// JUSTIFIED. Only by the pages.
    is_justified: bool,
}

/// The clauses among [`Handed::options`] which hold for all items in a group. BLANK SCREEN clears the screen once, before anything
/// is shown (HRLHLHPDF505), see [`Clearing`]; the pages allow the others only for elementary items, see `only_for_items`.
fn is_inherited(clause: &str) -> bool {
    !matches!(clause, "blankPhrase" | "blankClause" | "erasePhrase" | "eraseClause" | "beepPhrase" | "bellClause")
}

impl<'a> Lowerer<'a> {
    // -- which statements are for the screen ---------------------------------

    /// CONSOLE IS CRT
    fn console_is_screen(&self) -> bool {
        self.outwards().any(|l| {
            let mut all = Vec::new();
            all_below(&l.program.node, "consoleIsCRT", &mut all);
            !all.is_empty()
        })
    }

    /// The item of the screen which a name stands for, if it does.
    fn screen_item(&self, node: &Rc<Tree>) -> Result<Option<(&Lowerer<'a>, usize, usize)>> {
        let Ok(name) = self.name(node) else { return Ok(None) };
        let Ok(Some(Target { program, definition: Definition::Other(i) })) = self.resolved(&name.node) else { return Ok(None) };
        let Some((up, there)) = self.around(program) else { return Ok(None) };
        let is_it = |o: &OtherName| o.kind == "screen item";
        Ok(is_it(&there.program.others[i]).then_some((there, up, i)))
    }

    /// With DISPLAY"CRT" a DISPLAY without UPON is for the screen, see `Settings::displays_on_crt`.
    fn is_for_screen(&self, s: &Rc<Tree>, is_display: bool) -> Result<bool> {
        let mut upon = None;
        for p in parts(s) {
            let n = match p {
                Part::Word(w) if w == "ERASE" => return Ok(true),
                // FROM CRT
                Part::Word(w) if w == "CRT" => return Ok(true),
                Part::Word(_) => continue,
                Part::Node(n) => n,
            };
            match n.name().unwrap_or_default() {
                "dtAtPositioning" if self.is_dereferencing_at(&n) => {}
                "positionSpecification" | "dtAtPositioning" | "dtLineColPositioning" | "modeIsBlockPhrase" | "screenEntryPhrase" => return Ok(true),
                "onException" | "notOnException" | "onEscape" | "notOnEscape" if s.is_node_named("acceptScreenFormat") => return Ok(true),
                "identifier" if self.screen_item(&n)?.is_some() => return Ok(true),
                "uponClause" => upon = Some(self.device_upon(&n)?),
                "withNoAdvancing" => upon = Some("CONSOLE".into()),
                _ => {}
            }
        }
        Ok(match upon {
            Some(name) => matches!(name.as_str(), "CRT" | "CRT-UNDER"),
            None => self.console_is_screen() || (is_display && self.program.settings_at(s).displays_on_crt),
        })
    }

    // -- DISPLAY -------------------------------------------------------------

    /// Whether the statement is for the screen. If so it is done.
    pub fn display_on_screen(&mut self, s: &Rc<Tree>) -> Result<bool> {
        if self.rules.screens == Screens::GnuCobol {
            return self.display_for_gnucobol(s);
        }
        if self.rules.screens != Screens::MicroFocus || !self.is_for_screen(s, true)? {
            return Ok(false);
        }
        // The operands, each with what is before and after it.
        let mut all: Vec<Vec<Part>> = Vec::new();
        let (mut is_under, mut has_position) = (false, false);
        for p in parts(s) {
            let starts = match &p {
                Part::Word(w) if w == "DISPLAY" => continue,
                Part::Word(w) => w == "ERASE",
                Part::Node(n) => match n.name().unwrap_or_default() {
                    "end" => continue,
                    // See `misplaced`.
                    "notOnException" if self.taken.iter().any(|t| Rc::ptr_eq(t, n)) => continue,
                    "uponClause" => {
                        match self.device(&only(n)?)?.as_str() {
                            "CRT" => {}
                            "CRT-UNDER" => is_under = true,
                            _ => return unsupported(s),
                        }
                        continue;
                    }
                    "positionSpecification" | "identifier" | "literal" => true,
                    _ => false,
                },
            };
            if starts && !std::mem::take(&mut has_position) {
                all.push(Vec::new());
            }
            has_position |= matches!(&p, Part::Node(n) if n.is_node_named("positionSpecification"));
            match all.last_mut() {
                Some(last) => last.push(p),
                None => return unsupported(s),
            }
        }
        let mut out = Vec::new();
        for operand in all {
            let (mut at, mut options, mut is_block) = (None, Options::default(), false);
            options.colours.is_underlined = is_under;
            let mut shown = None;
            for p in &operand {
                match p {
                    Part::Word(w) if w == "ERASE" => shown = Some(None),
                    Part::Word(w) if w == "WITH" => {}
                    Part::Node(n) if matches!(n.name(), Some("identifier" | "literal")) => shown = Some(Some(n.clone())),
                    Part::Node(n) if n.is_node_named("modeIsBlockPhrase") => is_block = true,
                    Part::Node(n) if n.is_node_named("screenEntryPhrase") => self.option(&only(n)?, &mut options)?,
                    Part::Node(n) if at.is_none() => at = Some(self.corner(n)?),
                    _ => return unsupported(s),
                }
            }
            if options.time.is_some() {
                return error(s, "not supported: BEFORE TIME in DISPLAY, as the page has it only for ACCEPT");
            }
            if options.time_out.is_some() {
                return error(s, "not supported: TIME-OUT in DISPLAY, as only format 5 of ACCEPT has it (HRLHLHPDF801)");
            }
            // Items of the SCREEN SECTION have their own places, also with MS.
            let is_screen = matches!(&shown, Some(Some(n)) if self.screen_item(n)?.is_some());
            if at.is_some() && !is_screen {
                self.default_colours(&mut options, s)?;
            }
            let first = if is_screen { Corner::First } else { self.first_corner() };
            let at = at.unwrap_or(if out.is_empty() { first } else { Corner::Behind });
            let pieces = match shown {
                None => return unsupported(s),
                Some(None) => vec![piece(Spot::Offset(0), What::ClearToEnd, &options)],
                Some(Some(n)) if self.screen_item(&n)?.is_some() => {
                    if operand.len() > 1 && operand.iter().any(|p| matches!(p, Part::Node(n) if n.is_node_named("screenEntryPhrase"))) {
                        return error(s, "not supported: options for an item of the SCREEN SECTION in DISPLAY");
                    }
                    self.shown_screen(&n, s)?
                }
                // MS: a group is shown as one item (HRLHLHDMSO01U910).
                Some(Some(n)) => self.shown_pieces(&n, is_block || self.program.settings.ms, options)?,
            };
            out.push(Showing { at, pieces, levels: generic::Levels::of(&self.program.settings.rules.unspecified) });
        }
        self.add(Operation::DisplayOnScreen(out), s);
        Ok(true)
    }

    fn shown_pieces(&self, n: &Rc<Tree>, is_block: bool, options: Options) -> Result<Vec<Piece>> {
        let size = options.size.clone();
        let one = |what| Ok(vec![piece(Spot::Offset(0), what, &options)]);
        let is_all = |t: &[u8], b: u8| t == [b];
        match self.value(n)? {
            Value::Expression(_) => error(n, "not supported: DISPLAY of a function which gives a number"),
            Value::Address(_) => error(n, "not supported: an address on the screen"),
            Value::Operand(Operand::Item(place)) => {
                let mut out = Vec::new();
                let owner = self.owner(&place);
                if let Some(i) = place.item.filter(|_| place.part.is_none()).and_then(|i| owner.unpacked_in(i)) {
                    let name = owner.program.items[i].name.as_deref().unwrap_or("FILLER");
                    return error(n, format!(
                        "not supported: DISPLAY of {name} on the screen, as it is a COMP item with COMP\"UNPACKED\" and the elementary items shown there must be of USAGE DISPLAY (HRLHLHPDF80D)"
                    ));
                }
                let fields = self.fields_of(&place, n, is_block)?;
                if fields.len() > 1 && size.is_some() {
                    return error(n, "not supported: SIZE for a group");
                }
                for (i, (offset, place)) in fields.into_iter().enumerate() {
                    match &*place.kind {
                        Kind::Floating(_) => return error(n, format!("not supported: {} on the screen, as it is in floating point", place.name)),
                        // [MF] An external floating-point item on the screen: slice 2 (the page forbids USING and TO: COBCH1958).
                        Kind::ExternalFloat(_) => {
                            return error(n, format!("not yet: {} on the screen, as an external floating-point item is not yet handled (the page forbids USING and TO: COBCH1958, Visual COBOL 12.0 messages)", place.name));
                        }
                        Kind::Number(x) if x.digits > 18 => return error(n, format!("{} has more than 18 digits, which cannot be on the screen", place.name)),
                        _ => {}
                    }
                    let mut piece = piece(Spot::Offset(offset), What::Text { from: Operand::Item(place), size: size.clone() }, &options);
                    if i > 0 {
                        (piece.blank, piece.erase, piece.has_bell) = (None, None, false);
                    }
                    out.push(piece);
                }
                Ok(out)
            }
            Value::Operand(Operand::Figurative(f)) => match f {
                Figurative::Space if size.is_some() => error(n, unsettled(registry().decide("USC015", &self.program.settings.rules.unspecified), "not supported: SPACE with SIZE, as it is not known whether it clears the screen")),
                Figurative::Space => one(What::ClearToEnd),
                Figurative::LowValue => one(What::Nothing),
                Figurative::All(t) if is_all(&t, 1) => one(What::ClearToEndOfLine),
                Figurative::All(t) if is_all(&t, 2) => one(What::ClearAll),
                Figurative::All(t) if is_all(&t, 7) => {
                    let mut piece = piece(Spot::Offset(0), What::Nothing, &options);
                    piece.has_bell = true;
                    Ok(vec![piece])
                }
                f => one(What::Text { from: Operand::Figurative(f), size }),
            },
            // A literal in decimal digits as it is written. LENGTH OF and those in
            // other digits are shown as DISPLAY on the console shows them, and so is
            // a constant.
            Value::Operand(o @ Operand::Number(..)) => {
                let text = text_of(n);
                let is_decimal = text.starts_with(|c: char| c.is_ascii_digit() || "+-.,".contains(c));
                let from = match n.is_node_named("literal") {
                    true if is_decimal && self.length_of(n).is_none() => Operand::Text(text.into_bytes()),
                    true => self.shown_literal(n)?,
                    false => self.shown(o),
                };
                one(What::Text { from, size })
            }
            Value::Operand(from) => one(What::Text { from, size }),
        }
    }

    /// The items of a group, each with how many bytes it is from its start: those which
    /// have a name. What is between them is not changed.
    fn fields_of(&self, place: &Place, node: &Rc<Tree>, is_block: bool) -> Result<Vec<(usize, Place)>> {
        if self.is_any_length(place) {
            return error(node, format!("not supported: {}, ANY LENGTH, on the screen, which Cobaltite does not take yet: MOVE it to an item with a length and show that", place.name));
        }
        if place.size > MAX_SIZE {
            return error(node, format!("{} has more than {MAX_SIZE} bytes, which cannot be on the screen", place.name));
        }
        let owner = self.owner(place);
        let Some(item) = place.item.filter(|&i| place.part.is_none() && !is_block && owner.program.items[i].is_group()) else {
            return Ok(vec![(0, place.clone())]);
        };
        if !place.has_fixed_length() {
            return error(node, format!("not supported: {} on the screen, as it has an OCCURS DEPENDING ON", place.name));
        }
        let mut out = Vec::new();
        owner.fields_in(item, place, 0, node, &mut out)?;
        match out.is_empty() {
            true => error(node, format!("{} has no items with a name", place.name)),
            false => Ok(out),
        }
    }

    /// Whether an item of class DBCS or NCHAR is below a group.
    fn holds_dbcs(&self, group: ItemId) -> Result<bool> {
        let items = &self.program.items;
        for &c in &items[group].children {
            let found = if items[c].is_group() { self.holds_dbcs(c)? } else { matches!(self.kind_of(c)?, Kind::Dbcs(..)) };
            if found {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The item itself or the first elementary item below it which is a COMP item with COMP"UNPACKED" of Micro Focus.
    fn unpacked_in(&self, item: ItemId) -> Option<ItemId> {
        let items = &self.program.items;
        match items[item].is_group() {
            true => items[item].children.iter().find_map(|&c| self.unpacked_in(c)),
            false => (items[item].usage == cobaltite_semantics::Usage::Unpacked).then_some(item),
        }
    }

    fn fields_in(&self, group: ItemId, place: &Place, start: usize, node: &Rc<Tree>, out: &mut Vec<(usize, Place)>) -> Result<()> {
        let items = &self.program.items;
        let offset = self.layout(group, node)?.offset as usize;
        for &c in items[group].children.iter().filter(|&&c| items[c].redefines.is_none()) {
            let layout = self.layout(c, node)?;
            for i in 0..if items[c].occurs.is_some() { layout.occurrences as usize } else { 1 } {
                let start = start + layout.offset as usize - offset + i * layout.size as usize;
                if items[c].is_group() {
                    self.fields_in(c, place, start, node, out)?;
                } else if let Some(name) = &items[c].name {
                    out.push((start, Place {
                        name: name.clone(),
                        address: place.address + start,
                        size: layout.size as usize,
                        kind: Rc::new(self.kind_of(c)?),
                        item: Some(c),
                        ..place.clone()
                    }));
                }
            }
        }
        Ok(())
    }

    // -- places --------------------------------------------------------------

    fn corner(&self, n: &Rc<Tree>) -> Result<Corner> {
        match n.name().unwrap_or_default() {
            "dtAtPositioning" => self.packed(&only(n)?),
            "dtLineColPositioning" => {
                let of = |name: &str| n.child_named(name).map(|n| self.coordinate(&n)).transpose();
                self.both(of("dtLinePos")?, of("dtColPos")?, n)
            }
            "positionSpecification" => {
                let of = |name: &str| n.child_named(name).map(|n| self.coordinate(&n)).transpose();
                self.both(of("lin")?, of("col")?, n)
            }
            _ => unsupported(n),
        }
    }

    fn both(&self, line: Option<Expression>, column: Option<Expression>, n: &Rc<Tree>) -> Result<Corner> {
        match (line, column) {
            (Some(line), Some(column)) => Ok(Corner::Numbers(line, column)),
            (None, _) => error(n, unsettled(registry().decide("USC016", &self.program.settings.rules.unspecified), "not supported: a position without a line, as it is not known which one it is then")),
            (_, None) => error(n, unsettled(registry().decide("USC017", &self.program.settings.rules.unspecified), "not supported: a position without a column, as it is not known which one it is then")),
        }
    }

    /// Four or six digits, the first half of which is the line.
    fn packed(&self, n: &Rc<Tree>) -> Result<Corner> {
        let wrong = || error(n, "a position has to have 4 or 6 digits, the first half of which is the line");
        match self.operand(n)? {
            Operand::Number(d, digits @ (4 | 6)) if d.scale == 0 => {
                let half = 10i128.pow(digits / 2);
                Ok(Corner::Numbers(number(d.value / half), number(d.value % half)))
            }
            Operand::Item(p) => {
                let digits = match &*p.kind {
                    Kind::Number(x) if x.scale == 0 && !x.signed => x.digits as usize,
                    Kind::Text => p.size,
                    _ => 0,
                };
                if matches!(digits, 4 | 6) && !p.varies() && p.part.is_none() { Ok(Corner::Packed(p)) } else { wrong() }
            }
            _ => wrong(),
        }
    }

    /// A number or an item, and maybe one more which is added.
    fn coordinate(&self, n: &Rc<Tree>) -> Result<Expression> {
        let (mut out, mut sign): (Option<Expression>, _) = (None, None);
        for p in parts(n) {
            match p {
                // MS: the special registers in a position specification (HRLHLHDMSO01U908).
                Part::Word(w) if matches!(w.as_str(), "LIN" | "COL") && out.is_none() && n.is_node_named(&w.to_lowercase()) && self.lin_col.is_some() => {
                    let (lin, col) = self.lin_col.clone().expect("it is there");
                    out = Some(Expression::Item(if w == "LIN" { lin } else { col }));
                }
                Part::Word(w) if matches!(w.as_str(), "AT" | "LINE" | "COL" | "COLUMN" | "POSITION" | "POS" | "NUMBER" | "IS") && out.is_none() => {}
                Part::Word(w) if matches!(w.as_str(), "+" | "-") && out.is_some() && sign.is_none() => {
                    sign = Some(if w == "+" { Operator::Add } else { Operator::Subtract });
                }
                Part::Node(x) => {
                    let value = self.raw(&x)?;
                    out = Some(match (out, sign.take()) {
                        (None, None) => value,
                        (Some(before), Some(operator)) => {
                            let mut e = binary(operator, before, value);
                            shape(&mut e, 0, most_digits(&self.rules));
                            e
                        }
                        _ => return unsupported(n),
                    });
                }
                _ => return unsupported(n),
            }
        }
        out.map_or_else(|| unsupported(n), Ok)
    }

    // -- options -------------------------------------------------------------

    /// One of the phrases after WITH, or a clause of the SCREEN SECTION.
    fn option(&self, n: &Rc<Tree>, o: &mut Options) -> Result<()> {
        let text = upper(n);
        match n.name().unwrap_or_default() {
            "autoPhrase" | "autoClause" => o.field.skips = true,
            "beepPhrase" | "bellClause" if !text.starts_with("NO") => o.has_bell = true,
            "blinkPhrase" | "blinkClause" => o.colours.blinks = true,
            "reversePhrase" | "reverseVideoClause" => o.colours.is_reverse = true,
            "underlineClause" => o.colours.is_underlined = true,
            "linePhrase" if text == "UNDERLINE" => o.colours.is_underlined = true,
            "highPhrase" => o.colours.is_bright = Some(true),
            "lowPhrase" => o.colours.is_bright = Some(false),
            "highlightClause" => o.colours.is_bright = Some(text == "HIGHLIGHT"),
            "securePhrase" | "secureClause" => o.field.is_secure = true,
            "requiredPhrase" | "requiredClause" => o.field.is_required = true,
            "fullPhrase" | "fullClause" => {
                o.field.has_to_be_full = true;
                // MS: LENGTH-CHECK is EMPTY-CHECK as well (HRLHLHDMSO01U909).
                o.field.is_required |= text == "LENGTH-CHECK" && self.program.settings.ms;
            }
            "capitalizationPhrase" => o.field.is_upper = Some(text == "UPPER"),
            "fillPhrase" if text == "ZERO-FILL" => o.field.fills_with_zeros = true,
            // Those are only for numbers in the free format.
            "fillPhrase" | "trailingSignPhrase" | "justificationPhrase" => {}
            // What is in the item is always shown first, but with MS, see `accept_on_screen`.
            "updatePhrase" if text == "UPDATE" => o.field.updates = true,
            "promptPhrase" => {
                o.field.has_prompt = true;
                match &nodes(n)[..] {
                    // The character is not known, so it is shown as a space.
                    [] => {}
                    [c] => match self.operand(c)? {
                        Operand::Text(t) if t.len() == 1 => o.field.prompt = Some(t[0]),
                        Operand::Figurative(f) => o.field.prompt = figurative_bytes(&f, 1).first().copied(),
                        _ => return unsupported(n),
                    },
                    _ => return unsupported(n),
                }
            }
            "foregroundPhrase" | "foregroundColorClause" => o.colours.foreground = Some(self.colour(n)?),
            "backgroundPhrase" | "backgroundColorClause" => o.colours.background = Some(self.colour(n)?),
            // With OLDBLANKLINE of Micro Focus BLANK LINE is as ERASE EOL (HRCDRHCDIR4O).
            "blankPhrase" | "blankClause" if text == "BLANK LINE" && self.program.settings_at(n).old_blank_line => o.erase = Some(Erase::Line),
            "blankPhrase" | "blankClause" => {
                o.blank = Some(match text.as_str() {
                    "BLANK SCREEN" => Blank::Screen,
                    "BLANK LINE" => Blank::Line,
                    _ => return unsupported(n),
                });
            }
            "erasePhrase" | "eraseClause" => {
                o.erase = Some(match text.as_str() {
                    "ERASE EOL" => Erase::Line,
                    "ERASE EOS" => Erase::Screen,
                    _ => return unsupported(n),
                });
            }
            "controlClause" => match self.operand(&only(n)?)? {
                Operand::Item(p) if matches!(&*p.kind, Kind::Text | Kind::RightText) => o.control = Some(p),
                _ => return error(n, "the item of CONTROL has to be one of characters"),
            },
            "timePhrase" => {
                o.has_two_times |= o.time_out.is_some();
                o.time = Some(self.raw(&only(n)?)?);
            }
            "timeoutPhrase" => {
                o.has_two_times |= o.time.is_some() || o.time_out.is_some();
                o.time_out = Some(self.time_out(n)?);
            }
            "sizePhrase" => {
                o.size = match self.raw(&only(n)?)? {
                    Expression::Number(n) if n.is_zero() => None,
                    e => Some(e),
                }
            }
            _ => return unsupported(n),
        }
        Ok(())
    }

    /// "identifier-8 or integer-7" of TIME-OUT (HRLHLHPDF801): an integer, with a sign or not.
    fn time_out(&self, n: &Rc<Tree>) -> Result<Expression> {
        let what = only(n)?;
        let is_integer = match self.value(&what)? {
            Value::Operand(Operand::Item(p)) => matches!(&*p.kind, Kind::Number(k) if k.scale <= 0),
            Value::Operand(Operand::Number(d, ..)) => d.scale <= 0,
            _ => false,
        };
        if !is_integer {
            return error(&what, "TIME-OUT has to be an integer: a literal, or an item without places after the decimal point (HRLHLHPDF801)");
        }
        self.raw(&what)
    }

    /// DISPLAY-AT of Micro Focus (GUID-3EEF8A6D), for DISPLAY and ACCEPT with AT which tell no colour. With one of them
    /// it is refused, as the page does not tell whether the other one is taken from it then.
    fn default_colours(&self, o: &mut Options, s: &Rc<Tree>) -> Result<()> {
        let Some((fore, back)) = self.program.settings.display_at else { return Ok(()) };
        let colour = |c: u8| Some(Expression::Number(Decimal::new(c.into(), 0)));
        match (&o.colours.foreground, &o.colours.background) {
            (None, None) => (o.colours.foreground, o.colours.background) = (colour(fore), colour(back)),
            (Some(_), Some(_)) => {}
            _ => return error(s, unsettled(registry().decide("USC018", &self.program.settings.rules.unspecified), "not supported: only one of FOREGROUND-COLOR and BACKGROUND-COLOR with DISPLAY-AT, as its page does not tell whether the other one is taken from it then")),
        }
        Ok(())
    }

    fn colour(&self, n: &Rc<Tree>) -> Result<Expression> {
        refuse_short_colour(n)?;
        let what = only(n)?;
        match self.raw(&what)? {
            Expression::Number(n) if n.scale != 0 || !(0..=15).contains(&n.value) => error(&what, "a colour has to be from 0 to 15"),
            e @ (Expression::Number(_) | Expression::Item(_)) => Ok(e),
            _ => unsupported(n),
        }
    }

    // -- ACCEPT --------------------------------------------------------------

    /// Whether the statement is for the screen. If so it is done.
    pub fn accept_on_screen(&mut self, phrase: &Rc<Tree>, s: &Rc<Tree>, context: Context) -> Result<bool> {
        if self.rules.screens == Screens::GnuCobol {
            return self.accept_for_gnucobol(phrase, s, context);
        }
        if self.rules.screens != Screens::MicroFocus || !phrase.is_node_named("acceptScreenFormat") || !self.is_for_screen(phrase, false)? {
            return Ok(false);
        }
        let (mut at, mut options, mut is_block, mut target) = (None, Options::default(), false, None);
        for p in parts(phrase) {
            match p {
                Part::Word(w) if matches!(w.as_str(), "WITH" | "FROM" | "CRT") => {}
                Part::Node(n) => match n.name().unwrap_or_default() {
                    "identifier" => target = Some(n),
                    "modeIsBlockPhrase" => is_block = true,
                    "screenEntryPhrase" => self.option(&only(&n)?, &mut options)?,
                    "onException" | "notOnException" | "onEscape" | "notOnEscape" => {}
                    _ if at.is_none() => at = Some(self.corner(&n)?),
                    _ => return unsupported(s),
                },
                _ => return unsupported(s),
            }
        }
        let Some(target) = target else { return unsupported(s) };
        if options.size.is_some() {
            return error(s, "not supported: ACCEPT with SIZE");
        }
        if options.has_two_times {
            return error(s, unsettled(registry().decide("USC048", &self.program.settings.rules.unspecified), "not supported: two phrases which give a time in one ACCEPT, as the page does not tell which one counts"));
        }
        if options.time.is_some() {
            let ends = ["onException", "notOnException", "onEscape", "notOnEscape"];
            if ends.iter().any(|e| phrase.has_child(e)) {
                return error(s, unsettled(registry().decide("USC019", &self.program.settings.rules.unspecified), "not supported: BEFORE TIME with ON EXCEPTION, as the page does not tell whether the end by the time is an exception"));
            }
            if self.special_item("crtStatusIs", &[3])?.is_some() {
                return error(s, unsettled(registry().decide("USC020", &self.program.settings.rules.unspecified), "not supported: BEFORE TIME with CRT STATUS, as the page does not tell what the status is when the time is over"));
            }
        }
        // It does nothing for ACCEPT.
        options.blank = None;
        let is_screen = self.screen_item(&target)?.is_some();
        if at.is_some() && !is_screen {
            self.default_colours(&mut options, s)?;
        }
        let first = if is_screen { Corner::First } else { self.first_corner() };
        let pieces = match is_screen {
            true if has_options(phrase) => return error(s, "not supported: options for an item of the SCREEN SECTION in ACCEPT"),
            true => {
                self.refresh(&target, s)?;
                self.typed_screen(&target, s)?
            }
            false => {
                let place = self.changed(&target)?;
                // MS: a group is typed as one item (HRLHLHDMSO01U909).
                let is_block = is_block || !place.has_fixed_length() || self.program.settings.ms;
                // NCHAR: ACCEPT on the screen turns the characters of one byte typed into an item of class NCHAR into
                // the double-byte characters which match them (HRLHLHEDBC0V formats 4 and 5), whose table no manual
                // has; a group typed as one field would hold them unconverted.
                if self.program.settings.nchar && is_block {
                    let owner = self.owner(&place);
                    if let Some(i) = place.item.filter(|&i| owner.program.items[i].is_group()) {
                        if owner.holds_dbcs(i)? {
                            let text = format!(
                                "not supported: ACCEPT of {} as one field with NCHAR, as it holds items of class NCHAR, into which \
                                 characters of one byte are turned into the double-byte characters which match them, and no manual has \
                                 that table (HRLHLHEDBC0V)",
                                place.name
                            );
                            return error(&target, unsettled(registry().decide("USC022", &self.program.settings.rules.unspecified), &text));
                        }
                    }
                }
                let fields = self.fields_of(&place, &target, is_block)?;
                // The next one follows by itself, but only AUTO ends the statement.
                let (last, mut out) = (fields.len() - 1, Vec::new());
                for (i, (offset, place)) in fields.into_iter().enumerate() {
                    let mut own = options.clone();
                    own.field.skips |= i < last;
                    own.has_bell &= i == 0;
                    // MS: "PROMPT" is on for each ACCEPT (HRLHLHDMSO01U909).
                    own.field.has_prompt |= self.program.settings.ms;
                    // MS: without UPDATE the field is shown as spaces first (HRLHLHDMSO01U909). What
                    // a number then gets is not told.
                    if self.program.settings.ms && !own.field.updates {
                        if !matches!(&*place.kind, Kind::Text | Kind::RightText) {
                            return error(&target, unsettled(registry().decide("USC021", &self.program.settings.rules.unspecified), &format!("not supported: ACCEPT of {} without UPDATE with MS, as it is not told what a field which is not one of characters gets then", place.name)));
                        }
                        own.field.starts_empty = true;
                    }
                    self.can_type(&place, &target)?;
                    let field = Input { place, to: Vec::new(), options: own.field };
                    out.push(piece(Spot::Offset(offset), What::Field(Box::new(field)), &own));
                }
                out
            }
        };
        let form = Form {
            fields: Showing { at: at.unwrap_or(first), pieces, levels: generic::Levels::of(&self.program.settings.rules.unspecified) },
            status: self.special_item("crtStatusIs", &[3])?,
            cursor: self.special_item("cursorIs", &[4, 6])?,
            comma_is_point: self.program.pictures.decimal_point_is_comma,
            timeout: options.time_out.clone().or_else(|| options.time.clone()),
            is_time_out: options.time_out.is_some(),
        };
        self.add(Operation::AcceptOnScreen(Box::new(form)), s);
        let failed = if phrase.has_child("onEscape") { "onEscape" } else { "onException" };
        let succeeded = if phrase.has_child("notOnEscape") { "notOnEscape" } else { "notOnException" };
        self.exceptions(phrase, failed, succeeded, s, context);
        Ok(true)
    }

    /// Where the first operand is without a place: the upper left corner, and with MS where the
    /// cursor is (HRLHLHDMSO01U909, U910).
    fn first_corner(&self) -> Corner {
        if self.program.settings.ms { Corner::Cursor } else { Corner::First }
    }

    /// ACCEPTREFRESH: before ACCEPT of an item of the SCREEN SECTION, the items in it with USING
    /// get the value of their item, and those with TO alone are emptied (HRCDRHCDIR10). Those
    /// with FROM and TO, which the page does not name, are refused.
    fn refresh(&mut self, node: &Rc<Tree>, s: &Rc<Tree>) -> Result<()> {
        if !self.program.settings.accept_refresh {
            return Ok(());
        }
        let (_, typed) = self.record_of_screen(node)?;
        let mut moves = Vec::new();
        for e in &self.screens[typed] {
            let Content::Work { place, from, to } = &e.content else { continue };
            let from = match (from, to) {
                (Some(f), Some(t)) if Rc::ptr_eq(f, t) => self.operand(f)?,
                (None, Some(_)) => Operand::Figurative(zero_or_space(&place.kind).clone()),
                (Some(_), Some(_)) => {
                    return error(&e.node, "not supported: ACCEPTREFRESH for an item of the screen with FROM and TO, which its page does not name");
                }
                _ => continue,
            };
            check_move(&from, &place.name, &place.kind, &e.node)?;
            moves.push((from, place.clone(), e.node.clone()));
        }
        self.move_to_screen(moves, s)
    }

    /// The items of the screen get what FROM and USING have, by the rules of MOVE (HRLHLHPDF50C). With DE-EDIT"1" that is what a
    /// MOVE of an edited item does then (HRCDRHCDIR2K).
    fn move_to_screen(&mut self, moves: Vec<(Operand, Place, Rc<Tree>)>, s: &Rc<Tree>) -> Result<()> {
        for (from, place, node) in moves {
            match &from {
                Operand::Item(p) if self.ignores_picture_of(p, s) => self.move_to(from, vec![(place, node)], s)?,
                _ => self.add(Operation::Move { from, to: vec![place] }, s),
            }
        }
        Ok(())
    }

    fn can_type(&self, place: &Place, node: &Rc<Tree>) -> Result<()> {
        // NCHAR: ACCEPT formats 4 and 5 turn the characters of one byte typed into an item of class NCHAR into "their
        // double-byte equivalent" (HRLHLHEDBC0V), whose table no manual of any edition has (docs/evidence/README.md).
        if matches!(&*place.kind, Kind::Dbcs(Some(_), _, Some(_))) {
            let text = format!(
                "not supported: ACCEPT for {} on the screen, which is of class NCHAR: characters of one byte typed into it are converted \
                 into \"their double-byte equivalent\" (HRLHLHEDBC0V), and no manual has that table",
                place.name
            );
            return error(node, unsettled(registry().decide("USC022", &self.program.settings.rules.unspecified), &text));
        }
        let is_number = matches!(&*place.kind, Kind::Number(_)) || matches!(&*place.kind, Kind::Edited(e) if e.is_numeric);
        match can_edit(&place.kind) && !(is_number && place.size > MAX_FIXED) && !matches!(&*place.kind, Kind::Number(n) if n.digits > 18) {
            true => Ok(()),
            false => error(node, format!("not supported: ACCEPT for {} on the screen, as it is a number which is not in characters, or is too long", place.name)),
        }
    }

    /// An item which SPECIAL-NAMES has for the screen.
    fn special_item(&self, clause: &str, sizes: &[usize]) -> Result<Option<Place>> {
        for (up, l) in self.outwards().enumerate() {
            let mut all = Vec::new();
            all_below(&l.program.node, clause, &mut all);
            let Some(clause) = all.first() else { continue };
            let place = l.place(&only(clause)?, Length::Sent)?;
            if !sizes.contains(&place.size) {
                let sizes: Vec<_> = sizes.iter().map(|n| n.to_string()).collect();
                return error(clause, format!("{} has to have {} bytes", place.name, sizes.join(" or ")));
            }
            return Ok(Some(self.seen(place, up)));
        }
        Ok(None)
    }

    /// CALL X"AF" and the like, if it is known what they do.
    pub fn call_for_screen(&mut self, number: &[u8], arguments: &[Argument], s: &Rc<Tree>) -> Result<bool> {
        match (number, arguments) {
            ([0xAF], [function, group]) if self.rules.screens == Screens::MicroFocus => {
                if function.place.size != 1 || group.place.size < 4 {
                    return error(s, "X\"AF\" needs a byte with the function, and a group of 4 bytes");
                }
                let call = ScreenCall::Keys { function: function.place.clone(), group: group.place.clone() };
                self.add(Operation::CallForScreen(call), s);
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    // -- the window syntax of ACUCOBOL-GT --------------------------------------

    /// DISPLAY WINDOW of the window syntax of ACUCOBOL-GT, with PREPROCESS"window1"
    /// (BKUIUIWNSYS003F003 of Visual COBOL 11.0, uiwnsy of Server Express 4.0 SP2). If the
    /// statement is one, it is done.
    pub fn display_window(&mut self, s: &Rc<Tree>) -> Result<bool> {
        let Some(n) = s.child_named("displayWindow") else { return Ok(false) };
        if self.rules.screens != Screens::MicroFocus {
            return unsupported(s);
        }
        // The label `kind` has all of the statement after DISPLAY.
        let n = n.child_named("kind").unwrap_or(n);
        let kind = parts(&n).into_iter().find_map(|p| if let Part::Word(w) = p { Some(w) } else { None }).unwrap_or_default();
        if kind != "WINDOW" {
            return error(s, unsettled(registry().decide("USC023", &self.program.settings.rules.unspecified), &format!("not supported: DISPLAY {kind}, as the pages do not tell which characters draw its lines, but \"the best mode available\"")));
        }
        let mut window = generic::Window {
            line: None,
            column: None,
            columns: None,
            lines: None,
            erases: false,
            is_reversed: false,
            foreground: None,
            background: None,
            colour: None,
            is_bright: None,
            area: None,
            levels: generic::Levels::of(&self.program.settings.rules.unspecified),
        };
        let mut seen: Vec<String> = Vec::new();
        let mut phrases = nodes(&n);
        while let Some(p) = phrases.pop() {
            let name = p.name().unwrap_or_default();
            if matches!(name, "windowPlace" | "windowSize" | "windowColour") {
                phrases.extend(nodes(&p));
                continue;
            }
            // "This keyword has already been used" is one of the errors of the preprocessor (uiwnsy).
            let what = if name == "windowReverse" { "REVERSED" } else { name };
            if seen.iter().any(|s| s == what) {
                return error(&p, format!("{} is there twice", upper(&p)));
            }
            seen.push(what.to_string());
            let value = || self.raw(&only(&p)?);
            match name {
                "windowLine" => window.line = Some(value()?),
                "windowColumn" => window.column = Some(value()?),
                "windowWidth" => window.columns = Some(value()?),
                "windowHeight" => window.lines = Some(value()?),
                "windowErase" => window.erases = true,
                "windowReverse" => window.is_reversed = true,
                // The colours become those of the window, which its ACCEPT and DISPLAY take where they give none, and
                // so does the intensity (ACUCOBOL-GT 8.1.3, pp. 6-148, 6-149).
                "windowLight" => window.is_bright = Some(upper(&p).starts_with("HIGH")),
                "windowForeground" => window.foreground = Some(self.window_colour(&p)?),
                "windowBackground" => window.background = Some(self.window_colour(&p)?),
                "windowColorNumber" => {
                    let what = only(&p)?;
                    let e = self.raw(&what)?;
                    if let Expression::Number(n) = &e {
                        let value = u64::try_from(n.value).ok().filter(|_| n.scale == 0);
                        match value.map(|v| generic::window_colour(v, &self.program.settings.rules.unspecified)) {
                            None => return error(&what, "the value of WITH COLOR has to be a whole number, not negative"),
                            Some(Err(generic::ControlProblem::Wrong(why))) => return error(&what, why),
                            Some(Err(generic::ControlProblem::Unsupported(why))) => return error(&what, format!("not supported: {why}")),
                            Some(Ok(_)) => {}
                        }
                    }
                    window.colour = Some(e);
                }
                // It only shows the title in the box of BOXED; NO SCROLL and NO WRAP are documentary.
                "windowTitle" | "windowScroll" | "windowWrap" => {}
                "windowPopUp" => {
                    let place = self.changed(&only(&p)?)?;
                    // "an elementary data item described by a PIC X(10) clause"
                    if place.size != 10 || !matches!(&*place.kind, Kind::Text) || place.varies() {
                        return error(&p, format!("{} of POP-UP AREA has to be an item of PIC X(10)", place.name));
                    }
                    window.area = Some(place);
                }
                "windowBoxed" | "windowShadow" => {
                    return error(&p, unsettled(registry().decide("USC024", &self.program.settings.rules.unspecified), &format!("not supported: {} in DISPLAY WINDOW, as the pages do not tell which characters draw it", upper(&p))));
                }
                // Every phrase of displayWindow in the grammar is above (USC025 is retired for that).
                _ => return unsupported(&p),
            }
        }
        self.add(Operation::CallForScreen(ScreenCall::Window(Box::new(window))), s);
        Ok(true)
    }

    /// FOREGROUND-COLOR or BACKGROUND-COLOR of DISPLAY WINDOW: "a value in the range 0 through 7"
    /// (BKUIUIWNSYS003F003).
    fn window_colour(&self, p: &Rc<Tree>) -> Result<Expression> {
        let what = only(p)?;
        match self.raw(&what)? {
            Expression::Number(n) if n.scale != 0 || !(0..=7).contains(&n.value) => error(&what, "a colour of DISPLAY WINDOW has to be from 0 to 7"),
            e @ (Expression::Number(_) | Expression::Item(_)) => Ok(e),
            _ => unsupported(p),
        }
    }

    /// CLOSE WINDOW of the window syntax (BKUIUIWNSYS003F002). If the statement is one, it is done.
    pub fn close_window(&mut self, s: &Rc<Tree>) -> Result<bool> {
        let Some(n) = s.child_named("closeWindow") else { return Ok(false) };
        if self.rules.screens != Screens::MicroFocus {
            return unsupported(s);
        }
        let area = self.place(&only(&n)?, Length::Sent)?;
        if area.size != 10 || !matches!(&*area.kind, Kind::Text) || area.varies() {
            return error(&n, format!("{} of CLOSE WINDOW has to be an item of PIC X(10)", area.name));
        }
        self.add(Operation::CallForScreen(ScreenCall::CloseWindow { area, levels: generic::Levels::of(&self.program.settings.rules.unspecified) }), s);
        Ok(true)
    }

    // -- SCREEN SECTION ------------------------------------------------------

    /// Reads the entries, and gives what their work areas have at first.
    pub fn describe_screens(&mut self) -> Vec<(usize, Vec<u8>)> {
        let Some(section) = below(&self.program.node, "screenSection").filter(|_| !matches!(self.rules.screens, Screens::None | Screens::ConsoleIsCrt)) else { return Vec::new() };
        let mut values = Vec::new();
        // The groups around an entry, with their clauses.
        let mut groups: Vec<(u32, Handed)> = Vec::new();
        let all: Vec<Rc<Tree>> = nodes(&section).into_iter().filter(|n| n.is_node_named("screenDescriptionEntry")).collect();
        for (i, node) in all.iter().enumerate() {
            let level = level_of(node);
            groups.retain(|g| g.0 < level);
            let outer = groups.last().map(|g| g.1.clone()).unwrap_or_default();
            let is_group = all.get(i + 1).is_some_and(|n| level_of(n) > level);
            match self.describe_entry(node, level, outer, is_group) {
                Ok((entry, handed)) => {
                    if let Content::Work { place, .. } = &entry.content {
                        let f = zero_or_space(&place.kind);
                        let mut bytes = vec![b' '; place.size];
                        // It always fits.
                        let _ = cobaltite_runtime::move_to(&place.kind, &mut bytes, cobaltite_runtime::Source::Figurative(f));
                        values.push((place.address, bytes));
                    }
                    groups.push((level, handed));
                    self.screens.push(entry);
                }
                Err(e) => {
                    groups.push((level, Handed::default()));
                    self.fail(e);
                }
            }
        }
        values
    }

    fn describe_entry(&mut self, node: &Rc<Tree>, level: u32, outer: Handed, is_group: bool) -> Result<(Entry, Handed)> {
        let name = node.child_named("screenName");
        let other = name.and_then(|n| self.program.others.iter().position(|o| Rc::ptr_eq(&o.name_node, &n)));
        let mut options = outer.options.to_vec();
        options.retain(|o| is_inherited(o.name().unwrap_or_default()));
        let (mut line, mut column, mut picture, mut text) = (None, None, None, None);
        let (mut from, mut to, mut own_size) = (None, None, None);
        let (mut own_blank, mut own_justified, mut sign) = (None, false, SignPlace::Last);
        let is_gnucobol = self.rules.screens == Screens::GnuCobol;
        let is_by_pages = self.is_by_pages();
        for n in nodes(node) {
            // Some have two names in the grammar.
            let n = if n.is_node_named("screenEntryPhrase") { only(&n)? } else { n };
            if is_group && is_by_pages {
                self.only_for_items(&n, node)?;
            }
            match n.name().unwrap_or_default() {
                "levelNumber" | "screenName" => {}
                // USC052 leaves it out.
                "signClause" if is_group && is_by_pages => {}
                "lineClause" => line = Some(n),
                "columnClause" => column = Some(n),
                "pictureClause" => picture = Some(n),
                "screenFromClause" => from = Some(only(&n)?),
                "screenToClause" => to = Some(only(&n)?),
                "screenUsingClause" => (from, to) = (Some(only(&n)?), Some(only(&n)?)),
                "screenValueClause" => text = Some(only(&n)?),
                "literal" => text = Some(n),
                "blankWhenZeroClause" | "blankWhenZero" => own_blank = Some(n),
                "justifiedClause" | "justified" => own_justified = true,
                "usageClause" if upper(&n).ends_with("DISPLAY") => {}
                "signClause" => {
                    let words = upper(&n);
                    sign = match (words.contains("LEADING"), words.contains("SEPARATE")) {
                        (true, true) => SignPlace::Leading,
                        (false, true) => SignPlace::Trailing,
                        (true, false) if is_gnucobol => SignPlace::First,
                        (false, false) if is_gnucobol => SignPlace::Last,
                        _ => return unsupported(&n),
                    };
                }
                "sizePhrase" => own_size = Some(n),
                "controlClause" if is_gnucobol => return unsupported(&n),
                "controlClause" if options.iter().any(|o| o.is_node_named("controlClause")) => {
                    return error(&n, "CONTROL cannot be in an item of a group which has it");
                }
                "occursClause" | "globalClause" | "controlPhrase" | "timeoutPhrase" => return unsupported(&n),
                _ => {
                    // To find what is not supported here, and not at each statement.
                    match is_gnucobol {
                        true => self.screen_option_for_gnucobol(&n, &mut Options::default())?,
                        false => self.option(&n, &mut Options::default())?,
                    }
                    // "The clause which appears at the lowest level within the hierarchy is the one which takes effect"
                    // (HRLHLHPDF501): one without a character does not keep the character of a group around it.
                    if is_by_pages && n.is_node_named("promptPhrase") {
                        options.retain(|o| !o.is_node_named("promptPhrase") || !outer.options.iter().any(|x| Rc::ptr_eq(x, o)));
                    }
                    options.push(n);
                }
            }
        }
        if let Some(n) = own_size {
            return error(&n, "not supported: SIZE in the SCREEN SECTION");
        }
        let has_content = picture.is_some() || text.is_some() || from.is_some() || to.is_some();
        let (size, content) = match (picture, text) {
            _ if is_group && has_content => return error(node, "a group on the screen cannot have a PICTURE, or anything which is shown"),
            (None, None) if is_gnucobol && (from.is_some() || to.is_some()) => {
                let item = from.clone().or_else(|| to.clone()).expect("is there");
                self.like_item_for_gnucobol(node, &item, from, to, own_blank.is_some())?
            }
            (None, None) if from.is_some() || to.is_some() => return error(node, "an item of the screen with FROM, TO or USING needs a PICTURE"),
            (None, None) => (0, Content::Nothing),
            (None, Some(n)) => match self.operand(&n)? {
                Operand::Text(t) => (t.len(), Content::Text(Operand::Text(t))),
                Operand::Number(..) => {
                    let t = text_of(&n).into_bytes();
                    (t.len(), Content::Text(Operand::Text(t)))
                }
                Operand::Figurative(f) if !matches!(f, Figurative::All(_)) => (1, Content::Text(Operand::Text(figurative_bytes(&f, 1)))),
                _ => return unsupported(&n),
            },
            (Some(_), Some(n)) if is_gnucobol => self.value_with_picture_for_gnucobol(node, &n)?,
            (Some(_), Some(n)) => return error(&n, "not supported: VALUE for an item of the screen with a PICTURE"),
            (Some(clause), None) => {
                let picture = self.picture(node)?.expect("it has the clause");
                let has_sign = matches!(sign, SignPlace::Leading | SignPlace::Trailing);
                if picture.category == Category::Numeric && picture.signed && !has_sign && !is_gnucobol {
                    return error(&clause, "not supported: a number with a sign on the screen, unless the sign is SEPARATE");
                }
                let blank_when_zero = own_blank.is_some() || outer.blank_when_zero.as_ref().is_some_and(|c| self.program.takes_blank_when_zero_of_group(&picture, c));
                // JUSTIFIED is "applied according to the normal rules for MOVE" (HRLHLHPDF50G): `kind_by_picture` leaves it out for
                // numbers and edited items (HRLHLHPDF40B).
                let kind = self.kind_by_picture(&picture, Repr::Zoned(sign), blank_when_zero, own_justified || outer.is_justified);
                let kind = Rc::new(kind.or_else(|what| error(&clause, format!("not supported: an item of the screen which {what}")))?);
                if matches!(&*kind, Kind::ExternalFloat(_)) {
                    let name = node.child_named("screenName").map_or("(screen)".into(), |n| upper(&n));
                    return error(&clause, format!("not yet: {name} on the screen, as an external floating-point item is not yet handled (the page forbids USING and TO: COBCH1958, Visual COBOL 12.0 messages)"));
                }
                let size = picture.positions as usize + (picture.category == Category::Numeric && picture.signed && has_sign) as usize;
                let name = node.child_named("screenName").map_or("(screen)".into(), |n| upper(&n));
                let place = Place { kind, ..self.temporary(&name, size, crate::lower::Lifetime::Statement) };
                (size, Content::Work { place, from, to })
            }
        };
        let options = Rc::new(options);
        let handed = match is_by_pages {
            false => Handed { options: options.clone(), ..Handed::default() },
            true => Handed { options: options.clone(), blank_when_zero: own_blank.or(outer.blank_when_zero), is_justified: own_justified || outer.is_justified },
        };
        Ok((Entry { other, level, node: node.clone(), line, column, options, size, content }, handed))
    }

    /// Whether the clauses of a group count by the pages of Micro Focus: a source of Micro Focus with its screens. A source of another
    /// dialect with the rules of Micro Focus (`--dialect ACU --rules MF`) is none of its programs.
    fn is_by_pages(&self) -> bool {
        self.rules.screens == Screens::MicroFocus && self.program.settings.rules.source_is_of_micro_focus()
    }

    /// [MF] The clauses which their pages allow only for elementary items, at a group, whose clauses count for its items by the page
    /// of the entries (HRLHLHPDF501): the points USC051 and USC052. SIZE is refused in every entry.
    fn only_for_items(&self, clause: &Rc<Tree>, group: &Rc<Tree>) -> Result<()> {
        let text = upper(clause);
        // With the place of the item, as BLANK LINE and ERASE begin there.
        let first = "write it at the first elementary item in the group, with its LINE and COLUMN";
        let (page, remedy) = match clause.name().unwrap_or_default() {
            "beepPhrase" | "bellClause" => ("HRLHLHPDF504", first),
            "blankPhrase" | "blankClause" if text == "BLANK LINE" => ("HRLHLHPDF505", first),
            "erasePhrase" | "eraseClause" => ("HRLHLHPDF50A", first),
            "signClause" => ("HRLHLHPDF50R", "write SIGN LEADING SEPARATE or SIGN TRAILING SEPARATE at each elementary item in the group with S in its picture"),
            _ => return Ok(()),
        };
        let name = group.child_named("screenName").map_or("FILLER".into(), |n| upper(&n));
        let place = format!("not supported: {text} at the screen group {name}, as it is allowed only with elementary items ({page}): {remedy}");
        let decided = if clause.is_node_named("signClause") { self.decide("USC052", &place) } else { self.decide("USC051", &place) };
        decided.map(|_| ()).or_else(|text| error(clause, text))
    }

    /// What clears the screen for an entry of a record, by the pages of Micro Focus.
    fn clearing_of(&self, record: &Range<usize>, i: usize) -> Clearing {
        if !self.is_by_pages() {
            return Clearing::InTurn;
        }
        if self.screens.get(i + 1).is_some_and(|e| i + 1 < record.end && e.level > self.screens[i].level) {
            return Clearing::ByItems;
        }
        let own = |i: usize| nodes(&self.screens[i].node).into_iter().map(|n| if n.is_node_named("screenEntryPhrase") { only(&n).unwrap_or(n) } else { n });
        let nearest = |names: &[&str]| {
            let clause = |i: usize| own(i).find(|n| names.contains(&n.name().unwrap_or_default()));
            std::iter::once(i).chain(self.groups_around(record, i)).find_map(|i| Some((i, clause(i)?)))
        };
        // BLANK LINE is the other form of the same clause (HRLHLHPDF501), so it takes away that of a group.
        let blank = nearest(&["blankPhrase", "blankClause"]).filter(|(_, n)| upper(n) == "BLANK SCREEN");
        let place = |i: usize| i - record.start;
        Clearing::First { blank: blank.map(|(i, _)| place(i)), control: nearest(&["controlClause"]).map(|(i, _)| place(i)) }
    }

    /// The entries of the record in which a screen item is, and which of them it is.
    fn record_of_screen(&self, node: &Rc<Tree>) -> Result<(Range<usize>, Range<usize>)> {
        let Some((_, up, other)) = self.screen_item(node)? else { return unsupported(node) };
        if up > 0 {
            return error(node, "not supported: a screen of a program around this one");
        }
        // Otherwise there is an error for it already.
        let Some(i) = self.screens.iter().position(|e| e.other == Some(other)) else {
            return error(node, format!("the screen item {} is not supported", text_of(node)));
        };
        let end_of = |i: usize| {
            let below = self.screens[i + 1..].iter().take_while(|e| e.level > self.screens[i].level).count();
            i + 1 + below
        };
        let first = (0..=i).rev().find(|&i| self.screens[i].level <= 1).unwrap_or(0);
        Ok((first..end_of(first), i..end_of(i)))
    }

    /// The groups of a record in which an entry is, the nearest first.
    fn groups_around(&self, record: &Range<usize>, entry: usize) -> Vec<usize> {
        let mut level = self.screens[entry].level;
        let mut out = Vec::new();
        for i in (record.start..entry).rev() {
            if self.screens[i].level < level {
                level = self.screens[i].level;
                out.push(i);
            }
        }
        out
    }

    fn spot(&self, e: &Entry) -> Result<Spot> {
        let step = |n: &Option<Rc<Tree>>| n.as_ref().map(|n| self.step(n)).transpose();
        Ok(Spot::Grid { line: step(&e.line)?, column: step(&e.column)? })
    }

    /// `LINE 5`, `COLUMN PLUS 2` or only `LINE`
    fn step(&self, n: &Rc<Tree>) -> Result<Step> {
        let (mut sign, mut value) = (None, None);
        for p in parts(n) {
            match p {
                Part::Word(w) => match w.as_str() {
                    "LINE" | "COLUMN" | "COL" | "NUMBER" | "IS" => {}
                    "PLUS" | "+" => sign = Some(true),
                    "MINUS" | "-" => sign = Some(false),
                    _ => return unsupported(n),
                },
                Part::Node(x) if value.is_none() => value = Some(self.raw(&x)?),
                _ => return unsupported(n),
            }
        }
        let is_signed = |n: &Rc<Tree>| text_of(n).contains('+');
        Ok(match (sign, value) {
            (None, None) => Step::By(number(1)),
            // `COLUMN +2`, where the sign is part of the number.
            (None, Some(e)) if nodes(n).iter().any(is_signed) => Step::By(e),
            (None, Some(e)) => Step::To(e),
            (Some(true), Some(e)) => Step::By(e),
            (Some(false), Some(e)) => {
                let mut e = binary(Operator::Subtract, number(0), e);
                shape(&mut e, 0, most_digits(&self.rules));
                Step::By(e)
            }
            (Some(_), None) => return unsupported(n),
        })
    }

    fn options_of(&self, e: &Entry) -> Result<Options> {
        let mut out = Options::default();
        e.options.iter().try_for_each(|n| self.option(n, &mut out))?;
        Ok(out)
    }

    /// DISPLAY of a screen. First all items get what FROM and USING have.
    fn shown_screen(&mut self, node: &Rc<Tree>, s: &Rc<Tree>) -> Result<Vec<Piece>> {
        let (record, shown) = self.record_of_screen(node)?;
        let mut moves = Vec::new();
        for e in &self.screens[shown.clone()] {
            let Content::Work { place, from, .. } = &e.content else { continue };
            let from = match from {
                Some(n) => self.operand(n)?,
                None => Operand::Figurative(zero_or_space(&place.kind).clone()),
            };
            check_move(&from, &place.name, &place.kind, &e.node)?;
            moves.push((from, place.clone(), e.node.clone()));
        }
        self.move_to_screen(moves, s)?;
        let mut out = Vec::new();
        // The clauses of the groups around it count for what is shown, though the statement does not name them (HRLHLHPDF501). All but
        // BLANK SCREEN are among its own options, and for that the groups have pieces of their own.
        let around = if self.is_by_pages() { self.groups_around(&record, shown.start) } else { Vec::new() };
        for i in record.clone() {
            let e = &self.screens[i];
            if !shown.contains(&i) {
                let (options, clearing) = if around.contains(&i) { (self.options_of(e)?, Clearing::Around) } else { (Options::default(), Clearing::InTurn) };
                out.push(Piece { size: e.size, clearing, ..piece(self.spot(e)?, What::Nothing, &options) });
                continue;
            }
            let what = match &e.content {
                Content::Nothing => What::Nothing,
                Content::Text(t) => What::Text { from: t.clone(), size: None },
                // Such an item is only shown by ACCEPT.
                Content::Work { from: None, .. } => What::Nothing,
                Content::Work { place, .. } => What::Text { from: Operand::Item(place.clone()), size: None },
            };
            let clearing = self.clearing_of(&record, i);
            out.push(Piece { size: e.size, clearing, ..piece(self.spot(e)?, what, &self.options_of(e)?) });
        }
        Ok(out)
    }

    fn typed_screen(&self, node: &Rc<Tree>, s: &Rc<Tree>) -> Result<Vec<Piece>> {
        let (record, typed) = self.record_of_screen(node)?;
        let (mut out, mut has_fields) = (Vec::new(), false);
        for i in record {
            let e = &self.screens[i];
            let mut options = Options::default();
            let what = match &e.content {
                Content::Work { place, from, to: Some(to) } if typed.contains(&i) => {
                    has_fields = true;
                    options = self.options_of(e)?;
                    if options.field.is_secure && from.is_some() {
                        return error(&e.node, "not supported: SECURE for an item of the screen with USING or FROM");
                    }
                    self.can_type(place, node)?;
                    let target = self.changed(to)?;
                    check_move(&Operand::Item(place.clone()), &target.name, &target.kind, &e.node)?;
                    // The item gets what was typed "if necessary" with de-editing (HRLHLHPDF501). What DE-EDIT"1" makes of an
                    // edited item which is not all digits is not told (UDI033), and what will be typed is not known.
                    if self.ignores_picture_of(place, s) && is_number_for_de_edit(&target.kind) {
                        let text = format!("not supported: ACCEPT of an edited item of the screen into {} with DE-EDIT\"1\", as what is typed need not be all digits", target.name);
                        return error(&e.node, self.de_edit_refusal(&text));
                    }
                    options.field.shows_zero = self.is_by_pages();
                    // On for each item of the Screen Section, also without the clause (HRLHLHPDF50N).
                    options.field.has_prompt = true;
                    // None of these does anything here.
                    (options.blank, options.erase, options.has_bell) = (None, None, false);
                    What::Field(Box::new(Input { place: place.clone(), to: vec![target], options: options.field }))
                }
                _ => What::Nothing,
            };
            out.push(Piece { size: e.size, ..piece(self.spot(e)?, what, &options) });
        }
        match has_fields {
            true => Ok(out),
            false => error(node, format!("{} has nothing which could be typed", text_of(node))),
        }
    }
}

fn has_options(phrase: &Rc<Tree>) -> bool {
    phrase.has_child("screenEntryPhrase")
}

fn piece(spot: Spot, what: What, o: &Options) -> Piece {
    Piece { spot, size: 0, what, colours: o.colours.clone(), blank: o.blank, erase: o.erase, has_bell: o.has_bell, control: o.control.clone(), clearing: Clearing::InTurn }
}

/// BACK and FORE in place of BACKGROUND-COLOR and FOREGROUND-COLOR, which one program has: no
/// manual has them (Visual COBOL and Enterprise Developer 3.0 to 11.0, Net Express 3.0 to 4.0,
/// Server Express 2.0, Object COBOL 4.1), so what they do is not known.
pub(crate) fn refuse_short_colour(n: &Tree) -> Result<()> {
    match n.child_tokens().iter().map(|t| upper_word(t.text())).find(|w| !w.trim().is_empty()) {
        Some(w) if w == "BACK" || w == "FORE" => error(n, format!("not supported: {w}, which is in no manual")),
        _ => Ok(()),
    }
}

fn upper_word(text: &str) -> String {
    text.trim().to_ascii_uppercase()
}
