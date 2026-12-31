//! Names, literals and arithmetic expressions.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::of_dialect::{CommasInSubscripts, Concatenation};
use cobaltite_rules::{ComputedSubscripts, FractionalPosition, InitializeDepending};
use cobaltite_runtime::{Decimal, Figurative, Form, Kind, Repr};
use cobaltite_semantics::{Definition, ProgramId, Target, Usage};

use crate::length::Length;
use crate::lower::Lowerer;
use crate::rules::most_digits;
use crate::syntax::{error, nodes, only, only_of, parts, shortened, text_of, unsupported, upper, Result};
use crate::*;

type Part = crate::syntax::Part;

/// [MF] The refusal of what depends on the size of an address, where neither a directive nor the platform tells it.
pub(crate) fn address_untold(what: &str) -> String {
    format!("not supported: {what}, {}", cobaltite_rules::options::Settings::address_untold_why())
}

/// Repeated multiplication is as far as `**` goes.
const MAX_EXPONENT: i128 = 100;

/// An operand, or what has to be computed first.
#[derive(Clone, Debug)]
pub(crate) enum Value {
    Operand(Operand),
    Expression(Expression),
    /// NULL, ADDRESS OF or a pointer.
    Address(Address),
}

/// A name with what belongs to it.
pub(crate) struct Name {
    pub node: Rc<Tree>,
    pub subscripts: Vec<Rc<Tree>>,
    /// Reference modification.
    pub modifier: Option<Rc<Tree>>,
}

impl Lowerer<'_> {
    // -- names ---------------------------------------------------------------

    pub fn name(&self, node: &Rc<Tree>) -> Result<Name> {
        let (mut node, mut modifier) = (node.clone(), None);
        loop {
            match node.name().unwrap_or_default() {
                "identifier" if node.has_child("objectView") => {
                    // An object view AS OBJECT (HRLHLHPDF922IMG), which INVOKE uses for data which
                    // holds an object reference, is not a part of the name.
                    let view = node.child_named("objectView").expect("it has one");
                    let words: Vec<String> = text_of(&view).split_whitespace().map(|w| w.to_uppercase()).collect();
                    if words != ["AS", "OBJECT"] {
                        return unsupported(&node);
                    }
                    node = only_of(&node, |c| !c.is_node_named("objectView"))?;
                }
                "identifier" | "conditionName" => node = only(&node)?,
                "identifier_format2" => {
                    let inner = nodes(&node);
                    modifier = match inner.as_slice() {
                        [_] => None,
                        [_, m] if m.is_node_named("referenceModifier") => Some(m.clone()),
                        _ => return unsupported(&node),
                    };
                    node = inner[0].clone();
                }
                "qualifiedDataName" => {
                    if self.program.settings.comma_in_subscripts && self.program.pictures.decimal_point_is_comma && has_decimal_comma(&node) {
                        return error(&node, "not supported: a comma between digits in subscripts with DPC-IN-SUBSCRIPT, which makes it a decimal point");
                    }
                    // T0341: with DECIMAL-POINT IS COMMA, 1,2 is the literal 1.2 (ISO/IEC 1989:2002 12.2.6,
                    // general rule 14; [IBM] Enterprise COBOL 6.4 Language Reference, p. 131), which is no
                    // subscript; cobc 3.2 refuses E(1,2) there. Only Micro Focus reads two subscripts, with
                    // NODPC-IN-SUBSCRIPT (HRCDRHCDIRCG), and so does a program without a dialect.
                    if self.dialect().commas_in_subscripts == CommasInSubscripts::Decimal && self.program.pictures.decimal_point_is_comma && has_decimal_comma(&node) {
                        return error(&node, "not supported: a comma between digits in subscripts with DECIMAL-POINT IS COMMA, which makes them one decimal literal");
                    }
                    let subscripts = node.children_named("subscript");
                    let Some(name) = node.child_named("dataName") else { return unsupported(&node) };
                    self.modified_member(&name, &modifier)?;
                    return Ok(Name { node: name, subscripts, modifier });
                }
                // [MF] Qualification format 5 with subscripts, which the analysis has resolved to
                // the last name: the subscripts of all the names, from the highest down
                // (cobaltite_semantics::high_low_names). Otherwise managed COBOL.
                "managedExpression" => {
                    let names = cobaltite_semantics::high_low_names(&node).filter(|n| self.outcome(&n[n.len() - 1].0).is_some());
                    // `SELF::N` and `TYPE C::N`, whose last name is resolved to data; otherwise a method or property.
                    let names = names.or_else(|| {
                        let is_data = |n: &Tree| matches!(self.outcome(n), Some(cobaltite_semantics::Outcome::Resolved(_)));
                        cobaltite_semantics::member_names(&node).filter(|n| n.last().is_some_and(|(last, _)| is_data(last)))
                    });
                    let Some(names) = names else { return unsupported(&node) };
                    let last = names[names.len() - 1].0.clone();
                    let subscripts = names.into_iter().flat_map(|(_, s)| s).collect();
                    let modifier = cobaltite_semantics::high_low_modifier(&node).or(modifier);
                    self.modified_member(&last, &modifier)?;
                    return Ok(Name { node: last, subscripts, modifier });
                }
                // [MF] Pointer Dereferencing: the name of an item of the TYPEDEF, or for DATA the
                // whole, which the analysis has resolved to the TYPEDEF.
                "pointerDereference" => {
                    let Some(form) = nodes(&node).into_iter().next() else { return unsupported(&node) };
                    let modifier = form.child_named("referenceModifier");
                    return Ok(match form.child_named("qualifiedDataName") {
                        Some(q) => {
                            let Some(name) = q.child_named("dataName") else { return unsupported(&node) };
                            Name { node: name, subscripts: q.children_named("subscript"), modifier }
                        }
                        None => Name { node: node.clone(), subscripts: Vec::new(), modifier },
                    });
                }
                // SET ... TO name, where only a constant was expected, or after ALL.
                "dataName" | "name" | "integerConstant" | "alphanumericConstant" | "symbolicCharacter" => {
                    return Ok(Name { node, subscripts: Vec::new(), modifier });
                }
                _ => return unsupported(&node),
            }
        }
    }

    /// The level 88 which a name stands for, if it does, and its program.
    pub fn condition_name(&self, node: &Rc<Tree>) -> Option<(ProgramId, usize)> {
        match self.resolved(&self.name(node).ok()?.node) {
            Ok(Some(Target { program, definition: Definition::Condition(i) })) => Some((program, i)),
            _ => None,
        }
    }

    /// The item which a level 88 is for, with the subscripts given to it.
    pub fn conditional_variable(&self, node: &Rc<Tree>, (program, condition): (ProgramId, usize), length: Length) -> Result<Place> {
        if let Some(place) = self.conditional_bits(node, (program, condition))? {
            return Ok(place);
        }
        let place = self.conditional_variable_shown(node, (program, condition), length)?;
        let Some((_, there)) = self.around(program) else { return unsupported(node) };
        let level_88 = &there.program.conditions[condition];
        // [MF] A later $SET DBSPACE or NODBSPACE between the level 88 and the statement which uses it: it counts for what is
        // compiled after it (HHBUCHCOMP08), and no page tells whether the DBCS space of its values, also SPACE and the
        // padding, is that of the entry or that of the statement (HRCDRHCDIR2J): the point UNC019 of the registry, whose
        // `unguaranteed` reading takes that of the statement, which the place of the item already has.
        let is_turned_there = there.program.dbcs_space_turned.contains(&(Rc::as_ptr(&level_88.node) as usize));
        if matches!(*place.kind, Kind::Dbcs(Some(_), ..)) && is_turned_there != self.dbcs_space_turned.get() {
            let place_text = format!(
                "not supported: the condition-name {}, whose conditional variable {} has DBCS characters, as DBSPACE is not the same at its \
                 level 88 entry and at this statement: a directive in a later $SET counts for what is compiled after it (HHBUCHCOMP08), \
                 and no page tells whether the DBCS space of its values is that of the entry or of the statement (searched: \
                 HHBUCHCOMP08, HRCDRHCDIR2J of each product and cyadir, HRLHLHPDF60I, HRLHLHPDF40R, HRLHLHDBCS0X; \
                 docs/evidence/micro-focus.md#dbspace-level-88)",
                level_88.name,
                there.program.items[level_88.item].name.as_deref().unwrap_or("FILLER")
            );
            if let Err(why) = self.decide("UNC019", &place_text) {
                return error(node, why);
            }
        }
        Ok(place)
    }

    /// The same, without the point UNC019: for what only shows the item, as USE FOR DEBUGGING on a condition-name.
    pub fn conditional_variable_shown(&self, node: &Rc<Tree>, (program, condition): (ProgramId, usize), length: Length) -> Result<Place> {
        let name = self.name(node)?;
        if name.modifier.is_some() {
            return unsupported(node);
        }
        if self.is_member(&name.node) {
            return error(node, format!("not supported: the condition-name {} after SELF or the name of a class, which no page shows: write it without", upper(&name.node)));
        }
        let Some((_, there)) = self.around(program) else { return unsupported(node) };
        let definition = Definition::Item(there.program.conditions[condition].item);
        self.place_in(Some(Target { program, definition }), &name.node, self.subscripts(&name.subscripts)?, length)
    }

    pub fn place(&self, node: &Rc<Tree>, length: Length) -> Result<Place> {
        let place = self.place_of_any_size(node, length)?;
        self.needs_address_size(&place, node)?;
        Ok(place)
    }

    /// [MF] Refuses a use of an item whose contents depend on the size of an address, where that is not told: a group with a
    /// pointer in it, or what shares its storage with one (HRCDRHCDIR92; "the pointer size increases from 4 bytes to 8 bytes in
    /// a 64-bit environment", wxl1742952461947).
    pub(crate) fn needs_address_size(&self, place: &Place, node: &Tree) -> Result<()> {
        let program = self.owner(place).program;
        match place.item.is_some_and(|id| program.shows_untold_address(id)) {
            true => error(node, address_untold(&format!("{}, whose length or contents depend on the size of a pointer", place.name))),
            false => Ok(()),
        }
    }

    /// The same, also where the item depends on the size of an address: for a statement in which that does not show.
    fn place_of_any_size(&self, node: &Rc<Tree>, length: Length) -> Result<Place> {
        let place = self.any_place(node, length)?;
        match &*place.kind {
            Kind::Pointer(_) => error(node, format!("{} is a pointer, and cannot be used here", place.name)),
            Kind::Object => error(node, crate::moved::object_received(&place.name)),
            _ => Ok(place),
        }
    }

    /// The same, also for pointers.
    pub fn any_place(&self, node: &Rc<Tree>, length: Length) -> Result<Place> {
        if let Some(value) = self.section_value(node) {
            return Ok(value);
        }
        if let Some(result) = self.activated_place(node) {
            let place = result?;
            // A class condition is of an item, and a numeric function stands in arithmetic expressions only, as an intrinsic one.
            if matches!(&*place.kind, Kind::Number(_)) {
                return error(node, format!("not supported: {}, which gives a number, outside an arithmetic expression (HRLHLHCLANU045F004, HRLHLHPDF60H); MOVE its result to a numeric item in a statement before, and use the item", shortened(node)));
            }
            return Ok(place);
        }
        if let Some(counter) = linage_counter(node) {
            return self.linage_counter(&counter);
        }
        if let Some(counter) = report_counter(node) {
            return self.report_counter(&counter);
        }
        self.refuse_current_date(node)?;
        let name = self.name(node)?;
        let subscripts = self.subscripts(&name.subscripts)?;
        self.place_with(name, subscripts, length)
    }

    fn place_with(&self, name: Name, subscripts: Vec<Expression>, length: Length) -> Result<Place> {
        let mut place = self.place_in(self.resolved(&name.node)?, &name.node, subscripts, Length::Sent)?;
        place = self.dereferenced_place(place, &name.node)?;
        if let Kind::Pointer(_) = &*place.kind {
            self.needs_pointers(&name.node)?;
        }
        if let Some(m) = name.modifier {
            place = self.with_part(place, &m)?;
        }
        self.with_length(place, length, &name.node)
    }

    /// [GC] Whether `place` is a COMP-5 number without a sign and decimals whose item stays a number (not with a level 88):
    /// its bytes are the characters (T1253, design/gc-comp5-characters.md).
    pub(crate) fn is_native_number(&self, place: &Place) -> bool {
        self.item_is_native_number(place)
            && matches!(&*place.kind, Kind::Number(n) if n.scale == 0 && !n.signed && matches!(n.repr, Repr::Native { .. }))
    }

    /// [GC] The item as the characters of its bytes, for the statements which ask for characters (design/gc-comp5-characters.md).
    pub(crate) fn bytes_of_native(&self, place: &Place) -> Place {
        Place { kind: Rc::new(Kind::Text), ..place.clone() }
    }

    /// [GC] Whether the item of `place` is a COMP-5 number without a sign and decimals (`PIC X(n)` or `9(m) COMP-5`) which stays a
    /// number: a level 88 directly under it makes it characters, and another USAGE (as BINARY-INT) is refused as today.
    pub(crate) fn item_is_native_number(&self, place: &Place) -> bool {
        if self.dialect().unused_half != cobaltite_runtime::UnusedHalf::LeftOut {
            return false;
        }
        let Some(id) = place.item else { return false };
        let owner = self.owner(place);
        let item = &owner.program.items[id];
        item.usage == Usage::NativeBinary
            && !owner.program.stays_characters(id)
            && item.picture.as_ref().is_some_and(|p| !p.signed && p.scale == 0)
    }

    /// [GC] Refuses when characters are asked for a COMP-5 number without a sign and decimals where cobc refuses it (design/gc-comp5-characters.md, GCX-075, 094).
    pub(crate) fn refuse_native_characters(&self, node: &Tree, operand: &Operand) -> Result<()> {
        let Operand::Item(p) = operand else { return Ok(()) };
        if !self.item_is_native_number(p) {
            return Ok(());
        }
        if p.part.is_some() {
            return error(node, format!("{} has to be of USAGE DISPLAY here: use an item PIC X(n) which redefines {} (cobc 3.2, measured)", text_of(node), p.name));
        }
        error(node, format!("{} has to be an integer with USAGE DISPLAY here", p.name))
    }

    /// The part of `place` which the reference modifier `m` takes.
    pub(crate) fn with_part(&self, mut place: Place, m: &Rc<Tree>) -> Result<Place> {
        let dbcs = match *place.kind {
            Kind::Dbcs(space, _, code) => Some((space, code)),
            _ => None,
        };
        let is_wide = dbcs.is_some() || place.kind.is_national();
        if (matches!(&*place.kind, Kind::Number(n) if !matches!(n.repr, Repr::Zoned(_) | Repr::National(_))) && !self.is_native_number(&place))
            || matches!(&*place.kind, Kind::Pointer(_))
            || is_floating(&place)
        {
            return error(m, format!("{} has no characters to take a part of", place.name));
        }
        let mut part = crate::Part { width: if is_wide { 2 } else { 1 }, ..self.modifier(m)? };
        part.can_leave_item = self.can_leave_item(&place, &part);
        if part.can_leave_item {
            self.check_part_of_function(&place.name, m)?;
        }
        place.part = Some(Box::new(part));
        place.kind = Rc::new(match dbcs {
            Some((space, code)) => Kind::Dbcs(space, cobaltite_runtime::DbcsForm::Left, code),
            None if is_wide => Kind::National,
            None => Kind::Text,
        });
        Ok(place)
    }

    /// What an argument of a function stands for, if it has the subscript ALL.
    pub fn every(&self, node: &Rc<Tree>) -> Option<Result<Every>> {
        let name = self.name(node).ok().filter(|n| n.subscripts.iter().any(is_all))?;
        Some(self.every_of(name))
    }

    fn every_of(&self, name: Name) -> Result<Every> {
        let node = name.node.clone();
        let all: Vec<bool> = name.subscripts.iter().map(is_all).collect();
        let first = |s| if is_all(s) { Ok(Expression::Number(Decimal::new(1, 0))) } else { self.subscript(s) };
        let subscripts = name.subscripts.iter().map(first).collect::<Result<_>>()?;
        let mut place = self.place_with(name, subscripts, Length::Sent)?;
        let Some(item) = place.item.filter(|_| !matches!(&*place.kind, Kind::Pointer(_))) else { return unsupported(&node) };
        if place.slides.is_some() {
            return error(&node, format!("not supported: the subscript ALL for {}, whose place depends on an OCCURS DEPENDING ON", place.name));
        }
        let mut is_all = all.iter();
        place.subscripts.retain(|_| !is_all.next().expect("there are as many"));
        // The item can be that of a program around this one.
        let owner = self.owner(&place);
        let (up, _) = self.around(owner.id).expect("it is this one or around it");
        let mut tables = Vec::new();
        for ((table, stride, max), _) in owner.tables(item)?.into_iter().zip(&all).filter(|(_, all)| **all) {
            let (count, least, is_point) = match owner.program.items[table].occurs {
                Some(o) if o.variable => {
                    self.needs("run.occurs-count", &node)?;
                    let least = self.rules.occurs_count.least(o.min.unwrap_or(0)).max(1);
                    (Expression::Item(self.seen(owner.depending_on(table, &node)?, up)), least, self.rules.occurs_count.below_is_point())
                }
                _ => (Expression::Number(Decimal::new(max as i128, 0)), 1, false),
            };
            tables.push(Table { count, least, is_point, min: 0, max, stride });
        }
        Ok(Every { place, tables, all })
    }

    /// What gets something by a MOVE, written or not.
    pub fn target(&self, node: &Rc<Tree>) -> Result<Place> {
        self.changeable(node, Length::Received)
    }

    /// Whether the dialect has INITIALIZE for the item at `place`, if it or one in it has OCCURS DEPENDING ON
    /// (`run.initialize-depending`). Also for pointers and bit items, which are not set as the others.
    pub(crate) fn can_initialize(&self, place: &Place, node: &Tree) -> Result<()> {
        let Some(item) = place.item else { return Ok(()) };
        let owner = self.owner(place);
        if !owner.has_depending(item) {
            return Ok(());
        }
        let name = &place.name;
        let has_odoslide = self.program.settings.rules.mf_odoslide();
        if place.cut.as_ref().is_some_and(|c| !c.is_inside) && place.part.is_none() || has_odoslide {
            self.needs("run.initialize-depending", node)?;
        }
        match self.rules.initialize_depending {
            InitializeDepending::Forbidden => {
                error(node, format!("INITIALIZE cannot be used for {name}, which has an OCCURS DEPENDING ON {}", self.initialize_page()))
            }
            InitializeDepending::ForbiddenForGroups if owner.varies(item) => {
                error(node, format!("INITIALIZE cannot be used for {name}, a group with an OCCURS DEPENDING ON {}", self.initialize_page()))
            }
            // [MF] Where all are set, neither the item nor one in it can have DEPENDING with ODOSLIDE (HRLHLHPDF90B of 7.0 and later).
            InitializeDepending::All if has_odoslide => {
                error(node, format!("INITIALIZE cannot be used for {name}, which has an OCCURS DEPENDING ON, with ODOSLIDE (HRLHLHPDF90B)"))
            }
            // [MF] Before that it "was incorrectly allowed to compile and produced unexpected run-time results" (yxh1768308603529).
            InitializeDepending::AsReceiver if has_odoslide => {
                let place = format!("not supported: INITIALIZE of {name}, which has an OCCURS DEPENDING ON, with ODOSLIDE");
                self.decide("URR059", &place).map(|_| ()).or_else(|text| error(node, text))
            }
            _ if owner.program.is_unbounded_group(item) => {
                error(node, format!("not supported: INITIALIZE of {name}, a group with OCCURS UNBOUNDED, which has no maximum number of occurrences"))
            }
            _ => Ok(()),
        }
    }

    /// Where the manual of the dialect forbids INITIALIZE of an item with OCCURS DEPENDING ON.
    fn initialize_page(&self) -> &'static str {
        match self.rules.initialize_depending {
            InitializeDepending::ForbiddenForGroups => "(Enterprise COBOL, INITIALIZE statement: a variable-length item)",
            _ => "(ANSI X3.23-1985, VI-91, syntax rule 4, and lrpdf9 of Micro Focus)",
        }
    }

    /// An item which a statement can change, with the length for that.
    pub fn changeable(&self, node: &Rc<Tree>, length: Length) -> Result<Place> {
        if linage_counter(node).is_some() {
            return error(node, "only WRITE can change LINAGE-COUNTER");
        }
        if let Some(counter) = report_counter(node) {
            if counter.has_child("lineCounter") {
                return error(node, "only the statements for reports can change LINE-COUNTER");
            }
            if self.rules.report_pages_are_lines() {
                return error(node, "not supported: changing PAGE-COUNTER, which has no effect with GnuCOBOL");
            }
        }
        let place = self.place_of_any_size(node, Length::Sent)?;
        self.can_change(&place, node)?;
        self.with_length(place, length, node)
    }

    /// What is changed by a statement other than MOVE and INITIALIZE.
    pub fn changed(&self, node: &Rc<Tree>) -> Result<Place> {
        self.changeable(node, Length::Changed)
    }

    /// `(1:8)`
    pub fn modifier(&self, node: &Rc<Tree>) -> Result<crate::Part> {
        let mut numbers = nodes(node).into_iter().map(|n| self.position_in_item(&n));
        let Some(start) = numbers.next() else { return unsupported(node) };
        let may_be_empty = self.program.settings.allows_empty_parts;
        Ok(crate::Part { start: start?, length: numbers.next().transpose()?, width: 1, may_be_empty, can_leave_item: false })
    }

    /// Whether a part of an item can end behind it: [`crate::Part::can_leave_item`]. Without a length it ends where the item
    /// does, and with numbers for the start and the length it is known.
    pub(crate) fn can_leave_item(&self, place: &Place, part: &crate::Part) -> bool {
        let is_linkage = matches!(place.area, Area::Parameter(_) | Area::OuterParameter(..) | Area::Based(_) | Area::OuterBased(..))
            && place.item.is_some_and(|i| self.owner(place).program.items[i].section == cobaltite_semantics::Section::Linkage);
        let Some(length) = part.length.as_ref().filter(|_| is_linkage && self.program.settings.lets_parts_leave_linkage()) else { return false };
        let number = |e: &Expression| if let Expression::Number(n) = e { n.to_integer() } else { None };
        match (number(&part.start), number(length)) {
            (Some(start), Some(length)) if place.has_fixed_length() => start.saturating_add(length) > (place.size / part.width) as i128 + 1,
            _ => true,
        }
    }

    /// A start or length of reference modification. [MF] A result which is no integer is cut if it is in fixed point,
    /// and rounded if it is in floating point (HRLHLHCLANU045F005). What is in floating point: a COMP-1 or COMP-2 item,
    /// NUMVAL, NUMVAL-C, MAX, MIN, RANGE, REM and SUM whose result is no integer (HRLHLHPDF710, HRLHLHPDF711, HRLHLHPDF70T,
    /// HRLHLHPDF70X, HRLHLHPDF718, HRLHLHPDF719, HRLHLHPDF71F), NUMVAL-F (GUID-5166B535), and the functions of UAR012.
    fn position_in_item(&self, node: &Rc<Tree>) -> Result<Expression> {
        if self.rules.precision == Precision::OsVs {
            return self.expression(node, 0);
        }
        match self.rules.fractional_position {
            FractionalPosition::CutOrRounded => self.cut_or_rounded(node),
            FractionalPosition::OperandsCut => {
                let mut e = self.expression(node, 0)?;
                if can_have_decimals(&e) {
                    self.cut_operands(&mut e, node)?;
                    shape(&mut e, 0, most_digits(&self.rules));
                    shape_arguments(&mut e, most_digits(&self.rules));
                }
                Ok(e)
            }
            rule => {
                let e = self.expression(node, 0)?;
                if !can_have_decimals(&e) {
                    return Ok(e);
                }
                let function = match rule {
                    FractionalPosition::NotSupported => NumberFunction::Position(PositionRule::Whole),
                    FractionalPosition::NotTold => NumberFunction::Position(PositionRule::WholeOrNotTold),
                    // [IBM] "If the leftmost character position or the length value is a fixed-point noninteger, truncation
                    // occurs to create an integer. If either is a floating-point noninteger, rounding occurs" (p. 110 of the
                    // Programming Guide of Enterprise COBOL 6.4, SC27-8714-03).
                    _ if e.is_float() => NumberFunction::Position(PositionRule::Nearest),
                    _ => NumberFunction::IntegerPart,
                };
                let mut whole = called(function, vec![e], Form { integer: 18, decimals: 0 });
                shape_arguments(&mut whole, most_digits(&self.rules));
                Ok(whole)
            }
        }
    }

    /// [GC] cobc 3.2 computes a position with integers: each operand and each quotient is cut (measured,
    /// docs/evidence/README.md#string-rules-of-other-dialects). Of a literal with decimals, and of an item with decimals which is
    /// not of USAGE DISPLAY, it takes the digits without the point, and reads outside the item: refused.
    fn cut_operands(&self, e: &mut Expression, node: &Rc<Tree>) -> Result<()> {
        let whole = |e: &mut Expression| {
            let number = std::mem::replace(e, Expression::Number(Decimal::ZERO));
            *e = called(NumberFunction::IntegerPart, vec![number], Form { integer: 18, decimals: 0 });
        };
        let refused = |what: &str| error(node, format!("not supported: {what} in a start or length of reference modification, of which GnuCOBOL takes the digits without the point"));
        match e {
            Expression::Number(n) if n.scale > 0 => return refused("a literal with decimals"),
            Expression::Float(_) => return refused("a floating-point literal with decimals"),
            Expression::Number(_) | Expression::Value(_) => {}
            Expression::Item(p) => match &*p.kind {
                Kind::Floating(_) => whole(e),
                Kind::Number(n) if n.scale > 0 && !matches!(n.repr, Repr::Zoned(_)) => return refused(&format!("{}, which has decimals and is not of USAGE DISPLAY,", p.name)),
                Kind::Number(n) if n.scale > 0 => whole(e),
                _ => {}
            },
            Expression::Negate(e) => self.cut_operands(e, node)?,
            Expression::Binary { operator, left, right, .. } => {
                let has_rest = matches!(operator, Operator::Divide | Operator::Power);
                self.cut_operands(left, node)?;
                self.cut_operands(right, node)?;
                if has_rest {
                    whole(e);
                }
            }
            Expression::Function(_) if can_have_decimals(e) => whole(e),
            Expression::Function(_) => {}
        }
        Ok(())
    }

    /// [MF] As told at [`Self::position_in_item`].
    fn cut_or_rounded(&self, node: &Rc<Tree>) -> Result<Expression> {
        // Rounding it needs no digits which UAR001 leaves open.
        let floating = match alone(node).map(|n| self.number_value(&n)).transpose()? {
            Some(Value::Operand(Operand::Item(p))) if is_floating(&p) && self.rules.precision == Precision::Forty => Some(Expression::Item(p)),
            _ => None,
        };
        let is_item = floating.is_some();
        let e = match floating {
            Some(e) => e,
            None => self.expression(node, 0)?,
        };
        let mut mixed = Vec::new();
        let is_approximate = is_item || has_approximate(&e, &mut mixed);
        let divides = computes(&e, &[Operator::Divide, Operator::Power]);
        if let Expression::Number(n) = &e {
            return Ok(if n.scale <= 0 { e } else { Expression::Number(Decimal::new(n.value / 10i128.pow(n.scale as u32), 0)) });
        }
        if !is_approximate && !divides && decimals(&e) == 0 {
            return Ok(e);
        }
        let number = |n: i128, scale: i32| Expression::Number(Decimal::new(n, scale));
        let half = if is_approximate || matches!(&e, Expression::Function(f) if is_floating_with_decimals(f)) {
            Some(number(5, 1))
        } else {
            // With one of these among others it is in floating point only if one of them gave no integer.
            let rests = mixed.into_iter().map(|n| {
                let whole = called(NumberFunction::IntegerPart, vec![n.clone()], Form { integer: 18, decimals: 0 });
                called(NumberFunction::Absolute, vec![binary(Operator::Subtract, n, whole)], Form { integer: 18, decimals: 18 })
            });
            rests.reduce(|a, b| binary(Operator::Add, a, b)).map(|rest| {
                let all = binary(Operator::Multiply, rest, number(10i128.pow(18), 0));
                binary(Operator::Multiply, called(NumberFunction::Minimum, vec![number(1, 0), all], Form { integer: 18, decimals: 18 }), number(5, 1))
            })
        };
        let digits = Form { integer: 18, decimals: 0 };
        let mut whole = match half {
            Some(half) => called(NumberFunction::Integer, vec![binary(Operator::Add, e, half)], digits),
            None => called(NumberFunction::IntegerPart, vec![e], digits),
        };
        shape_arguments(&mut whole, most_digits(&self.rules));
        Ok(whole)
    }

    pub fn subscripts(&self, all: &[Rc<Tree>]) -> Result<Vec<Expression>> {
        all.iter().map(|s| self.subscript(s)).collect()
    }

    /// `1`, `I` or `I + 1`
    pub(crate) fn subscript(&self, node: &Rc<Tree>) -> Result<Expression> {
        if is_all(node) {
            return error(node, "the subscript ALL is only for arguments of functions which can have any number of them");
        }
        let parts = match parts(node).as_slice() {
            [Part::Node(n)] => parts(n),
            _ => return unsupported(node),
        };
        match parts.as_slice() {
            [Part::Node(n)] if n.is_node_named("arithmeticExpression") => self.computed_subscript(n),
            [Part::Node(n)] => self.raw(n),
            [Part::Node(a), Part::Word(w), Part::Node(b)] => {
                let operator = match w.as_str() {
                    "+" => Operator::Add,
                    "-" => Operator::Subtract,
                    _ => return unsupported(node),
                };
                let mut e = binary(operator, self.raw(a)?, self.raw(b)?);
                shape(&mut e, 0, most_digits(&self.rules));
                Ok(e)
            }
            _ => unsupported(node),
        }
    }

    /// A subscript which is an arithmetic expression: "If arithmetic-expression-1 is specified, and the final result of
    /// the arithmetic expression is not an integer, the final result is truncated. Intermediate results are not
    /// truncated" ([MF] HRLHLHCLANU045F002; the format is GUID-651DDF89). cobc 3.2 gives the same elements (measured:
    /// `E(I / 2)` and `E(I / 2 * 2)` with 7 in I are E(3) and E(7)), but takes no item with decimals in one.
    fn computed_subscript(&self, node: &Rc<Tree>) -> Result<Expression> {
        let rule = self.program.settings.rules.computed_subscripts;
        if matches!(rule, None | Some(ComputedSubscripts::None)) {
            return error(node, format!("not supported: the arithmetic expression {} as a subscript in this dialect", text_of(node)));
        }
        let mut e = self.raw(node)?;
        // `E OF T(I)`, and what is in parentheses, are no computation.
        if !computes(&e, &[Operator::Add, Operator::Subtract, Operator::Multiply, Operator::Divide, Operator::Power]) && decimals(&e) == 0 {
            return Ok(e);
        }
        self.computed_argument(&e, node)?;
        if has_floating(&e) {
            return error(node, "not supported: a subscript which is computed in floating point, as it is not told whether it is rounded, \
                                as a floating-point item is, or truncated, as the result of an expression is (HRLHLHCLANU045F002)");
        }
        multiply_powers(&mut e);
        if computes(&e, &[Operator::Power]) {
            return error(node, "not supported: an exponent which is not an integer literal from 1 to 100, in a subscript");
        }
        if let (true, Some(item)) = (rule == Some(ComputedSubscripts::OfIntegers), item_with_decimals(&e)) {
            return error(node, format!("{} is not an integer, so it cannot be in a subscript", item.name));
        }
        let form = self.shaped(&mut e, 0, node)?;
        self.host_arithmetic(&e, node)?;
        if form.decimals == 0 && !computes(&e, &[Operator::Divide]) {
            return Ok(e);
        }
        let form = Form { decimals: 0, ..form };
        let call = NumberCall { function: NumberFunction::IntegerPart, text: None, numbers: vec![Given::One(e)], texts: Vec::new(), form, copies: Vec::new() };
        Ok(Expression::Function(Box::new(call)))
    }

    // -- literals ------------------------------------------------------------

    pub fn literal(&self, node: &Rc<Tree>) -> Result<Operand> {
        // ALL and a symbolic character, which stands for the same as the character.
        let figurative = node.descendant(&["literalValue", "figurativeConstant"]).or_else(|| node.child_named("figurativeConstant"));
        let figurative = figurative.or_else(|| Some(node.clone()).filter(|n| n.is_node_named("figurativeConstant")));
        if let Some(symbol) = figurative.and_then(|f| f.child_named("symbolicCharacter")) {
            // [MF] ALL with a constant is ALL with its literal, as a constant-name can be wherever a literal is
            // (HRLHLHCLANU014F005). cobc 3.2 has the same (measured).
            if self.symbolic_character(&symbol).is_none() && matches!(self.resolved(&symbol)?, Some(Target { definition: Definition::Constant(_), .. })) {
                return match self.named(&symbol)? {
                    Operand::Text(t) => Ok(Operand::Figurative(Figurative::All(t))),
                    Operand::National(t) => Ok(Operand::Figurative(Figurative::AllNational(t))),
                    figurative @ Operand::Figurative(_) => Ok(figurative),
                    _ => error(&symbol, format!("{} is a constant with a number, and ALL needs a nonnumeric literal (HRLHLHCLANU014F004)", upper(&symbol))),
                };
            }
            let Some(c) = self.symbolic_character(&symbol) else { return error(&symbol, format!("{} is not a symbolic character", upper(&symbol))) };
            return Ok(Operand::Figurative(Figurative::Character(c?)));
        }
        if node.has_child("concatenatedLiteral") {
            return self.joined_literals(node);
        }
        self.literal_text(&text_of(node), node)
    }

    /// A concatenation expression of Micro Focus, of literals and constants (HRLHLHCLANU014F006,
    /// the same in Visual COBOL and Enterprise Developer 3.0 to 11.0): the same as one literal
    /// with their values one after the other. The operands are of the same class, alphanumeric
    /// or national, but for figurative constants, which are one character of the class of the
    /// others, alphanumeric if all are; none is numeric, nor a figurative constant with ALL; and
    /// the value has 160 characters at most for Micro Focus. cobc 3.2 does the same, but for that
    /// length (measured), so GnuCOBOL takes these rules too, and for ZERO, ZEROS and ZEROES: it
    /// refuses `'A' & ZERO`, `'A'&ZERO`, `'A'-ZERO`, `'A'-ZEROS` and `ZERO & 'A'` ("only literals
    /// with the same category can be concatenated"), but takes SPACE, QUOTE and HIGH-VALUE there
    /// (measured 2026-12-25; T0480). Micro Focus takes ZERO as the character 0 (`DISPLAY ZERO &
    /// ZERO` shows 00, by the rule above).
    fn joined_literals(&self, node: &Rc<Tree>) -> Result<Operand> {
        let mut parts = Vec::new();
        for n in nodes(node) {
            match n.name().unwrap_or_default() {
                "concatenatedLiteral" => parts.push(only(&n)?),
                _ => parts.push(n),
            }
        }
        let mut operands = Vec::new();
        for p in &parts {
            let text = text_of(p);
            if text.trim_start().to_uppercase().starts_with("ALL ") {
                return error(p, format!("{text} cannot be in a concatenation expression, as it is a figurative constant with ALL"));
            }
            // [MF] An NCHAR literal is a quoted literal, not an expression (Net Express 5.1 WP1 lhedbc01.htm "NCHAR Literals"; the
            // Japanese HRLHLHEDBC01 of 2.1 to 2.3 Update 2, s012): no quoted part of one is taken as an NCHAR literal, see `old_nchar_literal`.
            let quoted = unquoted(text.trim()).is_some();
            let outer = quoted.then(|| self.dbcs_literals.replace(None));
            let operand = (|| match p.name() {
                Some("literalValue") => self.literal_text(&text, p),
                Some("literal") => self.literal(p),
                Some("constant") => self.operand(&only(p)?),
                _ => self.operand(p),
            })();
            if let Some(outer) = outer {
                self.dbcs_literals.set(outer);
            }
            let operand = operand?;
            operands.push((operand, p));
        }
        let joined = self.dialect().concatenation;
        if let Some((_, p)) = operands.iter().find(|(o, _)| joined == Concatenation::SameCategory && matches!(o, Operand::Figurative(Figurative::Zero))) {
            return error(p, format!("{} is numeric, and a concatenation expression of GnuCOBOL joins only literals of the same category", text_of(p)));
        }
        let is_national = operands.iter().any(|(o, _)| matches!(o, Operand::National(_)));
        let mut value = Vec::new();
        for (operand, p) in operands {
            match operand {
                Operand::Text(_) if is_national => {
                    return error(p, format!("{} is alphanumeric, and the other operands of the concatenation expression are national", text_of(p)))
                }
                Operand::Text(t) | Operand::National(t) => value.extend(t),
                Operand::Figurative(f) if is_national => match cobaltite_runtime::national_figurative(&f, 2) {
                    Ok(one) => value.extend(one),
                    Err(e) => return error(p, e.to_string()),
                },
                Operand::Figurative(f) => value.extend(cobaltite_runtime::figurative_bytes(&f, 1)),
                Operand::Number(..) => return error(p, format!("{} is a number, which a concatenation expression cannot have", text_of(p))),
                _ => return error(p, format!("{} is no literal or constant, which a concatenation expression has of native COBOL", text_of(p))),
            }
        }
        let characters = if is_national { value.len() / 2 } else { value.len() };
        // cobc 3.2 joins more, also with -std=mf (measured with 200).
        if characters > 160 && joined == Concatenation::UpTo160 {
            return error(node, format!("the concatenation expression has {characters} characters, and it can have 160 at most"));
        }
        Ok(if is_national { Operand::National(value) } else { Operand::Text(value) })
    }

    /// `%377` of HP COBOL is the number 255 with `-fhp-octal-literals` of cobc 3.2, measured.
    fn octal_literal(&self, text: &str, node: &Tree) -> Result<Operand> {
        if self.program.settings.rules.hp_octal_literals != Some(true) {
            return error(node, format!("not supported: the octal literal {text}, which needs the rule types.hp-octal-literals"));
        }
        match cobaltite_semantics::octal_literal(text) {
            Some(number) => self.literal_text(&number, node),
            None => error(node, format!("{text} is no octal literal, which has up to 22 digits from 0 to 7")),
        }
    }

    /// With ACU those in the procedure division "are stored internally as USAGE
    /// DOUBLE" (ACUCOBOL-GT 8.1.3, 2.1.2.1, page 2-5; GUID-E09B1605,
    /// "浮動小数点リテラル"), which is not what the decimal value gives, such as
    /// 0.3E0, and computing with them is in floating point.
    pub fn refuses_double(&self, node: &Tree) -> Result<()> {
        match self.program.settings.acu {
            true => error(node, "not supported: a floating-point literal with ACU, as it is a USAGE DOUBLE"),
            false => Ok(()),
        }
    }

    /// One with an exponent, such as `1.5E-3`.
    pub fn floating_literal(&self, node: &Tree) -> Option<Result<Decimal>> {
        let text = text_of(node).to_uppercase();
        if !text.starts_with(|c: char| c.is_ascii_digit() || "+-.,".contains(c)) {
            return None;
        }
        let (number, exponent) = text.split_once('E')?;
        Some(self.mantissa(number, exponent, node))
    }

    fn mantissa(&self, number: &str, exponent: &str, node: &Tree) -> Result<Decimal> {
        let point = if self.program.pictures.decimal_point_is_comma { ',' } else { '.' };
        let digits = number.bytes().filter(u8::is_ascii_digit).count();
        // Those of the mainframe, as it is not known what others do.
        if digits > 16 || exponent.trim_start_matches(['+', '-']).len() > 2 || !number.contains(point) {
            return error(node, "a floating-point literal needs a point, and has 16 digits and 2 for the exponent at most");
        }
        let value = Decimal::parse(&number.replace(point, "."));
        let (Some(mut value), Ok(exponent)) = (value, exponent.parse::<i32>()) else { return unsupported(node) };
        value.scale -= exponent;
        let size = if value.is_negative() { value.negated() } else { value };
        if !size.is_zero() && (size.compare(Decimal::new(54, 80)).is_lt() || size.compare(Decimal::new(72, -74)).is_gt()) {
            return error(node, "the size of a floating-point literal has to be from .54E-78 to .72E+76");
        }
        Ok(value)
    }

    /// For GnuCOBOL it is the same as a literal in fixed point.
    fn without_exponent(&self, n: Decimal, node: &Tree) -> Result<Operand> {
        let more = 10i128.checked_pow((-n.scale).max(0) as u32).and_then(|p| n.value.checked_mul(p));
        let Some(value) = more else { return error(node, "not supported: a floating-point literal which is so large") };
        let n = Decimal::new(value, n.scale.max(0));
        Ok(Operand::Number(n, (value.unsigned_abs().to_string().len() as u32).max(n.scale as u32)))
    }

    fn quote_is_apostrophe(&self, node: &Tree) -> bool {
        let origin = self.codes_of.borrow().clone();
        let settings = self.program.settings_at(origin.as_deref().unwrap_or(node));
        settings.rules.run.quote_is_apostrophe.unwrap_or(self.rules.quote_is_apostrophe)
    }

    /// Literals are known by their text; that of constants is all there is.
    pub fn literal_text(&self, text: &str, node: &Tree) -> Result<Operand> {
        let upper = text.to_uppercase();
        let figurative = |f| Ok(Operand::Figurative(f));
        match upper.strip_prefix("ALL ").unwrap_or(&upper).trim_start() {
            "ZERO" | "ZEROS" | "ZEROES" => return figurative(Figurative::Zero),
            "SPACE" | "SPACES" => return figurative(Figurative::Space),
            // [MF] With NATIVE"EBCDIC" they are X"FF" and X"00" as without it (HRLHLHCLANU014F004, HRLHLHPDF205).
            "HIGH-VALUE" | "HIGH-VALUES" => {
                return figurative(self.order.as_ref().filter(|o| !o.is_native()).map_or(Figurative::HighValue, |o| Figurative::Character(o.highest())));
            }
            "LOW-VALUE" | "LOW-VALUES" => {
                return figurative(self.order.as_ref().filter(|o| !o.is_native()).map_or(Figurative::LowValue, |o| Figurative::Character(o.lowest())));
            }
            // [MF] APOST and QUOTE count from their place on (HRCDRHCDIR19, HRCDRHCDIR5E), for a constant that of its definition.
            "QUOTE" | "QUOTES" if self.quote_is_apostrophe(node) => return figurative(Figurative::Character(b'\'')),
            "QUOTE" | "QUOTES" => return figurative(Figurative::Quote),
            _ => {}
        }
        if upper.starts_with("ALL ") {
            return match self.literal_text(text[4..].trim_start(), node)? {
                Operand::Text(t) => figurative(Figurative::All(t)),
                Operand::National(t) => figurative(Figurative::AllNational(t)),
                _ => unsupported(node),
            };
        }
        let empty_is_space = self.program.settings.rules.empty_literal_is_space == Some(true);
        if let Some(quoted) = unquoted(text) {
            return match quoted {
                Some(t) if t.is_empty() && empty_is_space => Ok(Operand::Text(self.alphanumeric_bytes_of(cobaltite_semantics::EMPTY_LITERAL, node)?)),
                // [MF] Up to level 15, with NCHAR, of DBCS characters only it is an NCHAR literal (white paper 6.1-2).
                Some(t) if !t.is_empty() => match self.old_nchar_literal(&t, node)? {
                    Some(bytes) => Ok(Operand::Text(bytes)),
                    None => Ok(Operand::Text(self.alphanumeric_bytes_of(&t, node)?)),
                },
                // Such as one which is continued on the next line.
                _ => error(node, format!("not supported: the literal {text}")),
            };
        }
        // [MF] "a nonnumeric literal can be null-terminated (i.e. have a null byte x"00" at the end
        // of the lietral) by expressing it as: Z"string"" (lhclan of Server Express 5.1, Net
        // Express 5.0 WS3 and 6.0), which `strlen` of C measures without the null (prenvi of
        // Server Express 2.0 and 4.0 SP2). The grammar takes it from level 11 on.
        let has_z_and_h = self.dialect().z_and_h_literals;
        if let Some(quoted) = upper.strip_prefix('Z').filter(|_| has_z_and_h).and_then(|_| unquoted(&text[1..])) {
            return match quoted {
                Some(t) if !t.is_empty() => {
                    let mut bytes = self.alphanumeric_bytes_of(&t, node)?;
                    bytes.push(0);
                    Ok(Operand::Text(bytes))
                }
                _ => error(node, format!("not supported: the literal {text}")),
            };
        }
        let has_c_and_o = self.dialect().c_and_o_literals;
        // [MF] A control literal, of 12.0 (8kfo6_Dgq24rHRNIhKKfRg).
        if let Some(quoted) = text.strip_prefix(['C', 'c']).filter(|q| has_c_and_o && q.starts_with(['"', '\''])) {
            return match cobaltite_semantics::control_literal(quoted) {
                Ok(t) => match cobaltite_semantics::control_literal_refused(text, &self.program.settings.rules) {
                    Some(why) => error(node, why),
                    None => Ok(Operand::Text(self.alphanumeric_bytes_of(&t, node)?)),
                },
                Err(why) => error(node, format!("{text} is no control literal: {why}")),
            };
        }
        // [MF] Octal only on the pages which compare managed COBOL with C# and Java; the pages on literals have none.
        if has_c_and_o && upper.strip_prefix('O').and_then(unquoted).is_some() {
            return error(node, cobaltite_semantics::octal_literal_refused(text, &self.program.settings.rules));
        }
        // With ACU H"..." is the same, "a character literal" (GUID-E09B1605, "文字リテラル").
        let hex = upper.strip_prefix('X').or_else(|| upper.strip_prefix('H').filter(|_| self.program.settings.acu));
        if let Some(hex) = hex.and_then(unquoted).flatten() {
            let odd = cobaltite_semantics::OddDigits::of(&self.program.settings);
            return match cobaltite_semantics::hexadecimal_bytes(&hex, odd) {
                Some(bytes) => Ok(Operand::Text(bytes)),
                None => error(node, format!("{text} is not a hexadecimal literal")),
            };
        }
        // [MF] "hexadecimal binary values can be attributed to numeric literals by expressing
        // literals as: H"nn" ... nn can be repeated up to 8 times, but the number of hexadecimal
        // digits must be even" (HRLHLHCLANU014F002 of Visual COBOL and Enterprise Developer 3.0
        // to 11.0; lrclan of Object COBOL 4.1 to Net Express 6.0): a number, H"8AE9" is 35561.
        if let Some(hex) = upper.strip_prefix('H').filter(|_| has_z_and_h).and_then(unquoted).flatten() {
            let even = hex.len() % 2 == 0 && (2..=16).contains(&hex.len());
            return match u64::from_str_radix(&hex, 16).ok().filter(|_| even && hex.chars().all(|c| c.is_ascii_hexdigit())) {
                Some(n) => Ok(Operand::Number(Decimal::new(n.into(), 0), n.to_string().len() as u32)),
                None => error(node, format!("{text} is no hexadecimal numeric literal, which has 2 to 16 hexadecimal digits, an even number of them (HRLHLHCLANU014F002)")),
            };
        }
        if let Some(literal) = self.national_literal(text, node) {
            return literal;
        }
        if let Some(literal) = self.acu_number(&upper, node) {
            return literal;
        }
        if upper.starts_with('%') {
            return self.octal_literal(text, node);
        }
        let point = if self.program.pictures.decimal_point_is_comma { ',' } else { '.' };
        let other = if point == ',' { '.' } else { ',' };
        let number: String = text.chars().filter(|c| *c != ' ').collect();
        match Decimal::parse(&number.replace(point, ".")).filter(|_| !number.contains(other)) {
            Some(n) => {
                let digits = number.bytes().filter(u8::is_ascii_digit).count() as u32;
                let most = self.rules.max_digits;
                if digits > most {
                    return error(node, format!("a number can have {most} digits at most"));
                }
                Ok(Operand::Number(n, digits))
            }
            None if self.program.settings.rules.has_micro_focus_bits() && upper.strip_prefix("ALL ").unwrap_or(&upper).trim_start().strip_prefix('B').and_then(unquoted).is_some() => {
                match self.is_boolean_literal(node) {
                    true => self.binary_literal_refused(node),
                    false => self.binary_size_untold(node, "its size counts, and no page tells how many digits the number has"),
                }
            }
            None => unsupported(node),
        }
    }

    /// With ACU a number can be written in binary, octal or hexadecimal, such as
    /// B#11111111, O#377, X#FF and H#FF, all 255; the zeros after # are ignored,
    /// and it becomes "an unsigned long integer", which has 32 bits in most cases,
    /// so 4294967295 at most (GUID-E09B1605, "数値リテラル"; ACUCOBOL-GT 8.1.3,
    /// 2.1.2.1). Larger ones are refused, as that size is not always so.
    fn acu_number(&self, upper: &str, node: &Tree) -> Option<Result<Operand>> {
        if !self.program.settings.acu {
            return None;
        }
        let (radix, digits) = upper.split_once('#')?;
        let radix = match radix {
            "B" => 2,
            "O" => 8,
            "X" | "H" => 16,
            _ => return None,
        };
        if digits.is_empty() || !digits.chars().all(|c| c.is_digit(radix)) {
            return Some(error(node, format!("{upper} is not a number in base {radix}")));
        }
        Some(match u32::from_str_radix(digits, radix) {
            Ok(n) => Ok(Operand::Number(Decimal::new(n.into(), 0), n.to_string().len() as u32)),
            Err(_) => error(node, format!("not supported: {upper}, which is more than 4294967295, as the size of an unsigned long is not always 32 bits")),
        })
    }

    // -- values --------------------------------------------------------------

    pub fn operand(&self, node: &Rc<Tree>) -> Result<Operand> {
        match self.value(node)? {
            Value::Operand(o) => Ok(o),
            Value::Expression(_) => unsupported(node),
            Value::Address(_) => error(node, format!("{} is an address, and cannot be used here", upper(node))),
        }
    }

    pub fn value(&self, node: &Rc<Tree>) -> Result<Value> {
        if let Some(value) = self.section_value(node) {
            return Ok(Value::Operand(Operand::Item(value)));
        }
        if let Some(result) = self.activated_place(node) {
            let place = result?;
            // The number of a function is an expression and no item, as that of an intrinsic one: MOVE and conditions ask for that.
            return match &*place.kind {
                Kind::Number(_) => self.number_of(Value::Operand(Operand::Item(place)), node).map(Value::Expression),
                _ => Ok(Value::Operand(Operand::Item(place))),
            };
        }
        if let Some(special) = self.function_value(node).or_else(|| self.length_of(node)) {
            return special;
        }
        if crate::pointers::is_null(node) {
            return Ok(Value::Address(Address::Null));
        }
        if let Some(myself) = self.special_value(node) {
            return myself;
        }
        // Any name after WHEN is taken for that of a condition.
        let in_name = node.child_named("identifier").filter(|_| node.is_node_named("conditionName"));
        // [RM] COUNT OF, HIGHEST-VALUE OF and the others (LRM pp. 14-21).
        if let Some(register) = in_name.as_ref().unwrap_or(node).child_named("rmSpecialRegister") {
            return self.rm_register(&register);
        }
        if let Some(address) = in_name.as_ref().unwrap_or(node).child_named("dataAddressIdentifier") {
            return self.address_of(&address).map(Value::Address);
        }
        let operand = match node.name().unwrap_or_default() {
            "addressOf" | "dataAddressIdentifier" => return self.address_of(node).map(Value::Address),
            // Its result is a string of .NET or the JVM, and an operand which is no string is
            // converted by ToString or toString (GUID-CF8F85BD of Visual COBOL 8.0, the only
            // version which tells). What that gives for an item of PICTURE X, with its trailing
            // spaces or without, or for a number, no manual of Visual COBOL 3.0 to 11.0 or
            // Enterprise Developer 3.0 to 11.0 tells. The older ones, and native programs, only
            // join literals (HRLHLHCLANU014F006; lrclan of Object COBOL 4.1 to Net Express 4.0).
            // A constant of level 78 first, as in `K & "A"`, the grammar cannot tell from an item:
            // then it is such a one.
            "concatenation" if nodes(node).iter().all(|n| match n.name() {
                Some("literal") => true,
                Some("identifier") => self.named(n).is_ok_and(|o| !matches!(o, Operand::Item(_) | Operand::Function(_))),
                _ => false,
            }) => self.joined_literals(node)?,
            "concatenation" => {
                return error(node, format!(
                    "not supported: {}, a concatenation expression of managed COBOL, as the manuals do not tell what ToString or toString gives for its operands",
                    text_of(node)
                ))
            }
            "cicsValue" => self.cics_value(node)?,
            "identifier" if node.has_child("cicsValue") => self.cics_value(node)?,
            "conditionName" if only(node).is_ok_and(|n| n.has_child("cicsValue")) => self.cics_value(node)?,
            "operand" | "sending" | "numericAtom" | "identifierAtom" | "zeroAtom" => return self.value(&only(node)?),
            "identifier" | "identifier_format2" | "qualifiedDataName" | "conditionName" | "dataName"
            | "integerConstant" | "alphanumericConstant" => self.named(node)?,
            "literal" | "literalValue" | "figurativeConstant" | "zero" | "integerLiteral" | "decimal" | "floatingPoint" | "octalLiteral" | "hexadecimal" => {
                match self.floating_literal(node) {
                    Some(number) if !self.rules.is_limited() => {
                        self.refuses_double(node)?;
                        self.without_exponent(number?, node)?
                    }
                    Some(number) => return Ok(Value::Expression(Expression::Float(number?))),
                    None => self.literal(node)?,
                }
            }
            // These can be names as well.
            "integer" | "numeric" | "name" => match only(node)? {
                n if n.is_node_named("cobolWord") => self.named(node)?,
                n => return self.value(&n),
            },
            "arithmeticExpression" => {
                let inner = only(node)?;
                if matches!(inner.name(), Some("identifierAtom" | "numericAtom" | "zeroAtom")) {
                    return self.value(&inner);
                }
                return Ok(Value::Expression(self.raw(&inner)?));
            }
            _ => return unsupported(node),
        };
        Ok(match operand {
            Operand::Item(p) if matches!(&*p.kind, Kind::Pointer(_)) => Value::Address(Address::In(p)),
            other => Value::Operand(other),
        })
    }

    pub(crate) fn named(&self, node: &Rc<Tree>) -> Result<Operand> {
        if let Some(register) = self.when_compiled_register(node) {
            return Ok(register);
        }
        self.refuse_current_date(node)?;
        if linage_counter(node).is_some() || report_counter(node).is_some() {
            return Ok(Operand::Item(self.place(node, Length::Sent)?));
        }
        let name = self.name(node)?;
        if let Some(c) = self.symbolic_character(&name.node) {
            return Ok(Operand::Figurative(Figurative::Character(c?)));
        }
        if let Some(Target { program, definition: Definition::Constant(i) }) = self.resolved(&name.node)? {
            let is_plain = name.subscripts.is_empty() && name.modifier.is_none();
            let Some((_, there)) = self.around(program).filter(|_| is_plain) else { return unsupported(node) };
            let constant = &there.program.constants[i];
            self.has_value(constant, node)?;
            // A concatenation expression is the literal which it makes (HRLHLHCLANU014F006).
            if let Some(joined) = crate::syntax::below(&constant.node, "literal").filter(|l| l.has_child("concatenatedLiteral")) {
                return self.joined_literals(&joined);
            }
            // The codes of its characters are those of its definition.
            return self.with_codes_of(&constant.node, || self.literal_text(&constant.value, node));
        }
        let place = self.any_place(node, Length::Sent)?;
        self.needs_address_size(&place, node)?;
        Ok(Operand::Item(place))
    }

    /// [MF] Refuses a constant expression without a value for a point of the registry, which no level accepts, as no value is recorded
    /// for either (HRLHLHPDF40R).
    fn has_value(&self, constant: &cobaltite_semantics::Constant, node: &Tree) -> Result<()> {
        let Some(code) = constant.unknown else { return Ok(()) };
        let place = format!("not supported: {}, a level 78 constant with {} (HRLHLHPDF40R)", constant.name, cobaltite_semantics::why_constant_has_no_value(code));
        let decided = match code {
            "UDT047" => self.decide("UDT047", &place),
            "UDT059" => self.decide("UDT059", &place),
            _ => self.decide("UDT048", &place),
        };
        match decided {
            Err(text) => error(node, text),
            Ok(value) => unreachable!("{code} has no value, so the registry accepts none: {value}"),
        }
    }

    /// The integer from 0 on which a node `integer` of a clause is: digits, or the value of a constant-name, which "can also be used wherever
    /// a format requires an integer" (HRLHLHCLANU014F005). `what`: the clause, as a refusal names it, `the RECORD clause of F`. `before`: what
    /// a constant has to be described in front of.
    pub(crate) fn integer_in_clause(&self, node: &Rc<Tree>, what: &str, before: &str) -> Result<usize> {
        let is_micro_focus = cobaltite_rules::options::is_micro_focus(&self.program.settings.rules);
        let refused = |why: String, remedy: String| {
            let needs = match is_micro_focus {
                true => "an integer or a constant-name with an integer for its value (HRLHLHNOTN, HRLHLHCLANU014F005)",
                false => "an integer",
            };
            let remedy = if is_micro_focus { remedy } else { "write the number".to_string() };
            error(node, format!("{what} needs {needs}, and {why}: {remedy}"))
        };
        let written = text_of(node);
        let written = written.trim();
        let is_digits = |text: &str| { let digits = text.strip_prefix('+').unwrap_or(text); !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) };
        let fitting = |number: Option<u64>| match number.and_then(|n| usize::try_from(n).ok()) {
            Some(n) => Ok(n),
            None => error(node, "there is too much data"),
        };
        if is_digits(written) {
            return fitting(written.parse().ok());
        }
        if let Some(name) = node.child_named("integerConstant") {
            let Some(Target { program, definition }) = self.resolved(&self.name(&name)?.node)? else { return error(node, format!("{} is not defined", upper(&name))) };
            let Definition::Constant(i) = definition else {
                return refused(format!("{} is no constant", upper(&name)), format!("write the number, or the name of a constant of level 78 which is described before {before}"));
            };
            let Some((_, there)) = self.around(program) else { return unsupported(node) };
            let constant = &there.program.constants[i];
            self.has_value(constant, node)?;
            let value = constant.value.trim();
            return match cobaltite_semantics::integer_value(&there.program.settings, value) {
                Some(n) => fitting(Some(n)),
                None if is_digits(value) => fitting(None),
                None => refused(format!("the constant {} has the value {value}", constant.name), format!("give it an integer, as VALUE 4 at level 78 or {}(4) in the directive CONSTANT", constant.name)),
            };
        }
        if node.has_child("lengthOf") || node.has_child("byteLengthOf") {
            let remedy = format!("write the number, or the name of a constant of level 78 with this for its VALUE, described behind the item and before {before}");
            return refused(format!("{} is neither", upper(node)), remedy);
        }
        refused(format!("{written} is none"), "write the number of characters".into())
    }

    // -- expressions ---------------------------------------------------------

    /// ARITHMETIC"OSVS", "VSC2", "ENTCOBOL" and "OS390" of Micro Focus cut intermediate results as the mainframe,
    /// but "the maximum integer and decimal places" are 18 each, and "truncation of intermediate results
    /// stops at the point in the expression where this limit is reached"; with an operand or an operation
    /// in floating point "all truncation of intermediate results stops" (HRLHLPDF603S005). It is not told
    /// what is done then, so such expressions are refused. To be asked after [`shape`].
    pub(crate) fn host_arithmetic(&self, e: &Expression, node: &Tree) -> Result<()> {
        // [MF] CHECKDIV"ACOS" (HRCDRHCDIR1U) tells only what the quotient and the remainder of DIVIDE get.
        fn divides_by_any(e: &Expression) -> bool {
            match e {
                Expression::Binary { operator: Operator::Divide, right, .. } if !matches!(&**right, Expression::Number(n) if !n.is_zero()) => true,
                Expression::Binary { left, right, .. } => divides_by_any(left) || divides_by_any(right),
                Expression::Negate(e) => divides_by_any(e),
                _ => false,
            }
        }
        let is_acos = self.rules.division_by_zero == cobaltite_rules::DivisionByZero::Dividend;
        if is_acos && !self.divides_by_not_zero.get() && !crate::statements::has_size_error(node) && divides_by_any(e) {
            return error(node, "not supported: a division outside DIVIDE without ON SIZE ERROR with CHECKDIV\"ACOS\", as its page tells only what the quotient and the remainder of DIVIDE get");
        }
        if !self.program.settings.has_host_arithmetic() {
            return Ok(());
        }
        if e.is_float() {
            return error(node, "not supported: floating point in an expression with the ARITHMETIC of the mainframe, where Micro Focus stops cutting intermediate results");
        }
        fn widest(e: &Expression) -> Option<Form> {
            match e {
                Expression::Negate(e) => widest(e),
                Expression::Binary { left, right, form, .. } if form.integer <= 18 && form.decimals <= 18 => widest(left).or_else(|| widest(right)),
                Expression::Binary { form, .. } => Some(*form),
                _ => None,
            }
        }
        match widest(e) {
            Some(form) => error(node, format!("not supported: an intermediate result with {} digits before the point and {} after it with the ARITHMETIC of the mainframe, where Micro Focus stops cutting them at 18", form.integer, form.decimals)),
            None => Ok(()),
        }
    }

    /// With the decimals which the statement needs at least.
    pub fn expression(&self, node: &Rc<Tree>, wanted: u32) -> Result<Expression> {
        let mut e = self.raw(node)?;
        self.shaped(&mut e, wanted, node)?;
        self.host_arithmetic(&e, node)?;
        Ok(e)
    }

    /// [`shape`], or with ARITHMETIC"OSVS" the rules of OS/VS COBOL ([`crate::os_vs`]), for an expression
    /// whose last operation gives an intermediate result, as in a condition. `wanted`: the decimals which
    /// the statement needs at least, dmax.
    pub(crate) fn shaped(&self, e: &mut Expression, wanted: u32, node: &Tree) -> Result<Form> {
        self.shaped_for(e, &[], wanted, None, node)
    }

    /// With ARITHMETIC"OSVS" an argument of a function is refused if it computes, as OS/VS COBOL has no
    /// functions and its Appendix D (GC26-3857-3) does not tell the places of what is computed for them.
    pub(crate) fn computed_argument(&self, e: &Expression, node: &Tree) -> Result<()> {
        let computes = matches!(e, Expression::Binary { .. }) || matches!(e, Expression::Negate(inner) if matches!(**inner, Expression::Binary { .. }));
        if self.rules.precision == Precision::OsVs && computes {
            return error(node, "not supported: an arithmetic expression in an argument of a function with ARITHMETIC\"OSVS\", as OS/VS COBOL \
                                has no functions, and Appendix D of IBM VS COBOL for OS/VS (GC26-3857-3) does not tell its places");
        }
        Ok(())
    }

    /// The same for an expression whose value goes to receivers with these decimals, and ROUNDED or not.
    /// `direct`: it goes to one receiver, into which its last operation stores, as "ADD ir5 TO ir1 yielding
    /// Y" on p. 420 of GC26-3857-3, unless TRUNC makes a single pair an intermediate result (p. 419).
    pub(crate) fn shaped_for(&self, e: &mut Expression, receivers: &[(u32, bool)], operands: u32, direct: Option<crate::os_vs::Receiver>, node: &Tree) -> Result<Form> {
        if !self.knows("run.arithmetic") {
            if let Err(why) = exact_without_rule(e, self.why_power()) {
                return Err(self.unknown_rule("run.arithmetic", why, node));
            }
        }
        let operands = operands.max(decimals(e));
        let plain = receivers.iter().map(|r| r.0).max().unwrap_or(0).max(operands);
        let wanted = receivers.iter().map(|r| r.0 + r.1 as u32).max().unwrap_or(0).max(operands);
        if self.rules.precision != Precision::OsVs {
            return Ok(shape(e, wanted, most_digits(&self.rules)));
        }
        let top = direct.map_or(crate::os_vs::Top::Intermediate, |r| crate::os_vs::Top::of(e, wanted, r));
        let s = crate::os_vs::Statement { dmax: plain, dmax_rounded: wanted, rounded: receivers.iter().any(|r| r.1), top };
        crate::os_vs::shape(e, &s).or_else(|why| error(node, format!("not supported: {why}")))
    }

    /// IBM with ARITH(EXTEND): `run.arithmetic = "limited-31"` with the syntax of IBM. ARITHMETIC"ENTCOBOL" and "OS390" of
    /// Micro Focus set the same arithmetic, but no page of Micro Focus tells how it computes in floating point then
    /// (HRLHLPDF603S005), so what p. 800 of the Programming Guide of 6.4 allows is for IBM only.
    pub(crate) fn ibm_arith_extend(&self) -> bool {
        self.rules.precision == Precision::Limited31 && self.dialect().arith_extend_in_floating_point
    }

    /// An operand of an arithmetic expression or statement, where a COMP-1 or COMP-2 item of Micro Focus is the point
    /// UAR001 (see [`number_of`]).
    pub(crate) fn computed_of(&self, value: Value, node: &Tree) -> Result<Expression> {
        // In an arithmetic statement with ARITH(EXTEND), `extended_floats` of statements.rs decides.
        if self.floats_by_statement.get() && matches!(&value, Value::Operand(Operand::Item(p)) if is_floating(p)) {
            return as_number(value, node);
        }
        number_of(&self.rules, self, value, node)
    }

    /// A number used elsewhere: [MF] a COMP-1 or COMP-2 item is refused at every level there, as point UAR001 chooses the
    /// register of 40 digits only for arithmetic expressions, arithmetic statements and comparisons. By default the
    /// refusal is that of the point.
    pub fn number_of(&self, value: Value, node: &Tree) -> Result<Expression> {
        if let Some(p) = crate::external_float::value_external_float(&value) {
            return error(node, crate::external_float::has_picture_refusal(self, p));
        }
        if let Some(p) = self.floating_of_micro_focus(&value) {
            let place = format!("not supported: {} here, as it is not known how Micro Focus converts COMP-1 and COMP-2", p.name);
            // Refused at every level, so the program gets no warning of an accepted point.
            use cobaltite_rules::unspecified::{registry, Decision};
            if let Decision::Refuse(refusal) = registry().decide("UAR001", &self.program.settings.rules.unspecified) {
                return error(node, refusal.with(&place));
            }
            return error(node, format!("{place}, and point UAR001 covers them only in arithmetic expressions, arithmetic statements and comparisons"));
        }
        self.computed_of(value, node)
    }

    /// A number where an integer is required: [MF] "Such data items cannot be used where integer data items are required
    /// unless explicitly allowed by the rules for a specific COBOL verb" (HRLHLHCLANU941), so a COMP-1 or COMP-2 item is
    /// refused at every level, whatever point UAR001 says.
    pub(crate) fn integer_of(&self, value: Value, node: &Tree) -> Result<Expression> {
        if let Some(p) = crate::external_float::value_external_float(&value) {
            return error(node, crate::external_float::has_picture_refusal(self, p));
        }
        if let Some(p) = self.floating_of_micro_focus(&value) {
            return error(node, format!("not supported: {} here, as a COMP-1 or COMP-2 item cannot be used where an integer is required (HRLHLHCLANU941)", p.name));
        }
        self.computed_of(value, node)
    }

    /// An item which a statement changes as an integer (SET UP BY): [MF] not a COMP-1 or COMP-2 item, at every level of
    /// UAR001 (HRLHLHCLANU941, see [`integer_of`](Self::integer_of)).
    pub(crate) fn integer_receiver(&self, place: &Place, node: &Tree) -> Result<()> {
        if crate::external_float::place_external_float(place) {
            return error(node, crate::external_float::has_picture_refusal(self, place));
        }
        if is_floating(place) && self.rules.precision == Precision::Forty {
            return error(node, format!("not supported: {} here, as a COMP-1 or COMP-2 item cannot be used where an integer is required (HRLHLHCLANU941)", place.name));
        }
        Ok(())
    }

    /// A number which a statement other than an arithmetic one changes (PERFORM VARYING): [MF] not a COMP-1 or COMP-2
    /// item, at every level of UAR001 (see [`number_of`](Self::number_of)).
    pub(crate) fn changed_number(&self, place: &Place, node: &Tree) -> Result<()> {
        if crate::external_float::place_external_float(place) {
            return error(node, crate::external_float::has_picture_refusal(self, place));
        }
        if is_floating(place) && self.rules.precision == Precision::Forty {
            self.number_of(Value::Operand(Operand::Item(place.clone())), node)?;
        }
        Ok(())
    }

    /// The COMP-1 or COMP-2 item of Micro Focus with ARITHMETIC"MF" which `value` is.
    pub(crate) fn floating_of_micro_focus<'v>(&self, value: &'v Value) -> Option<&'v Place> {
        match value {
            Value::Operand(Operand::Item(p)) if is_floating(p) && self.rules.precision == Precision::Forty => Some(p),
            _ => None,
        }
    }

    /// An expression which does not have its precision yet, see [`shape`].
    pub fn raw(&self, node: &Rc<Tree>) -> Result<Expression> {
        match node.name().unwrap_or_default() {
            "arithmeticExpression" | "nested" | "add" | "subtract" | "multiply" | "divide" | "power" => {
                self.raw(&only(node)?)
            }
            "expression" | "term" | "factor" => {
                let mut all = nodes(node).into_iter();
                let Some(first) = all.next() else { return unsupported(node) };
                // GnuCOBOL takes 2 ** 3 ** 2 as 2 ** 9, and IBM and Micro Focus as 8 ** 2.
                if self.rules.is_exact() && node.is_node_named("factor") {
                    let mut all: Vec<_> = std::iter::once(first).chain(all).collect();
                    let last = all.pop().expect("has the first one");
                    return all.iter().rev().try_fold((self.raw(&last)?, last), |(exponent, node), base| {
                        Ok((self.power(self.raw(base)?, exponent, &node)?, base.clone()))
                    }).map(|(e, _)| e);
                }
                let mut out = self.raw(&first)?;
                for n in all {
                    let right = self.raw(&n)?;
                    out = match n.name().unwrap_or_default() {
                        "add" => binary(Operator::Add, out, right),
                        "subtract" => binary(Operator::Subtract, out, right),
                        "multiply" => binary(Operator::Multiply, out, right),
                        "divide" => binary(Operator::Divide, out, right),
                        // Before `power` makes products of it, which `exact_without_rule` would take.
                        "power" if !self.knows("run.arithmetic") => {
                            return Err(self.unknown_rule("run.arithmetic", self.why_power(), &n));
                        }
                        "power" => self.power(out, right, &n)?,
                        _ => return unsupported(node),
                    };
                }
                Ok(out)
            }
            "bitwiseInclusiveDisjunction" => self.bitwise(node, BitOperator::Or),
            "bitwiseExclusiveDisjunction" => self.bitwise(node, BitOperator::ExclusiveOr),
            "bitwiseConjunction" => self.bitwise(node, BitOperator::And),
            "base" => match nodes(node).as_slice() {
                [sign, atom] if sign.is_node_named("bNOT") => self.bitwise_not(node, atom),
                [_, atom] if crate::bitwise::is_not(atom) => self.two_unary(node),
                [sign, atom] if sign.is_node_named("neg") => Ok(Expression::Negate(Box::new(self.raw(atom)?))),
                [sign, atom] if sign.is_node_named("pos") => self.raw(atom),
                _ => unsupported(node),
            },
            _ => self.computed_of(self.number_value(node)?, node),
        }
    }

    /// IBM computes in floating point if the exponent has decimals, and otherwise
    /// all digits before some are cut off. See "Intermediate results and
    /// arithmetic precision" in the Enterprise COBOL Programming Guide.
    fn power(&self, base: Expression, exponent: Expression, node: &Tree) -> Result<Expression> {
        let literal = match &exponent {
            Expression::Number(n) => Some(*n),
            Expression::Negate(e) => if let Expression::Number(n) = &**e { Some(n.negated()) } else { None },
            _ => None,
        };
        let integer = literal.and_then(Decimal::to_integer);
        let product = |times| (1..times).fold(base.clone(), |out, _| binary(Operator::Multiply, out, base.clone()));
        let is_product = |n: &i128| (1..=MAX_EXPONENT).contains(n);
        if self.rules.precision == Precision::Forty {
            if !is_integer(&exponent) {
                let place = "not supported: an exponent which may not be an integer, as it is not known which digits the power has for Micro Focus";
                return error(node, crate::syntax::refused_point(cobaltite_rules::unspecified::registry().decide("UAR004", &self.program.settings.rules.unspecified), place));
            }
            return Ok(binary(Operator::Power, base, exponent));
        }
        if self.rules.is_exact() {
            return Ok(integer.filter(is_product).map_or_else(|| binary(Operator::Power, base.clone(), exponent), product));
        }
        let no = |what: &str| error(node, format!("not supported: {what}"));
        // OS/VS COBOL: d1 * op2 decimals for an integral literal, dmax for others, whose value it does not tell
        // how to compute (p. 420 of GC26-3857-3).
        if self.rules.precision == Precision::OsVs && !integer.is_some_and(|n| (1..=30).contains(&n)) {
            return no("** with an exponent which is not an integral literal from 1 to 30, with ARITHMETIC\"OSVS\": Appendix D of \
                       IBM VS COBOL for OS/VS (GC26-3857-3, p. 420) gives such a power dmax decimals but does not tell how its \
                       value is computed, which for an exponent with decimals, below 1, or known only when the statement runs (a data-name) \
                       is no product of the base with itself");
        }
        let is_extended = self.rules.precision == Precision::Limited31;
        // "In extended mode, floating-point exponentiations are always evaluated using extended-precision floating-point
        // arithmetic" (Programming Guide of 6.4, SC27-8714-03, p. 800), also F ** 1, checked before it is folded.
        if self.ibm_arith_extend() && (base.is_float() || exponent.is_float()) {
            return no("an exponentiation in floating point with ARITH(EXTEND), which is always evaluated in extended-precision floating point (Enterprise COBOL 6.4 Programming Guide, SC27-8714-03, p. 800)");
        }
        if is_extended && integer.is_none() {
            return no("an exponent which is not an integer literal with ARITH(EXTEND), as it is computed in floating point");
        }
        let is_float = base.is_float() || exponent.is_float() || decimals(&exponent) > 0;
        if let Some(times) = integer {
            if times.abs() > 999_999_999 {
                return no("an exponent with more than nine digits");
            }
            // Multiplied one by one it is the same if no digits are cut off.
            let most = most_digits(&self.rules);
            let is_exact = times != 0 && !computes(&base, &[Operator::Divide, Operator::Power])
                && form_of_power(&base, shape(&mut base.clone(), 0, most), times.abs(), most).is_some();
            if is_extended && !(is_exact && is_product(&times.abs())) {
                return no("a power which has more than 31 digits with ARITH(EXTEND), as it is computed in floating point");
            }
            let power = match times.abs() {
                n if is_product(&n) && (is_float || is_exact) => {
                    self.power_products.set(self.power_products.get() + n as isize - 2);
                    product(n)
                }
                n => binary(Operator::Power, base, Expression::Number(Decimal::new(n, 0))),
            };
            return Ok(if times < 0 { binary(Operator::Divide, Expression::Number(Decimal::new(1, 0)), power) } else { power });
        }
        if computes(&exponent, &[Operator::Divide, Operator::Power]) {
            return no("an exponent with a division or ** in it");
        }
        Ok(binary(Operator::Power, base, exponent))
    }
}

/// LINAGE-COUNTER, with the file or not.
fn linage_counter(node: &Rc<Tree>) -> Option<Rc<Tree>> {
    match node.name()? {
        "qualifiedLinageCounter" => Some(node.clone()),
        "identifier" => linage_counter(nodes(node).first()?),
        _ => None,
    }
}

/// LINE-COUNTER and PAGE-COUNTER, with the report or not.
pub(crate) fn report_counter(node: &Rc<Tree>) -> Option<Rc<Tree>> {
    match node.name()? {
        "qualifiedReportCounter" => Some(node.clone()),
        "identifier" => report_counter(nodes(node).first()?),
        _ => None,
    }
}

pub(crate) fn is_all(subscript: &Rc<Tree>) -> bool {
    upper(subscript) == "ALL"
}

/// Whether the subscripts have a comma right between two digits, as in `A(1,2)`, which the
/// grammar takes as two subscripts: with DECIMAL-POINT IS COMMA and DPC-IN-SUBSCRIPT of Micro
/// Focus it is a decimal point. With a space before or after it, as in `A(1, 2)`, it is not.
fn has_decimal_comma(name: &Rc<Tree>) -> bool {
    let children = name.children();
    let is_digits = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
    (1..children.len().saturating_sub(1)).any(|i| {
        let (Some(comma), Some(before), Some(after)) = (children[i].token(), children[i - 1].end_token(), children[i + 1].start_token()) else {
            return false;
        };
        let touches = |a: &cobaltite_core::data::TokenRef, b: &cobaltite_core::data::TokenRef| {
            a.end().linenumber == b.start().linenumber && a.end().position_in_line + 1 == b.start().position_in_line
        };
        comma.text() == "," && is_digits(before.text()) && is_digits(after.text()) && touches(&before, comma) && touches(comma, &after)
    })
}

/// What is between the quotes, with double ones for single ones in it. `None`
/// if it does not start with one, `Some(None)` if it is not right.
pub(crate) fn unquoted(text: &str) -> Option<Option<String>> {
    let quote = text.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    let inner = text[1..].strip_suffix(quote);
    Some(inner.and_then(|inner| {
        let pieces: Vec<&str> = inner.split(&format!("{quote}{quote}")).collect();
        (!pieces.iter().any(|p| p.contains(quote))).then(|| pieces.join(&quote.to_string()))
    }))
}

/// Something to compute with. `l` decides UAR001 (see [`can_compute_with`]).
pub(crate) fn number_of(rules: &Rules, l: &Lowerer, value: Value, node: &Tree) -> Result<Expression> {
    if let Value::Operand(Operand::Item(p)) = &value {
        can_compute_with(rules, l, p, node)?;
    }
    if rules.precision == Precision::Limited31 && matches!(&value, Value::Expression(Expression::Function(f)) if f.computes_float()) {
        return error(node, format!("not supported: {} with ARITH(EXTEND), {}", upper(node), crate::statements::EXTENDED_FLOATS));
    }
    as_number(value, node)
}

/// [MF] COMP-1 and COMP-2 in the arithmetic of 40 digits of ARITHMETIC"MF" are the point UAR001 of the registry
/// (docs/unspecified-behaviour.md): every intermediate result is in a register of 40 decimal digits (HRLHLPDF603S005),
/// but no page tells which digits such an item gives it or how a result is stored into one, and "floating-point
/// results are, by their nature, inexact" (HRLHLPDF603S005; HRLHLPDF603 of ED 2.3). Refused by default; `unguaranteed`
/// takes the register as it is, with the exact value of the item, cut to 40 digits as every intermediate result is
/// ([`cobaltite_runtime::Forty`]), and a warning for the program.
pub(crate) fn can_compute_with(rules: &Rules, l: &Lowerer, place: &Place, node: &Tree) -> Result<()> {
    if is_floating(place) && rules.precision == Precision::Forty {
        let place = format!("not supported: computing with {}, as it is not known how Micro Focus converts COMP-1 and COMP-2", place.name);
        if let Err(refused) = l.decide("UAR001", &place) {
            return error(node, refused);
        }
    }
    if is_floating(place) && rules.precision == Precision::Limited31 {
        return error(node, format!("not supported: computing with {} with ARITH(EXTEND), {}", place.name, crate::statements::EXTENDED_FLOATS));
    }
    Ok(())
}

pub(crate) fn as_number(value: Value, node: &Tree) -> Result<Expression> {
    match value {
        Value::Expression(e) => Ok(e),
        Value::Operand(Operand::Number(n, _)) => Ok(Expression::Number(n)),
        Value::Operand(Operand::Figurative(Figurative::Zero)) => Ok(Expression::Number(Decimal::ZERO)),
        Value::Operand(Operand::Item(p)) if matches!(&*p.kind, Kind::Number(_) | Kind::Floating(_) | Kind::ExternalFloat(_)) => Ok(Expression::Item(p)),
        Value::Operand(_) | Value::Address(_) => error(node, format!("{} is not a number", upper(node))),
    }
}

/// `form` is to be found by [`shape`].
pub(crate) fn binary(operator: Operator, left: Expression, right: Expression) -> Expression {
    let form = Form { integer: 0, decimals: 0 };
    Expression::Binary { operator, left: Box::new(left), right: Box::new(right), form }
}

/// Whether it has one of these operators in it.
pub(crate) fn computes(e: &Expression, operators: &[Operator]) -> bool {
    match e {
        Expression::Negate(e) => computes(e, operators),
        Expression::Binary { operator, left, right, .. } => {
            operators.contains(operator) || computes(left, operators) || computes(right, operators)
        }
        _ => false,
    }
}

/// Whether the value of an expression is an integer whatever its items hold. What cannot be told is no integer.
fn is_integer(e: &Expression) -> bool {
    match e {
        Expression::Negate(e) => is_integer(e),
        Expression::Binary { operator: Operator::Divide, .. } => false,
        Expression::Binary { operator: Operator::Power, left, right, .. } => is_integer(left) && is_integer(right) && !can_be_negative(right),
        Expression::Binary { left, right, .. } => is_integer(left) && is_integer(right),
        // `decimals` tells none for a COMP-1 or COMP-2 item, which can hold a fraction (HRLHLHCLANU941).
        _ => !has_floating(e) && decimals(e) == 0,
    }
}

/// Whether an expression can be below zero, as far as its operands tell.
fn can_be_negative(e: &Expression) -> bool {
    match e {
        Expression::Number(n) => n.is_negative(),
        Expression::Item(p) => !matches!(&*p.kind, Kind::Number(n) if !n.signed),
        Expression::Binary { operator: Operator::Add | Operator::Multiply | Operator::Power, left, right, .. } => can_be_negative(left) || can_be_negative(right),
        _ => true,
    }
}

/// Makes a product of each power whose exponent is an integer literal from 1 to [`MAX_EXPONENT`]: the same number.
fn multiply_powers(e: &mut Expression) {
    match e {
        Expression::Negate(e) => multiply_powers(e),
        Expression::Binary { operator, left, right, .. } => {
            multiply_powers(left);
            multiply_powers(right);
            let times = match &**right {
                Expression::Number(n) if *operator == Operator::Power => n.to_integer().filter(|n| (1..=MAX_EXPONENT).contains(n)),
                _ => None,
            };
            if let Some(times) = times {
                *e = (1..times).fold((**left).clone(), |out, _| binary(Operator::Multiply, out, (**left).clone()));
            }
        }
        _ => {}
    }
}

/// Whether the value of a position may be no integer.
fn can_have_decimals(e: &Expression) -> bool {
    e.is_float() || has_approximate(e, &mut Vec::new()) || computes(e, &[Operator::Divide, Operator::Power]) || decimals(e) > 0
}

/// The one operand which an expression has without any operator.
fn alone(node: &Rc<Tree>) -> Option<Rc<Tree>> {
    match node.name().unwrap_or_default() {
        "arithmeticExpression" | "nested" | "bitwiseInclusiveDisjunction" | "bitwiseExclusiveDisjunction" | "bitwiseConjunction" | "expression" | "term" | "factor" | "base" => match nodes(node).as_slice() {
            [n] => alone(n),
            _ => None,
        },
        _ => Some(node.clone()),
    }
}

/// [MF] Whether the result of the function is in floating point just where it is no integer.
fn is_floating_with_decimals(f: &NumberCall) -> bool {
    use NumberFunction::*;
    matches!(f.function, Numval { .. } | Maximum | Minimum | Range | Remainder | Sum)
}

/// Whether a COMP-1 or COMP-2 item or a function with an approximate result is computed with. `mixed` gets each
/// function which [`is_floating_with_decimals`].
fn has_approximate(e: &Expression, mixed: &mut Vec<Expression>) -> bool {
    match e {
        Expression::Function(f) if f.function.is_approximate() => true,
        Expression::Function(f) if is_floating_with_decimals(f) => {
            mixed.push(e.clone());
            // The result tells what those in its arguments gave.
            let mut inside = Vec::new();
            f.numbers.iter().any(|n| matches!(n, Given::One(e) if has_approximate(e, &mut inside)))
        }
        // What one of them gives can be one of its arguments, or come from it.
        Expression::Function(f) => f.numbers.iter().filter(|_| f.function.is_mixed()).fold(false, |found, n| {
            matches!(n, Given::One(e) if has_approximate(e, mixed)) || found
        }),
        Expression::Negate(e) => has_approximate(e, mixed),
        Expression::Binary { left, right, .. } => {
            let found = has_approximate(left, mixed);
            has_approximate(right, mixed) || found
        }
        _ => has_floating(e),
    }
}

/// `function` of these numbers.
fn called(function: NumberFunction, numbers: Vec<Expression>, form: Form) -> Expression {
    let numbers = numbers.into_iter().map(Given::One).collect();
    Expression::Function(Box::new(NumberCall { function, text: None, numbers, texts: Vec::new(), form, copies: Vec::new() }))
}

/// [`shape`] for what functions which [`called`] made have as arguments.
fn shape_arguments(e: &mut Expression, most: u32) {
    match e {
        Expression::Function(f) => f.numbers.iter_mut().for_each(|n| {
            if let Given::One(e) = n {
                shape_arguments(e, most);
                shape(e, 0, most);
            }
        }),
        Expression::Negate(e) => shape_arguments(e, most),
        Expression::Binary { left, right, .. } => {
            shape_arguments(left, most);
            shape_arguments(right, most);
        }
        _ => {}
    }
}

pub(crate) fn is_floating(place: &Place) -> bool {
    matches!(&*place.kind, Kind::Floating(_))
}

/// Whether it is computed with COMP-1 or COMP-2 items.
pub(crate) fn has_floating(e: &Expression) -> bool {
    match e {
        Expression::Item(p) => is_floating(p),
        Expression::Float(_) => true,
        Expression::Number(_) | Expression::Value(_) | Expression::Function(_) => false,
        Expression::Negate(e) => has_floating(e),
        Expression::Binary { left, right, .. } => has_floating(left) || has_floating(right),
    }
}

/// Whether a COMP-1 or COMP-2 item is computed with, not counting floating-point literals.
pub(crate) fn has_floating_item(e: &Expression) -> bool {
    match e {
        Expression::Item(p) => is_floating(p),
        Expression::Float(_) | Expression::Number(_) | Expression::Value(_) | Expression::Function(_) => false,
        Expression::Negate(e) => has_floating_item(e),
        Expression::Binary { left, right, .. } => has_floating_item(left) || has_floating_item(right),
    }
}

/// The first item with decimals which is computed with.
fn item_with_decimals(e: &Expression) -> Option<&Place> {
    match e {
        Expression::Item(p) => Some(p).filter(|p| form_of(p).decimals > 0),
        Expression::Negate(e) => item_with_decimals(e),
        Expression::Binary { left, right, .. } => item_with_decimals(left).or_else(|| item_with_decimals(right)),
        _ => None,
    }
}

/// The most decimals of an operand, except for divisors and exponents.
pub(crate) fn decimals(e: &Expression) -> u32 {
    match e {
        Expression::Number(n) => n.scale.max(0) as u32,
        // All of its digits are used.
        Expression::Float(_) => 0,
        Expression::Item(p) => form_of(p).decimals,
        Expression::Value(form) => form.decimals,
        Expression::Function(f) => f.form.decimals,
        Expression::Negate(e) => decimals(e),
        Expression::Binary { operator: Operator::Divide | Operator::Power, left, .. } => decimals(left),
        Expression::Binary { left, right, .. } => decimals(left).max(decimals(right)),
    }
}

thread_local! {
    /// Whether binary items can hold more than their PICTURE in the programs which are lowered: see [`fill_binaries`].
    static FILLS_BINARIES: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Tells for the programs of a source which are lowered next whether Pro*COBOL gives COMP cut to its PICTURE a number which only
/// its bytes hold (the point USQ097 at `unguaranteed`): intermediate results then have the digits of COMP-5, or one of
/// IBM would be too large for those of the PICTURE.
pub(crate) fn fill_binaries(does: bool) {
    FILLS_BINARIES.set(does);
}

fn form_of(place: &Place) -> Form {
    match &*place.kind {
        Kind::Number(n) if n.repr == Repr::Binary && FILLS_BINARIES.get() => cobaltite_runtime::Number { repr: Repr::Native { is_little: false }, ..*n }.form(),
        Kind::Number(n) => n.form(),
        // All of its digits are used.
        Kind::Floating(_) => Form { integer: 0, decimals: 0 },
        _ => unreachable!("only made of numbers"),
    }
}

/// Of a power by a literal, if it has all digits. Only IBM has limits for it.
fn form_of_power(base: &Expression, form: Form, times: i128, most: u32) -> Option<Form> {
    let times = u32::try_from(times).ok().filter(|n| (1..=most).contains(n))?;
    let decimals = form.decimals * times;
    let integer = match base {
        // As many as the result has.
        Expression::Number(n) => {
            let value = (n.value.unsigned_abs() as f64).log10() - n.scale as f64;
            (value * times as f64 + 1e-9).floor().max(-1.0) as u32 + 1
        }
        _ => form.integer * times,
    };
    let is_odd = (form.integer + form.decimals) % 2 == 1;
    let digits = integer + decimals;
    let has_all = digits < most || digits == most && (is_odd || times == 1);
    has_all.then_some(Form { integer, decimals })
}

/// Decides on the precision of every intermediate result, with at most as many digits
/// as `most`.
/// The most digits which a result can have where `run.arithmetic` is not known.
const DIGITS_WITHOUT_RULE: u32 = 30;
/// Why a division needs the rule.
pub(crate) const DIVIDES: &str = "it divides, and the decimals of a quotient are not known";

/// Where `run.arithmetic` is not known: whether each operation of `e` only adds, subtracts or
/// multiplies, with at most 30 digits in its result. Every value of the rule then computes `e` exactly,
/// as [`shape`] cuts nothing of it. For RM/COBOL, which guarantees 36 digits (User's Guide, second
/// edition, p. 448) but tells neither how many decimals a quotient keeps nor how intermediate results
/// beyond them are cut (Language Reference Manual, second edition, pp. 200-205, 292), such an
/// expression is all which is known. Otherwise what it does, for the message; `power` is that for one which raises to a power.
fn exact_without_rule(e: &Expression, power: &'static str) -> std::result::Result<Form, &'static str> {
    let form = match e {
        Expression::Number(_) | Expression::Item(_) | Expression::Value(_) => shape(&mut e.clone(), 0, cobaltite_runtime::MAX_DIGITS),
        Expression::Float(_) => return Err("it is in floating point"),
        Expression::Function(_) => return Err("it has a function"),
        Expression::Negate(inner) => exact_without_rule(inner, power)?,
        Expression::Binary { operator, left, right, .. } => {
            let (a, b) = (exact_without_rule(left, power)?, exact_without_rule(right, power)?);
            match operator {
                Operator::Add | Operator::Subtract => Form { integer: a.integer.max(b.integer) + 1, decimals: a.decimals.max(b.decimals) },
                Operator::Multiply => Form { integer: a.integer + b.integer, decimals: a.decimals + b.decimals },
                Operator::Divide => return Err(DIVIDES),
                Operator::Power => return Err(power),
            }
        }
    };
    match form.integer + form.decimals {
        n if n > DIGITS_WITHOUT_RULE => Err("a result can have more than 30 digits, and how these are cut is not known"),
        _ => Ok(form),
    }
}

pub(crate) fn shape(e: &mut Expression, wanted: u32, most: u32) -> Form {
    match e {
        Expression::Number(n) => {
            let digits = n.value.unsigned_abs().to_string().len() as i32;
            Form { integer: (digits - n.scale).max(0) as u32, decimals: n.scale.max(0) as u32 }
        }
        Expression::Float(_) => Form { integer: 0, decimals: 0 },
        Expression::Item(p) => form_of(p),
        Expression::Value(form) => *form,
        Expression::Function(f) => f.form,
        Expression::Negate(e) => shape(e, wanted, most),
        Expression::Binary { operator, left, right, form } => {
            let (a, b) = (shape(left, wanted, most), shape(right, wanted, most));
            *form = match operator {
                Operator::Add | Operator::Subtract => Form::of_sum(a, b, wanted, most),
                Operator::Multiply => Form::of_product(a, b, wanted, most),
                Operator::Divide => Form::of_quotient(a, b, wanted, most),
                Operator::Power => {
                    let times = if let Expression::Number(n) = &**right { n.to_integer() } else { None };
                    let exact = times.and_then(|n| form_of_power(left, a, n, most));
                    let decimals = wanted.min(most);
                    exact.unwrap_or(Form { integer: most - decimals, decimals })
                }
            };
            *form
        }
    }
}
