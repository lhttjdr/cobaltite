//! What ACCEPT and DISPLAY on the screen do, as a program has them: the interpreter with the
//! places and expressions of its programs, and a compiled program with what its code finds for
//! them. `cobaltite_description::screens` executes them for both.

use serde::{Deserialize, Serialize};

use super::FieldOptions;

/// The kinds of what the statements have: those of a program, or what the code of a compiled
/// one gives for them.
pub trait Parts {
    /// What DISPLAY shows: an item, a literal or a figurative constant.
    type Text: Clone + std::fmt::Debug;
    /// A number which is used.
    type Number: Clone + std::fmt::Debug;
    /// An item which is used or set.
    type Item: Clone + std::fmt::Debug;
}

/// What one operand of DISPLAY does, or all of ACCEPT.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(bound(serialize = "P::Text: Serialize, P::Number: Serialize, P::Item: Serialize", deserialize = "P::Text: Deserialize<'de>, P::Number: Deserialize<'de>, P::Item: Deserialize<'de>"))]
pub struct Showing<P: Parts> {
    pub at: Corner<P>,
    pub pieces: Vec<Piece<P>>,
}

/// Where it starts.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(bound(serialize = "P::Number: Serialize, P::Item: Serialize", deserialize = "P::Number: Deserialize<'de>, P::Item: Deserialize<'de>"))]
pub enum Corner<P: Parts> {
    /// The upper left corner.
    First,
    /// Where the cursor is, for MS of Micro Focus.
    Cursor,
    /// Where the operand before it in the same statement ended.
    Behind,
    /// An item with the line in its first half, and the column in the other one.
    Packed(P::Item),
    /// The line and the column, see [`super::Screen::place`].
    Numbers(P::Number, P::Number),
}

/// An item on the screen, or something else which happens at a place.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(bound(serialize = "P::Text: Serialize, P::Number: Serialize, P::Item: Serialize", deserialize = "P::Text: Deserialize<'de>, P::Number: Deserialize<'de>, P::Item: Deserialize<'de>"))]
pub struct Piece<P: Parts> {
    pub spot: Spot<P>,
    /// How many columns it takes, for what is placed by its end. Only if it is in a
    /// [`Spot::Grid`].
    pub size: usize,
    pub what: What<P>,
    pub colours: Colours<P>,
    pub blank: Option<Blank>,
    pub erase: Option<Erase>,
    pub has_bell: bool,
    /// The item of the CONTROL clause, whose words change those of the clauses
    /// when the item is shown or typed (HRLHLHPDF509).
    pub control: Option<P::Item>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(bound(serialize = "P::Number: Serialize", deserialize = "P::Number: Deserialize<'de>"))]
pub enum Spot<P: Parts> {
    /// So many columns after the start.
    Offset(usize),
    /// By the clauses of the SCREEN SECTION. Without `line` it is the current one,
    /// and without both it is right behind the item before.
    Grid { line: Option<Step<P>>, column: Option<Step<P>> },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(bound(serialize = "P::Number: Serialize", deserialize = "P::Number: Deserialize<'de>"))]
pub enum Step<P: Parts> {
    To(P::Number),
    /// From the end of the item before.
    By(P::Number),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(bound(serialize = "P::Text: Serialize, P::Number: Serialize, P::Item: Serialize", deserialize = "P::Text: Deserialize<'de>, P::Number: Deserialize<'de>, P::Item: Deserialize<'de>"))]
pub enum What<P: Parts> {
    /// It only has a place.
    Nothing,
    /// With a size it is cut off or filled with spaces; a figurative constant is
    /// repeated.
    Text { from: P::Text, size: Option<P::Number> },
    ClearToEnd,
    ClearToEndOfLine,
    ClearAll,
    /// What is typed.
    Field(Box<Input<P>>),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(bound(serialize = "P::Item: Serialize", deserialize = "P::Item: Deserialize<'de>"))]
pub struct Input<P: Parts> {
    /// What is edited.
    pub place: P::Item,
    /// For an item of the SCREEN SECTION: what gets it if something was typed.
    pub to: Vec<P::Item>,
    pub options: FieldOptions,
}

/// Those which are not told are as they were there, or in the SCREEN SECTION as
/// after BLANK SCREEN.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(bound(serialize = "P::Number: Serialize", deserialize = "P::Number: Deserialize<'de>"))]
pub struct Colours<P: Parts> {
    /// A literal can be up to 15. That of an item is taken modulo 8.
    pub foreground: Option<P::Number>,
    pub background: Option<P::Number>,
    pub is_bright: Option<bool>,
    pub blinks: bool,
    pub is_reverse: bool,
    pub is_underlined: bool,
}

impl<P: Parts> Default for Colours<P> {
    fn default() -> Self {
        Colours { foreground: None, background: None, is_bright: None, blinks: false, is_reverse: false, is_underlined: false }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Blank {
    Screen,
    Line,
}

/// Up to the end of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Erase {
    Screen,
    Line,
}

/// ACCEPT. Fails if it was ended by a key for that.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(bound(serialize = "P::Text: Serialize, P::Number: Serialize, P::Item: Serialize", deserialize = "P::Text: Deserialize<'de>, P::Number: Deserialize<'de>, P::Item: Deserialize<'de>"))]
pub struct Form<P: Parts> {
    pub fields: Showing<P>,
    /// CRT STATUS
    pub status: Option<P::Item>,
    /// CURSOR
    pub cursor: Option<P::Item>,
    pub comma_is_point: bool,
    /// Seconds for GnuCOBOL; for Micro Focus the hundredths of a second of BEFORE TIME of the
    /// window syntax (BKUIUIWNSYS003F001), until something is typed.
    pub timeout: Option<P::Number>,
}

/// A routine of the runtime system for the screen and the keyboard, which is called by a
/// number, or a statement of the window syntax of ACUCOBOL-GT (BKUIUIWNSYS003F002, F003).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(bound(serialize = "P::Number: Serialize, P::Item: Serialize", deserialize = "P::Number: Deserialize<'de>, P::Item: Deserialize<'de>"))]
pub enum ScreenCall<P: Parts> {
    /// X"AF" with the function 1: switches some keys on or off.
    Keys { function: P::Item, group: P::Item },
    /// DISPLAY WINDOW.
    Window(Box<Window<P>>),
    /// CLOSE WINDOW, with the item which POP-UP AREA filled.
    CloseWindow { area: P::Item },
}

/// DISPLAY WINDOW: a part of the screen which is then the screen of ACCEPT and DISPLAY with a
/// position. Without a number the edge of the screen is taken, as with zero.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(bound(serialize = "P::Number: Serialize, P::Item: Serialize", deserialize = "P::Number: Deserialize<'de>, P::Item: Deserialize<'de>"))]
pub struct Window<P: Parts> {
    pub line: Option<P::Number>,
    pub column: Option<P::Number>,
    /// SIZE
    pub columns: Option<P::Number>,
    pub lines: Option<P::Number>,
    pub erases: bool,
    pub is_reversed: bool,
    /// POP-UP AREA
    pub area: Option<P::Item>,
}
