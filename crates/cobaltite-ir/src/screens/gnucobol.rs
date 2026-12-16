//! ACCEPT and DISPLAY on the screen, and the SCREEN SECTION, as GnuCOBOL 3.2 has them, as
//! `tools/screens` measured them with cobc. What was not measured, and what cobc does
//! wrong, is refused here, or by the interpreter where it depends on what is typed.

use super::*;

/// What phrases of ACCEPT and DISPLAY, and clauses of the SCREEN SECTION, do in this
/// statement or entry.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Usage {
    Display,
    Accept,
    Screen,
}

fn has_screen_statements(node: &Rc<Tree>) -> bool {
    node.children().iter().any(|c| matches!(c.name(), Some("displayStatement" | "acceptStatement")) || has_screen_statements(c))
}

impl Lowerer<'_> {
    /// One of the phrases after WITH, or a clause of the SCREEN SECTION, as cobc has it.
    fn option_for_gnucobol(&self, n: &Rc<Tree>, o: &mut Options, usage: Usage) -> Result<()> {
        let text = upper(n);
        let refused = |why: &str| error(n, format!("not supported: {text} {why}"));
        match n.name().unwrap_or_default() {
            "linePhrase" if text == "OVERLINE" => {}
            "linePhrase" if text == "LEFTLINE" && usage == Usage::Accept => {}
            "linePhrase" if text == "LEFTLINE" => return refused("here, as cobc does not take it"),
            "tabPhrase" if usage == Usage::Accept => {}
            "beepPhrase" if text.starts_with("NO") => {}
            "securePhrase" if text == "SECURE" => o.field.is_secure = true,
            "securePhrase" if usage == Usage::Accept => o.field.is_hidden = true,
            "securePhrase" => return refused("in the SCREEN SECTION, as cobc then shows what was typed"),
            "updatePhrase" if text == "UPDATE" => o.field.updates = true,
            "updatePhrase" if text == "NO UPDATE" && usage == Usage::Accept => {}
            "promptPhrase" | "capitalizationPhrase" if usage == Usage::Screen => return refused("in the SCREEN SECTION, which cobc does not take"),
            "promptPhrase" => match &nodes(n)[..] {
                [] => o.field.prompt = Some(b'_'),
                [c] => match self.operand(c)? {
                    Operand::Text(t) if t.len() == 1 && (b' '..=b'~').contains(&t[0]) => o.field.prompt = Some(t[0]),
                    _ => return refused("with other than one character which is shown as it is"),
                },
                _ => return unsupported(n),
            },
            "foregroundPhrase" | "foregroundColorClause" => o.colours.foreground = Some(self.colour_for_gnucobol(n)?),
            "backgroundPhrase" | "backgroundColorClause" => o.colours.background = Some(self.colour_for_gnucobol(n)?),
            "erasePhrase" if usage == Usage::Accept => return refused("in ACCEPT, which cobc does not take"),
            "erasePhrase" | "eraseClause" => {
                o.erase = Some(match text.split_whitespace().last() {
                    Some("EOL" | "LINE") if text != "ERASE" => Erase::Line,
                    Some("EOS" | "SCREEN") if text != "ERASE" => Erase::Screen,
                    _ => return refused("without what is erased, which does nothing that is known"),
                });
            }
            "sizePhrase" if usage == Usage::Accept => match self.raw(&only(n)?)? {
                Expression::Number(d) if d.scale == 0 && (1..MAX_SIZE as i128).contains(&d.value) => o.field.size = Some(d.value as usize),
                _ => return refused("with other than an integer literal from 1 on"),
            },
            "sizePhrase" if usage == Usage::Screen => return refused("in the SCREEN SECTION"),
            "autoPhrase" | "autoClause" | "requiredPhrase" | "requiredClause" | "fullPhrase" | "fullClause" | "capitalizationPhrase"
                if usage == Usage::Display => {}
            "autoPhrase" | "autoClause" | "beepPhrase" | "bellClause" | "blinkPhrase" | "blinkClause" | "reversePhrase" | "reverseVideoClause"
            | "underlineClause" | "linePhrase" | "highPhrase" | "lowPhrase" | "highlightClause" | "secureClause" | "requiredPhrase"
            | "requiredClause" | "fullPhrase" | "fullClause" | "capitalizationPhrase" | "blankClause" | "sizePhrase" => self.option(n, o)?,
            "blankPhrase" if usage == Usage::Accept => return refused("in ACCEPT, which cobc does not take"),
            "blankPhrase" => self.option(n, o)?,
            _ => return refused("for GnuCOBOL, as what cobc does with it was not measured"),
        }
        Ok(())
    }

    /// Clauses of the SCREEN SECTION.
    pub(super) fn screen_option_for_gnucobol(&self, n: &Rc<Tree>, o: &mut Options) -> Result<()> {
        self.option_for_gnucobol(n, o, Usage::Screen)
    }

    fn options_for_gnucobol(&self, e: &Entry) -> Result<Options> {
        let mut out = Options::default();
        e.options.iter().try_for_each(|n| self.option_for_gnucobol(n, &mut out, Usage::Screen))?;
        Ok(out)
    }

    /// Any number: those from 8 to 15 are other colours, and larger ones are as if there were none.
    fn colour_for_gnucobol(&self, n: &Rc<Tree>) -> Result<Expression> {
        super::refuse_short_colour(n)?;
        let what = only(n)?;
        match self.raw(&what)? {
            Expression::Number(n) if n.scale != 0 || n.value < 0 => error(&what, "a colour has to be an integer from 0 on"),
            e @ (Expression::Number(_) | Expression::Item(_)) => Ok(e),
            _ => unsupported(n),
        }
    }

    /// A line without a column is in its first column, and a column without a line is in
    /// the first line.
    fn corner_for_gnucobol(&self, n: &Rc<Tree>) -> Result<Corner> {
        let of = |names: [&str; 2]| -> Result<(Option<Expression>, Option<Expression>)> {
            let one = |name: &str| n.child_named(name).map(|n| self.coordinate(&n)).transpose();
            Ok((one(names[0])?, one(names[1])?))
        };
        let (line, column) = match n.name().unwrap_or_default() {
            "dtAtPositioning" => {
                let corner = self.packed(&only(n)?)?;
                if let Corner::Packed(p) = &corner {
                    if !matches!(&*p.kind, Kind::Number(_)) {
                        return error(n, format!("{} has to be a number for a position", p.name));
                    }
                }
                return Ok(corner);
            }
            "dtLineColPositioning" => of(["dtLinePos", "dtColPos"])?,
            "positionSpecification" => of(["lin", "col"])?,
            _ => return unsupported(n),
        };
        match (line, column) {
            (None, None) => unsupported(n),
            (line, column) => Ok(Corner::Numbers(line.unwrap_or(number(1)), column.unwrap_or(number(1)))),
        }
    }

    // -- DISPLAY -------------------------------------------------------------

    pub(super) fn display_for_gnucobol(&mut self, s: &Rc<Tree>) -> Result<bool> {
        if !self.is_for_screen(s, true)? {
            return Ok(false);
        }
        // The operands, each with what is before and after it.
        let mut all: Vec<Vec<Part>> = Vec::new();
        let mut has_position = false;
        for p in parts(s) {
            let starts = match &p {
                Part::Word(w) if w == "DISPLAY" => continue,
                Part::Word(w) => w == "ERASE",
                Part::Node(n) => match n.name().unwrap_or_default() {
                    "end" => continue,
                    "notOnException" if self.taken.iter().any(|t| Rc::ptr_eq(t, n)) => continue,
                    "uponClause" if self.device(&only(n)?)? == "CRT" => continue,
                    "uponClause" => return error(n, "not supported: this device for the screen of GnuCOBOL"),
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
            let (mut at, mut options, mut shown, mut has_options) = (None, Options::default(), None, false);
            for p in &operand {
                match p {
                    Part::Word(w) if w == "WITH" => {}
                    Part::Node(n) if matches!(n.name(), Some("identifier" | "literal")) => shown = Some(n.clone()),
                    Part::Node(n) if n.is_node_named("screenEntryPhrase") => {
                        self.option_for_gnucobol(&only(n)?, &mut options, Usage::Display)?;
                        has_options = true;
                    }
                    Part::Node(n) if matches!(n.name(), Some("positionSpecification" | "dtAtPositioning" | "dtLineColPositioning")) && at.is_none() => {
                        at = Some(self.corner_for_gnucobol(n)?);
                    }
                    _ => return error(s, "not supported: this DISPLAY for the screen of GnuCOBOL"),
                }
            }
            let Some(shown) = shown else { return error(s, "not supported: DISPLAY ERASE alone, which does nothing that is known") };
            let (at, pieces) = match self.screen_item(&shown)?.is_some() {
                true if has_options => return error(s, "not supported: options for an item of the SCREEN SECTION in DISPLAY, which cobc does not use"),
                true => (at.unwrap_or(Corner::First), self.shown_screen_for_gnucobol(&shown, s)?),
                // The first goes where the last DISPLAY ended, and the others behind the one before.
                false => (at.unwrap_or(if out.is_empty() { Corner::Numbers(number(0), number(0)) } else { Corner::Behind }), self.shown_for_gnucobol(&shown, &options)?),
            };
            out.push(Showing { at, pieces });
        }
        self.add(Operation::DisplayOnScreen(out), s);
        Ok(true)
    }

    fn shown_for_gnucobol(&self, n: &Rc<Tree>, options: &Options) -> Result<Vec<Piece>> {
        let size = options.size.clone();
        let one = |from: Operand| Ok(vec![piece(Spot::Offset(0), What::Text { from, size: size.clone() }, options)]);
        let text = |t: &[u8]| one(Operand::Text(t.to_vec()));
        match self.value(n)? {
            Value::Expression(_) => error(n, "not supported: a function which gives a number, on the screen"),
            Value::Operand(Operand::Item(place)) => {
                match &*place.kind {
                    Kind::Text | Kind::RightText | Kind::Edited(_) => {}
                    Kind::Number(x) if matches!(x.repr, Repr::Zoned(_)) => {}
                    _ => return error(n, format!("not supported: {} on the screen, as cobc shows the bytes it has", place.name)),
                }
                if place.size > MAX_SIZE {
                    return error(n, format!("{} has more than {MAX_SIZE} bytes, which cannot be on the screen", place.name));
                }
                one(Operand::Item(place))
            }
            Value::Operand(Operand::Figurative(f)) => match f {
                Figurative::Space => text(b" "),
                Figurative::LowValue if size.is_none() => Ok(vec![piece(Spot::Offset(0), What::Nothing, options)]),
                Figurative::Zero if size.is_none() => text(b"0"),
                Figurative::Quote if size.is_none() => text(b"\""),
                f @ Figurative::All(_) => one(Operand::Figurative(f)),
                _ => error(n, "not supported: this figurative constant on the screen"),
            },
            Value::Operand(Operand::Number(..)) if self.length_of(n).is_some() => one(self.shown_literal(n)?),
            // As it is written, but without the decimal point.
            Value::Operand(Operand::Number(..)) => {
                let point = if self.program.pictures.decimal_point_is_comma { ',' } else { '.' };
                text(text_of(n).replace(point, "").as_bytes())
            }
            Value::Operand(from @ (Operand::Text(_) | Operand::Function(_))) => one(from),
            _ => error(n, "not supported: this on the screen of GnuCOBOL"),
        }
    }

    // -- ACCEPT --------------------------------------------------------------

    pub(super) fn accept_for_gnucobol(&mut self, phrase: &Rc<Tree>, s: &Rc<Tree>, context: Context) -> Result<bool> {
        if !phrase.is_node_named("acceptScreenFormat") || !self.is_for_screen(phrase, false)? {
            return Ok(false);
        }
        let (mut at, mut options, mut target, mut has_options) = (None, Options::default(), None, false);
        let (mut timeout, mut has_timeout) = (None, false);
        for p in parts(phrase) {
            match p {
                Part::Word(w) if matches!(w.as_str(), "WITH" | "FROM" | "CRT") => {}
                Part::Word(w) if w == "OMITTED" => return error(s, "not supported: ACCEPT OMITTED, as it is not known what cobc does with it"),
                Part::Node(n) => match n.name().unwrap_or_default() {
                    "identifier" => target = Some(n),
                    "onException" | "notOnException" | "onEscape" | "notOnEscape" => {
                        if has_screen_statements(&n) {
                            return error(&n, "not supported: ACCEPT or DISPLAY after ON EXCEPTION of an ACCEPT for the screen, as cobc then does other things");
                        }
                    }
                    "screenEntryPhrase" => {
                        let option = only(&n)?;
                        match option.name().unwrap_or_default() {
                            "timeoutPhrase" => (timeout, has_timeout) = (Some(self.raw(&only(&option)?)?), true),
                            "timePhrase" => return error(&n, "not supported: BEFORE TIME, as it is not known in which unit it is"),
                            _ => {
                                self.option_for_gnucobol(&option, &mut options, Usage::Accept)?;
                                has_options = true;
                            }
                        }
                    }
                    "positionSpecification" | "dtAtPositioning" | "dtLineColPositioning" if at.is_none() => at = Some(self.corner_for_gnucobol(&n)?),
                    _ => return error(s, "not supported: this ACCEPT for the screen of GnuCOBOL"),
                },
                _ => return unsupported(s),
            }
        }
        if let Some(Expression::Number(d)) = &timeout {
            if d.scale != 0 || d.value <= 0 {
                return error(s, "TIMEOUT has to be an integer from 1 on");
            }
        }
        let Some(target) = target else { return unsupported(s) };
        let pieces = match self.screen_item(&target)?.is_some() {
            true if has_options => {
                return error(s, "not supported: options for an item of the SCREEN SECTION in ACCEPT, as cobc does not use some of them");
            }
            true => self.typed_screen_for_gnucobol(&target)?,
            // Then it is not on the screen, until the screen is used.
            false if at.is_none() && !has_options && !has_timeout => {
                let to = self.changed(&target)?;
                if !matches!(&*to.kind, Kind::Text | Kind::RightText) || phrase.has_child("onException") || phrase.has_child("notOnException") {
                    return error(s, "not supported: this ACCEPT without a position for GnuCOBOL");
                }
                self.add(Operation::Accept { to, from: crate::Input::Line }, s);
                return Ok(true);
            }
            false if at.is_none() => return error(s, "not supported: ACCEPT with options but without a position, which crashes cobc"),
            false => {
                let place = self.changed(&target)?;
                self.can_type_for_gnucobol(&place, &options.field, &target)?;
                let field = Input { place, to: Vec::new(), options: options.field };
                vec![piece(Spot::Offset(0), What::Field(Box::new(field)), &options)]
            }
        };
        let form = Form {
            fields: Showing { at: at.unwrap_or(Corner::First), pieces },
            status: self.special_item("crtStatusIs", &[3, 4])?,
            cursor: self.special_item("cursorIs", &[4, 6])?,
            comma_is_point: self.program.pictures.decimal_point_is_comma,
            timeout,
        };
        self.add(Operation::AcceptOnScreen(Box::new(form)), s);
        let failed = if phrase.has_child("onEscape") { "onEscape" } else { "onException" };
        let succeeded = if phrase.has_child("notOnEscape") { "notOnEscape" } else { "notOnException" };
        self.exceptions(phrase, failed, succeeded, s, context);
        Ok(true)
    }

    /// For an item which is not of the SCREEN SECTION.
    fn can_type_for_gnucobol(&self, place: &Place, o: &FieldOptions, node: &Rc<Tree>) -> Result<()> {
        let refused = |why: &str| error(node, format!("not supported: ACCEPT for {} on the screen, {why}", place.name));
        let is_text = match &*place.kind {
            Kind::Text => true,
            Kind::RightText if o.size.is_none() => true,
            Kind::Edited(e) if !e.is_numeric => true,
            Kind::Edited(e) if e.blank_when_zero() && o.updates => return refused("as it is not known what cobc does with BLANK WHEN ZERO then"),
            Kind::Edited(_) => false,
            Kind::Number(n) if matches!(n.repr, Repr::Zoned(SignPlace::First | SignPlace::Last)) && (0..=n.digits as i32).contains(&n.scale) => {
                if o.updates && o.size.is_some() {
                    return refused("as it is not known what cobc shows with UPDATE and SIZE");
                }
                false
            }
            _ => return refused("as cobc does not edit such items as characters"),
        };
        if !is_text && (o.is_secure || o.is_hidden || o.is_upper.is_some()) {
            return refused("as it is not known what SECURE, NO ECHO, UPPER and LOWER do with numbers");
        }
        if place.size > MAX_SIZE {
            return refused("as it is too long");
        }
        Ok(())
    }

    // -- SCREEN SECTION ------------------------------------------------------

    /// `05 USING A`, without a PICTURE, is like the item.
    pub(super) fn like_item_for_gnucobol(&mut self, node: &Rc<Tree>, item: &Rc<Tree>, from: Option<Rc<Tree>>, to: Option<Rc<Tree>>) -> Result<(usize, Content)> {
        let Operand::Item(like) = self.operand(item)? else { return error(node, "an item of the screen with FROM a literal needs a PICTURE") };
        if like.varies() || !matches!(&*like.kind, Kind::Text | Kind::RightText | Kind::Edited(_) | Kind::Number(_)) {
            return error(node, format!("not supported: an item of the screen like {}", like.name));
        }
        let name = node.child_named("screenName").map_or("(screen)".into(), |n| upper(&n));
        let place = Place { kind: like.kind.clone(), ..self.temporary(&name, like.size) };
        Ok((like.size, Content::Work { place, from, to }))
    }

    /// `05 PIC X(5) VALUE 'c'` shows the value with spaces up to the size.
    pub(super) fn value_with_picture_for_gnucobol(&self, node: &Rc<Tree>, literal: &Rc<Tree>) -> Result<(usize, Content)> {
        let picture = self.picture(node)?.expect("it has the clause");
        match (picture.category, self.operand(literal)?) {
            (Category::Alphanumeric | Category::Alphabetic, Operand::Text(mut t)) => {
                t.resize(picture.positions as usize, b' ');
                Ok((t.len(), Content::Text(Operand::Text(t))))
            }
            _ => error(literal, "not supported: VALUE with a PICTURE which is not alphanumeric, for an item of the screen"),
        }
    }

    /// The pieces of an entry, as DISPLAY shows it.
    fn shown_entry(&self, e: &Entry, options: &Options) -> Result<Piece> {
        let what = match &e.content {
            Content::Nothing => What::Nothing,
            Content::Text(t) => What::Text { from: t.clone(), size: None },
            Content::Work { .. } if options.field.is_secure => What::Text { from: Operand::Text(vec![b'*'; e.size]), size: None },
            Content::Work { place, .. } => What::Text { from: Operand::Item(place.clone()), size: None },
        };
        Ok(Piece { size: e.size, ..piece(self.spot(e)?, what, options) })
    }

    /// First all items get what FROM and USING have.
    fn fill_screen(&mut self, range: Range<usize>, s: &Rc<Tree>) -> Result<()> {
        let mut moves = Vec::new();
        for e in &self.screens[range] {
            let Content::Work { place, from: Some(n), .. } = &e.content else { continue };
            let from = self.operand(n)?;
            check_move(&from, &place.name, &place.kind, &e.node)?;
            moves.push(Operation::Move { from, to: vec![place.clone()] });
        }
        moves.into_iter().for_each(|m| self.add(m, s));
        Ok(())
    }

    fn shown_screen_for_gnucobol(&mut self, node: &Rc<Tree>, s: &Rc<Tree>) -> Result<Vec<Piece>> {
        let (record, shown) = self.record_of_screen(node)?;
        self.fill_screen(shown.clone(), s)?;
        let (mut out, mut bells) = (Vec::new(), 0);
        for i in record {
            let e = &self.screens[i];
            if !shown.contains(&i) {
                out.push(Piece { size: e.size, ..piece(self.spot(e)?, What::Nothing, &Options::default()) });
                continue;
            }
            let options = self.options_for_gnucobol(e)?;
            bells += options.has_bell as usize;
            out.push(self.shown_entry(e, &options)?);
        }
        match bells {
            0 | 1 => Ok(out),
            _ => error(node, "not supported: a screen with more than one BELL, as it is not known how often cobc rings then"),
        }
    }

    fn typed_screen_for_gnucobol(&mut self, node: &Rc<Tree>) -> Result<Vec<Piece>> {
        let (record, typed) = self.record_of_screen(node)?;
        self.fill_screen(typed.clone(), node)?;
        let mut out = Vec::new();
        for i in record {
            let e = &self.screens[i];
            if !typed.contains(&i) {
                out.push(Piece { size: e.size, ..piece(self.spot(e)?, What::Nothing, &Options::default()) });
                continue;
            }
            let options = self.options_for_gnucobol(e)?;
            if options.has_bell {
                return error(&e.node, "not supported: BELL in a screen which is accepted, as it is not known how often cobc rings then");
            }
            let Content::Work { place, to: Some(to), .. } = &e.content else {
                out.push(self.shown_entry(e, &options)?);
                continue;
            };
            let refused = |why: &str| error(&e.node, format!("not supported: {why}, for an item of the screen which is typed into"));
            match &*place.kind {
                Kind::Text | Kind::RightText => {}
                Kind::Edited(x) if !x.is_numeric => {}
                Kind::Number(n) if matches!(n.repr, Repr::Zoned(_)) && (0..=n.digits as i32).contains(&n.scale) => {
                    if options.field.has_to_be_full {
                        return refused("FULL for a number, as it was not measured");
                    }
                }
                _ => return refused("a picture other than an alphanumeric one or one with digits only, as it is not known well enough how cobc checks and stores what is typed then"),
            }
            if options.blank.is_some() || options.erase.is_some() {
                return refused("BLANK and ERASE, as it is not known what cobc does with them then");
            }
            let target = self.changed(to)?;
            check_move(&Operand::Item(place.clone()), &target.name, &target.kind, &e.node)?;
            let field = Input { place: place.clone(), to: vec![target], options: options.field };
            out.push(Piece { size: e.size, ..piece(self.spot(e)?, What::Field(Box::new(field)), &options) });
        }
        Ok(out)
    }
}
