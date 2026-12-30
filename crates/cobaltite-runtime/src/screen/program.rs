//! What ACCEPT and DISPLAY on the screen do, as a program has them: the interpreter with the
//! places and expressions of its programs, and a compiled program with what its code finds for
//! them. `cobaltite_description::screens` executes them for both.

use cobaltite_rules::unspecified::{registry, Decision, Level, Point, Policy};
use serde::{Deserialize, Serialize};

use super::FieldOptions;

/// The points of behaviour no manual settles which statements on the screen can reach while they
/// run, by the code of the registry (crates/cobaltite-rules/unspecified/screens.toml,
/// docs/unspecified-behaviour.md). The others are decided when the statement is lowered.
pub const RUNNING: &[&str] = &[
    "USC003", "USC004", "USC005", "USC030", "USC031", "USC032", "USC033", "USC034", "USC035", "USC036", "USC037", "USC038", "USC039",
    "USC040", "USC041", "USC042", "USC043", "USC044", "USC045", "USC046", "USC047", "USC049", "USC050", "USC053", "USC054",
];

/// The levels of the points of [`RUNNING`] under the policy of the source file of a statement, as
/// they were resolved when it was lowered: a point reached while running takes the policy of the
/// source file of the statement which reaches it (docs/unspecified-behaviour.md, "Configuration").
/// Only levels other than the default of the point are kept, by code, so that a program under the default policy
/// carries nothing, and a `refuse` which was chosen for a point with another default is not lost.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Levels(pub Vec<(String, String)>);

impl Levels {
    pub fn of(policy: &Policy) -> Levels {
        Levels::of_points(RUNNING.iter().filter_map(|c| registry().point(c)), policy)
    }

    fn of_points<'p>(points: impl Iterator<Item = &'p Point>, policy: &Policy) -> Levels {
        Levels(points.map(|p| (p, policy.level_of(&p.code, Some(p)))).filter(|(p, l)| *l != p.default).map(|(p, l)| (p.code.clone(), l.name().to_string())).collect())
    }

    /// A policy which gives each point of [`RUNNING`] the level it had.
    pub fn policy(&self) -> Policy {
        let mut policy = Policy::default();
        for (code, level) in &self.0 {
            // Written by `of` only, so the level is one.
            policy.project.rules.insert(code.clone(), Level::of(level).unwrap_or_default());
        }
        policy
    }
}

/// The text with which a statement on the screen stops at a point of behaviour no manual settles:
/// that of the place, with what the registry adds (the code, what was searched, the levels which
/// could accept it). But for `USC053` and `USC054`, which [`super::Doubt`] decides, no point of the screen has a value which these
/// statements can take, so one which is accepted all the same is refused too, with its value and the place which cannot take it
/// (docs/unspecified-behaviour.md, "The interpreter, Java and compiled programs").
pub fn unsettled(decision: Decision<'_>, place: &str) -> String {
    match decision {
        Decision::Refuse(r) => r.with(place),
        Decision::Accept { value, notice } => format!("{place} ({}: the value {value} was chosen, which the screen of Cobaltite cannot take)", notice.code),
    }
}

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
    /// The levels of the points of behaviour no manual settles which it can reach while it runs.
    #[serde(default)]
    pub levels: Levels,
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
    #[serde(default)]
    pub clearing: Clearing,
}

/// When BLANK SCREEN of a piece clears the screen, its own or a word of the item of CONTROL.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Clearing {
    /// When its turn comes.
    #[default]
    InTurn,
    /// An elementary entry of Micro Focus: before anything of the screen item is shown, "no matter where it appears"
    /// (HRLHLHPDF505), if BLANK SCREEN takes effect for it. The numbers are those of the pieces.
    First {
        /// Which has the clause for it, itself or the nearest group around it with a BLANK clause.
        blank: Option<usize>,
        /// Which has its CONTROL clause, itself or a group around it, whose words change that.
        control: Option<usize>,
    },
    /// A group: its BLANK SCREEN takes effect for the entries in it, which ask for it.
    ByItems,
    /// A group around what is shown: nothing is done for it but by the entry in it.
    Around,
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
    /// Of Micro Focus: `timeout` is that of TIME-OUT AFTER (HRLHLHPDF801), in seconds or, by X"AF", tenths of a second,
    /// and not that of BEFORE TIME.
    #[serde(default)]
    pub is_time_out: bool,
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
    CloseWindow {
        area: P::Item,
        /// The levels of the points of behaviour no manual settles which it can reach while it runs.
        #[serde(default)]
        levels: Levels,
    },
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
    /// FOREGROUND-COLOR and BACKGROUND-COLOR, 0 to 7 (BKUIUIWNSYS003F003).
    pub foreground: Option<P::Number>,
    pub background: Option<P::Number>,
    /// WITH COLOR, the sum of the values of its table (BKUIUIWNSYS003F003).
    pub colour: Option<P::Number>,
    /// HIGHLIGHT or LOWLIGHT.
    pub is_bright: Option<bool>,
    /// POP-UP AREA
    pub area: Option<P::Item>,
    /// The levels of the points of behaviour no manual settles which it can reach while it runs.
    #[serde(default)]
    pub levels: Levels,
}

/// What the value of WITH COLOR in DISPLAY WINDOW gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowColour {
    /// 0 to 7, black to white as in FOREGROUND-COLOR. `None` for 0 in the table: "the corresponding color of the
    /// default system attribute is used" (BKUIUIWNSYS003F003).
    pub foreground: Option<u8>,
    pub background: Option<u8>,
    /// High intensity (4096) or low intensity (2048).
    pub is_bright: Option<bool>,
}

/// Reads the value of WITH COLOR in DISPLAY WINDOW, "obtained by adding together the appropriate values" of the table
/// of BKUIUIWNSYS003F003 of Visual COBOL 11.0 (uiwnsy of Server Express 4.0 SP2): the foreground black 1 to white 8,
/// the background black 32 to brown 224 in steps of 32, and reverse video 1024, low intensity 2048, high intensity
/// 4096, underline 8192 and blink 16384.
pub fn window_colour(value: u64, policy: &Policy) -> Result<WindowColour, ControlProblem> {
    let wrong = |why: &str| Err(ControlProblem::Wrong(format!("{value} of WITH COLOR, as {why}")));
    let unsupported = |decision: Decision<'_>, why: &str| Err(ControlProblem::Unsupported(unsettled(decision, &format!("{value} of WITH COLOR in DISPLAY WINDOW, {why}"))));
    if value >= 32768 {
        return wrong("the values of its table add up to at most 32767");
    }
    let (foreground, background, attributes) = (value % 32, value % 1024 / 32, value / 1024);
    if attributes & 1 != 0 {
        return unsupported(registry().decide("USC030", policy), "as reverse video (1024) is there, and the pages do not tell whether it is REVERSED, which also erases the window, or what else it does to a window");
    }
    if attributes & 2 != 0 && attributes & 4 != 0 {
        return wrong("it has both low intensity (2048) and high intensity (4096)");
    }
    if attributes & 24 != 0 {
        return unsupported(registry().decide("USC036", policy), "as underline (8192) or blink (16384) is there, and the pages tell what COLOR does to the colours of a window and to its intensity, but not to these");
    }
    // The page gives 25 for a white background, where the others go up by 32 to 224; the Reference Manual of
    // ACUCOBOL-GT 8.1.3 gives 256 (p. 6-25). 26 to 31 are 25 with a foreground of 1 to 6.
    if (25..=31).contains(&foreground) || background == 8 {
        return unsupported(registry().decide("USC037", policy), "as a white background is 25 on the page (BKUIUIWNSYS003F003), which is also no value of the foreground, and 256 in the manual of ACUCOBOL-GT");
    }
    if foreground > 8 || background > 8 {
        return wrong("the foreground is 1 to 8 and the background 32 to 224 in steps of 32");
    }
    let colour = |n: u64| (n > 0).then(|| (n - 1) as u8);
    let is_bright = match attributes & 6 {
        2 => Some(false),
        4 => Some(true),
        _ => None,
    };
    Ok(WindowColour { foreground: colour(foreground), background: colour(background), is_bright })
}

/// A word of the item of a CONTROL clause (HRLHLHPDF509), as [`control_words`] reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Bell,
    Blink,
    /// HIGHLIGHT (true) or LOWLIGHT (false).
    Bright(bool),
    Reverse,
    Underline,
    /// FOREGROUND-COLOR (true) or BACKGROUND-COLOR, and the colour, 0 to 15.
    Colour(bool, usize),
    AutoSkip,
    Secure,
    Full,
    Required,
    ZeroFill,
    /// UPPER (true) or LOWER.
    Upper(bool),
    Prompt,
    Blank(Blank),
    Erase(Erase),
    /// Words which change nothing here: UPDATE, RIGHT-JUSTIFY, JUSTIFY, JUST, TRAILING-SIGN and
    /// TRAILING; PROMPT without a character is shown as a space, what is in the item is always
    /// shown first, and the others are only for numbers in the free format.
    Nothing,
}

/// Why the item of a CONTROL clause cannot be taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ControlProblem {
    /// What is none of its words.
    Wrong(String),
    /// A word which is not supported, and why.
    Unsupported(String),
}

/// The words of the item of a CONTROL clause, each with whether it is on (without `NO`): those
/// of the clauses of the screen section and of ACCEPT which HRLHLHPDF509 names, and PROTECT. `=`
/// is a space, and the colours can be given by name, BLACK to WHITE (HRLHLHPDF509). Spaces alone
/// are no word.
pub fn control_words(text: &str) -> Result<Vec<(bool, Control)>, ControlProblem> {
    let text = text.replace('=', " ");
    let words: Vec<&str> = text.split_whitespace().collect();
    let wrong = |w: &str| ControlProblem::Wrong(w.to_string());
    let unsupported = |w: &str| ControlProblem::Unsupported(w.to_string());
    let mut out = Vec::new();
    let mut i = 0;
    // The next word, if it is one of these.
    let take = |i: &mut usize, these: &[&str]| -> Option<&str> {
        let w = words.get(*i).copied().filter(|w| these.contains(w))?;
        *i += 1;
        Some(w)
    };
    while let Some(&first) = words.get(i) {
        i += 1;
        let on = first != "NO";
        let w = match on {
            true => first,
            false => {
                i += 1;
                *words.get(i - 1).ok_or_else(|| wrong("NO at its end"))?
            }
        };
        let control = match w {
            "BELL" | "BEEP" => Control::Bell,
            "BLINK" => Control::Blink,
            "HIGHLIGHT" | "HIGH" => Control::Bright(true),
            "LOWLIGHT" | "LOW" => Control::Bright(false),
            "REVERSE-VIDEO" | "REVERSE" => Control::Reverse,
            "UNDERLINE" => Control::Underline,
            "FOREGROUND-COLOR" | "FOREGROUND-COLOUR" | "FCOLOR" | "BACKGROUND-COLOR" | "BACKGROUND-COLOUR" | "BCOLOR" => {
                if !on {
                    return Err(unsupported(&format!("NO {w}")));
                }
                take(&mut i, &["IS"]);
                let value = words.get(i).copied().ok_or_else(|| wrong(&format!("{w} without a colour")))?;
                i += 1;
                const NAMES: [&str; 8] = ["BLACK", "BLUE", "GREEN", "CYAN", "RED", "MAGENTA", "BROWN", "WHITE"];
                let n = match NAMES.iter().position(|c| *c == value) {
                    Some(n) => n,
                    None => value.parse().ok().filter(|n| *n <= 15).ok_or_else(|| wrong(&format!("{w} {value}")))?,
                };
                Control::Colour(w.starts_with('F'), n)
            }
            "AUTO" | "AUTO-SKIP" => Control::AutoSkip,
            "SECURE" | "OFF" | "NO-ECHO" => Control::Secure,
            "FULL" | "LENGTH-CHECK" => Control::Full,
            "REQUIRED" | "EMPTY-CHECK" => Control::Required,
            "ZERO-FILL" => Control::ZeroFill,
            "UPPER" => Control::Upper(true),
            "LOWER" => Control::Upper(false),
            "PROMPT" if !on => Control::Prompt,
            "BLANK" => match take(&mut i, &["LINE", "SCREEN"]) {
                Some("LINE") => Control::Blank(Blank::Line),
                Some(_) => Control::Blank(Blank::Screen),
                None => return Err(unsupported("BLANK without LINE or SCREEN")),
            },
            "ERASE" => match take(&mut i, &["EOL", "EOS"]) {
                Some("EOL") => Control::Erase(Erase::Line),
                Some(_) => Control::Erase(Erase::Screen),
                None => return Err(unsupported("ERASE without EOL or EOS")),
            },
            "PROMPT" | "UPDATE" | "RIGHT-JUSTIFY" | "JUSTIFY" | "JUST" | "TRAILING-SIGN" | "TRAILING" => Control::Nothing,
            "PROTECT" | "GRID" | "LEFTLINE" | "OVERLINE" | "TAB" | "ECHO" => return Err(unsupported(w)),
            // DIALECT"RM" adds these (GUID-728852C4), whose page does not tell what the windows
            // are, and whose input conversion is that of ACCEPT of RM/COBOL (its Language
            // Reference 12, p. 259), which the screen section does not do.
            "WINDOW-CREATE" | "WINDOW-REMOVE" | "CONVERT" => return Err(unsupported(&format!("{w}, which DIALECT\"RM\" adds (GUID-728852C4)"))),
            _ => return Err(wrong(w)),
        };
        out.push((on, control));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cobaltite_rules::unspecified::{Class, Notice};

    /// The points reached while running are in the registry, as points of the screen.
    #[test]
    fn running_points_are_registered() {
        for code in RUNNING {
            let p = registry().point(code).unwrap_or_else(|| panic!("{code}"));
            assert!(p.name.starts_with("unspecified.screens."), "{code}");
        }
    }

    /// Only levels other than the default of the point are kept, and the policy they give back has the same level for each
    /// point of RUNNING as the policy they came from (docs/unspecified-behaviour.md, "Configuration").
    #[test]
    fn levels_keep_the_policy_of_the_source_file() {
        assert_eq!(Levels::of(&Policy::default()), Levels::default());
        let mut policy = Policy::default();
        policy.take("USC=unguaranteed").unwrap();
        policy.take("USC031=refuse").unwrap();
        policy.take("USC044=measured").unwrap();
        let levels = Levels::of(&policy);
        assert!(!levels.0.iter().any(|(c, _)| c == "USC031"), "{levels:?}");
        let back = levels.policy();
        for code in RUNNING {
            let p = registry().point(code);
            assert_eq!(back.level_of(code, p), policy.level_of(code, p), "{code}");
        }
    }

    /// A `refuse` chosen for a point whose default goes on is kept, and nothing is where the default counts
    /// (docs/unspecified-behaviour.md, "Configuration").
    #[test]
    fn a_chosen_refuse_reaches_the_run() {
        let mut made = cobaltite_rules::unspecified::Registry::default();
        let text = "[USC900]\nname = \"unspecified.screens.made\"\nclass = \"unknown\"\nscope = \"MF\"\nwhat = \"w\"\nsearched = \"s\"\nvalues = [\"a\"]\ndefault = \"unguaranteed\"\n[USC900.unguaranteed]\nvalue = \"a\"\nwhy = \"y\"\n";
        made.add("screens", text).unwrap();
        for (given, expected) in [(None, None), (Some("unguaranteed"), None), (Some("USC900=refuse"), Some("refuse")), (Some("refuse"), Some("refuse"))] {
            let mut policy = Policy::default();
            // The code is in no registry but that of the test, so the key is set as `take` would.
            match given.and_then(|g| g.split_once('=')) {
                Some((code, level)) => _ = policy.command.rules.insert(code.into(), Level::of(level).unwrap()),
                None => given.into_iter().for_each(|g| policy.take(g).unwrap()),
            }
            let levels = Levels::of_points(made.points(), &policy);
            assert_eq!(levels.0.first().map(|(_, l)| l.as_str()), expected, "{given:?}");
            assert_eq!(matches!(made.decide("USC900", &levels.policy()), Decision::Refuse(_)), expected.is_some(), "{given:?}");
        }
    }

    /// The text of a refusal is that of the place with what the registry adds; a value accepted all the same
    /// is refused too, as the screen cannot take it (USC044: uiwnsy, BKUIUIWNSYS003F003).
    #[test]
    fn unsettled_adds_the_registry_to_the_place_bkuiuiwnsys003f003() {
        let text = unsettled(registry().decide("USC044", &Policy::default()), "not supported: a window which goes past the edge of the screen");
        assert!(text.starts_with("not supported: a window which goes past the edge of the screen (USC044 unspecified.screens.window-past-edge, unknown: "), "{text}");
        let notice = Notice { code: "USC044".into(), name: String::new(), class: Class::Unknown, level: Level::Unguaranteed, source: None, value: "x".into(), text: String::new() };
        let text = unsettled(Decision::Accept { value: "x", notice }, "here");
        assert_eq!(text, "here (USC044: the value x was chosen, which the screen of Cobaltite cannot take)");
    }

    /// WITH COLOR asks the registry for reverse video, underline and blink, and a white background (BKUIUIWNSYS003F003).
    #[test]
    fn window_colour_asks_the_registry_bkuiuiwnsys003f003() {
        let p = Policy::default();
        for (value, code) in [(1093, "USC030"), (8261, "USC036"), (16453, "USC036"), (25, "USC037"), (264, "USC037")] {
            match window_colour(value, &p) {
                Err(ControlProblem::Unsupported(t)) => assert!(t.contains(&format!("({code} ")), "{value}: {t}"),
                other => panic!("{value}: {other:?}"),
            }
        }
        assert!(window_colour(69, &p).is_ok());
    }
}
