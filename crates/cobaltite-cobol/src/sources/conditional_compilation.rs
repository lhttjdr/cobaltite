//! Conditional compilation: which lines does a compiler get to see, given the
//! `>>IF` and `>>EVALUATE` directives of ISO COBOL, and the `$IF` of Micro
//! Focus?
//!
//! Java did not look at this; it parsed the text of all branches. That fails
//! when these hold things like alternative headers or documentation.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::data::{Data, NodeName, Replaced};
use cobaltite_core::trees::{constant_of_directive, Tree};

use super::conditional_values::{self as values, Quotients, Value as Typed};
use super::level_78::Level78;

/// A compilation variable: defined without a value, or with one.
type Value = Option<String>;

/// The mark of a CBL or PROCESS line with DEFINE or NODEFINE which gave or dropped parameters when the source was read,
/// as for IBM ("DEFINE" in the Programming Guide of Enterprise COBOL 6.4, SC27-8714-03, pp. 360-361).
pub const PROCESS_DEFINES_COUNTED: &str = "processDefinesCounted";
/// The mark of such a line whose DEFINE or NODEFINE was ignored when the source was read, as cobc 3.2 ignores the line (measured).
pub const PROCESS_DEFINES_IGNORED: &str = "processDefinesIgnored";

/// Whether the options of a CBL or PROCESS line have DEFINE or NODEFINE, which `define_options` takes: NODEFINE
/// drops the parameters given before it, also those from outside the source.
fn has_define_options(options: &Rc<Tree>) -> bool {
    options.children_named("option").iter().any(|option| {
        let text = option.all_text();
        let name = text.split_once('(').map_or(text.as_str(), |(name, _)| name);
        matches!(name.trim().to_uppercase().as_str(), "DEFINE" | "DEF" | "NODEFINE" | "NODEF")
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Branch {
    /// The lines of this branch count.
    Taken,
    /// No branch was taken so far.
    Waiting,
    /// An earlier branch was taken.
    Done,
    /// We can't tell which branch counts, and so all of them do. A program with one is refused
    /// ([`ConditionalCompilation::problems`], or its directive is marked for the semantics).
    Unclear,
}

/// The directives of a block, which go together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// `$IF`, `$ELSE`, `$END`.
    Dollar,
    /// `>>IF`, `>>ELSE`, `>>END-IF`.
    If,
    Evaluate,
    Oracle,
}

struct Block {
    branch: Branch,
    /// The directive which starts it, with its place.
    opened: String,
    place: Option<(Option<String>, i32)>,
    kind: Kind,
    /// The copybook which it is in.
    copybook: Option<Rc<Replaced>>,
    /// After its ELSE or WHEN OTHER.
    has_else: bool,
    /// What `>>EVALUATE` compares with; `None` for `TRUE` and `FALSE`, and for `>>IF`.
    subject: Option<String>,
    /// The same for Micro Focus, with its value.
    operand: Option<Result<Typed, String>>,
    /// `>>EVALUATE FALSE` of Micro Focus: a `>>WHEN` is taken when its condition is false
    /// (GUID-6AF0F900).
    negated: bool,
}

/// Whether a directive holds which `$IF ... SET` names, after those given, the texts after `$SET`: `Err` with the reason if that
/// is not known.
pub type IsSet = Box<dyn Fn(&[String], &str) -> Result<bool, String>>;

/// What conditional compilation of Micro Focus asks of its directives.
pub struct MicroFocus {
    /// The directives from outside the source, then each `$SET`, as text after `$SET`.
    pub given: Vec<String>,
    /// The text after `$SET` of a directive, with the files which it names in their place.
    pub text_of: Box<dyn Fn(&Rc<Tree>) -> Option<String>>,
    pub is_set: IsSet,
    /// The names and values of CONSTANT and of DEFINE in such a text.
    pub constants_of: fn(&str) -> Vec<(String, Typed)>,
    pub parameters_of: fn(&str) -> Vec<(String, Typed)>,
    /// Whether each result of a calculation is cut to an integer: see [`Quotients`].
    pub cuts_quotients: bool,
    /// What BINLIT in such a text sets last: whether b"" literals are booleans.
    pub binlit_of: fn(&str) -> Option<bool>,
    /// Whether a boolean value is a condition alone only with BINLIT"BOOLEAN".
    pub booleans_need_binlit: bool,
    /// Why a point of unspecified behaviour is refused, by its code, with where it is met.
    pub refusal: Box<dyn Fn(&str, &str) -> String>,
}

/// Its state: `$IF` asks for constants of level 78 and of CONSTANT (HRLHLHCOMP0N), and `>>IF` for compilation variables
/// (GUID-55BBB7F9).
struct OfMicroFocus {
    by: MicroFocus,
    /// Why a quotient which is no integer is refused.
    quotient: Option<String>,
    constants: HashMap<String, Typed>,
    variables: HashMap<String, Typed>,
    parameters: HashMap<String, Typed>,
    level_78: Level78,
    /// The names of those which level 78 defined.
    of_78: HashSet<String>,
    /// Constants which are perhaps not there: those of a program before this one, and those whose name REPLACING may change.
    perhaps: HashMap<String, String>,
    /// Why another constant may be there: one had a name which REPLACING may change.
    any: Option<String>,
    /// BINLIT"BOOLEAN" is in effect, by the directive or by an item of PICTURE 1.
    binlit_is_boolean: bool,
    /// The last word of the program text is PICTURE or PIC, or IS after it.
    after_picture: bool,
}

#[derive(Default)]
pub struct ConditionalCompilation {
    micro_focus: Option<OfMicroFocus>,
    /// What is refused, each with its place.
    problems: Vec<String>,
    /// See [`ConditionalCompilation::lines_not_done`].
    not_done: Vec<(Option<String>, i32)>,
    /// See [`ConditionalCompilation::told`].
    told: Vec<String>,
    variables: HashMap<String, Value>,
    /// The symbols of Pro*COBOL, of EXEC ORACLE DEFINE, of its option DEFINE= and of `--define`: only IFDEF and IFNDEF ask for them. No
    /// page of Micro Focus has them among what `$IF` and `>>IF` know (HRLHLHCOMP0N, GUID-1A4F8633).
    symbols: HashSet<String>,
    /// Those of the option DEFINE, which count when a directive asks for them.
    parameters: HashMap<String, Value>,
    /// `$SET DEFINE name value` of Micro Focus gives such a parameter (GUID-57C303C9 of Visual COBOL 11.0).
    parameters_by_set: bool,
    /// Whether DEFINE in a CBL or PROCESS line gives no parameter, as with GnuCOBOL: cobc 3.2 ignores
    /// the whole line ("ignoring unknown directive", measured with -std=default, ibm and mf).
    ignores_process_defines: bool,
    blocks: Vec<Block>,
    /// Those which the compiler defines itself, or not, by what is not known here: a condition with one of
    /// them is marked `notKnown`, so that the semantics refuses the program.
    not_known: HashSet<String>,
}

impl ConditionalCompilation {
    /// Defines a variable, as the command line of a compiler would.
    pub fn define(&mut self, name: &str, value: Value) {
        self.variables.insert(name.to_uppercase(), value);
    }

    /// Defines a symbol of Pro*COBOL.
    pub fn define_symbol(&mut self, name: &str) {
        self.symbols.insert(name.to_uppercase());
    }

    /// A variable which the compiler may define itself, by what is not known here; when one of them is defined,
    /// they are all known.
    pub fn not_known(&mut self, name: &str) {
        self.not_known.insert(name.to_uppercase());
    }

    /// Whether the condition of `node` has a variable which is not known, which it is then marked with.
    fn has_not_known(&self, node: &Rc<Tree>, text: &str) -> bool {
        // They are one choice, as `__windows` and `__unix`: when one is defined, the others are known not to be.
        let given = self.not_known.iter().any(|n| self.variables.contains_key(n));
        let has = !given && words(text).iter().any(|w| self.not_known.contains(&w.to_uppercase()));
        if has {
            node.add_child(Tree::new(Data::Start(NodeName::new(node.namespace().unwrap_or_default(), "notKnown"))));
        }
        has
    }

    /// A parameter, which counts when `>>DEFINE name AS PARAMETER` asks for it; `parameters_by_set`:
    /// whether `$SET DEFINE name value` gives one, as with Micro Focus.
    pub fn with_parameters(&mut self, by_set: bool, given: &[(String, String)]) {
        self.parameters_by_set = by_set;
        for (name, value) in given {
            self.parameters.insert(name.to_uppercase(), Some(value.clone()));
        }
    }

    /// Whether DEFINE in a CBL or PROCESS line is ignored, as cobc 3.2 does (see `ignores_process_defines`).
    pub fn ignoring_process_defines(&mut self, ignores: bool) {
        self.ignores_process_defines = ignores;
    }

    /// Do lines count at this point?
    pub fn is_active(&self) -> bool {
        self.blocks.iter().all(|b| matches!(b.branch, Branch::Taken | Branch::Unclear))
    }

    /// Takes note of a directive. Tells whether it is one which splits the
    /// text into branches; these always count.
    pub fn saw(&mut self, directive: &Rc<Tree>) -> bool {
        if let Some(oracle) = directive.child_named("oracle") {
            return self.saw_oracle(&oracle);
        }
        if let Some(options) = directive.descendant(&["ibm", "process", "optionsList"]).filter(|_| self.is_active()) {
            // How DEFINE in it was taken, so that the rules which the program is analysed by can refuse it where
            // they take it otherwise (a parser given no dialect, or another one, as by a library caller).
            let marker = if self.ignores_process_defines { PROCESS_DEFINES_IGNORED } else { PROCESS_DEFINES_COUNTED };
            if let Some(process) = options.parent().filter(|p| has_define_options(&options) && !p.has_child(marker)) {
                process.add_child(Tree::new(Data::Start(NodeName::new(process.namespace().unwrap_or_default(), marker))));
            }
            if !self.ignores_process_defines {
                self.define_options(&options);
            }
            return false;
        }
        let Some(instruction) = directive.descendant(&["iso", "instruction"]).or_else(|| directive.child_named("mf"))
        else {
            return false;
        };
        // A sequence number may come before the $ of Micro Focus, in columns 1 to 6.
        let Some(kind) = instruction.children().into_iter().find(|c| c.is_node() && !c.is_node_named("sequenceNumber")) else { return false };
        if self.micro_focus.is_some() {
            self.check_block(directive, &kind);
        }
        match kind.name().unwrap_or_default() {
            "if" => {
                let holds = if self.is_active() { self.condition_of(directive, &kind) } else { Some(false) };
                self.open(directive, holds);
            }
            "elseIf" => {
                let holds = if self.asks() { self.condition_of(directive, &kind) } else { Some(false) };
                self.next_branch(directive, holds);
            }
            "else" => self.next_branch(directive, Some(true)),
            "endIf" | "end" | "endEvaluate" => {
                self.blocks.pop();
            }
            "evaluate" => {
                let subject = kind.child_named("condition").map(|c| c.all_text());
                let negated = kind.has_child("false");
                let clear = subject.is_some() || kind.has_child("true") || negated;
                let operand = self.micro_focus.as_ref().and(subject.as_ref()).filter(|_| self.is_active()).map(|s| values::value(s, &|name| self.variable(name), self.quotients()));
                if !clear && self.is_active() {
                    self.not_understood(directive, "it has no operand which is known");
                }
                self.open(directive, if clear { Some(false) } else { None });
                if let Some(block) = self.blocks.last_mut() {
                    (block.subject, block.operand, block.negated) = (subject, operand, negated);
                }
            }
            "when" => {
                let holds = if self.asks() { self.when(directive, &kind) } else { Some(false) };
                self.next_branch(directive, holds);
            }
            "display" if self.is_active() && self.micro_focus.is_some() => self.display(directive, &kind),
            "define" if self.is_active() => self.define_from(directive, &kind),
            "set" if self.is_active() => {
                if self.micro_focus.is_some() && directive.has_child("mf") {
                    self.set_of_micro_focus(directive);
                } else {
                    self.define_from(directive, &kind);
                    self.define_constants(&kind);
                }
            }
            _ => return false,
        }
        !matches!(kind.name(), Some("define" | "set" | "display"))
    }

    /// `$DISPLAY text`: "Text-data is displayed on the standard output device during compilation" (HRLHLHCOMP0K). It is told among the
    /// messages, as what a program shows is on standard output here. `$DISPLAY VCS = version` goes into the object file.
    fn display(&mut self, directive: &Rc<Tree>, node: &Rc<Tree>) {
        let all = node.all_text();
        let Some(at) = all.to_ascii_uppercase().find("DISPLAY") else { return };
        let text = all[at + "DISPLAY".len()..].trim();
        let is_version = text.get(..3).is_some_and(|w| w.eq_ignore_ascii_case("VCS")) && text[3..].trim_start().starts_with('=');
        if !is_version {
            let place = shown(directive);
            let place = place.split(": $").next().unwrap_or(&place);
            self.told.push(format!("{place}: $DISPLAY: {text}"));
        }
    }

    /// Whether the condition of the next branch of the innermost block counts: no branch of it was taken, and it is in none
    /// which is left out. The text of others is not read, as anything can be there.
    fn asks(&self) -> bool {
        let Some((last, outside)) = self.blocks.split_last() else { return false };
        last.branch == Branch::Waiting && outside.iter().all(|b| matches!(b.branch, Branch::Taken | Branch::Unclear))
    }

    /// Micro Focus: whether a directive which goes on with a block or ends it has one. In text which is left out only the blocks
    /// count, to find the end of what is left out.
    fn check_block(&mut self, directive: &Rc<Tree>, node: &Rc<Tree>) {
        let name = node.name().unwrap_or_default();
        let kind = match name {
            "end" => Kind::Dollar,
            "else" if directive.has_child("mf") => Kind::Dollar,
            "else" | "endIf" => Kind::If,
            "when" | "endEvaluate" => Kind::Evaluate,
            _ => return,
        };
        let is_seen = self.blocks.split_last().is_none_or(|(_, outside)| outside.iter().all(|b| matches!(b.branch, Branch::Taken | Branch::Unclear)));
        if !is_seen {
            return;
        }
        let decide = |code: &str, place: &str| self.micro_focus.as_ref().map(|mf| (mf.by.refusal)(code, place)).unwrap_or_default();
        let is_last = name == "else" || node.has_child("other");
        let why = match self.blocks.last() {
            Some(block) if block.kind == kind => {
                let same_text = match (&block.copybook, &copybook_of(directive)) {
                    (Some(a), Some(b)) => Rc::ptr_eq(a, b),
                    (None, None) => true,
                    _ => false,
                };
                // "All of the parts of an IF directive have to be in the same library text, or all in the source text."
                if !same_text && kind != Kind::Dollar {
                    Some(format!("it goes with \"{}\" in another text, and all parts of such a directive have to be in one library text or in the source (GUID-FA468BC8, GUID-6AF0F900)", block.opened))
                } else if block.has_else && kind == Kind::Dollar && is_last {
                    Some(decide("USR011", "a second $ELSE of one $IF"))
                } else if block.has_else && !matches!(name, "endIf" | "end" | "endEvaluate") {
                    Some("it comes after the last branch of its block (GUID-FA468BC8, GUID-6AF0F900)".to_string())
                } else {
                    None
                }
            }
            Some(block) => Some(format!("the innermost block there is \"{}\", which it does not go with", block.opened)),
            None if kind == Kind::Dollar => {
                // "The line was ignored" (ngz1742953186086 of the messages of Visual COBOL 12.0).
                self.told.push(format!("{}: COBCH0650 No matching $IF - ignored", shown(directive)));
                None
            }
            None => Some("it has no >>IF or >>EVALUATE to go with (GUID-FA468BC8, GUID-6AF0F900)".to_string()),
        };
        if let Some(why) = why {
            self.not_understood(directive, &why);
        }
        if let Some(block) = self.blocks.last_mut().filter(|b| b.kind == kind) {
            block.has_else |= is_last;
        }
    }

    /// What is refused: a condition or value which is not understood, and a block without its end, each with its place. The
    /// branches of such a condition are all left in, so that they can be read, but a program with one must not run.
    pub fn problems(&self) -> &[String] {
        &self.problems
    }

    /// The file and line of each directive which may have left other text than the compiler has: a condition without a value, whose
    /// branches are all left in, and what [`ConditionalCompilation::problems`] refuses.
    pub fn lines_not_done(&self) -> &[(Option<String>, i32)] {
        &self.not_done
    }

    /// What is told and stops no program: the `$ELSE` and `$END` of Micro Focus which have no `$IF`, which are ignored, and the text
    /// of `$DISPLAY`.
    pub fn told(&self) -> &[String] {
        &self.told
    }

    /// The source has ended: the text after a directive whose end is missing was left out, or taken for its last branch.
    pub fn end(&mut self) {
        for block in std::mem::take(&mut self.blocks) {
            // "COBOL source lines are ignored" (HRLHLHCOMP0N): a COPY among them, too, so that its copybook ends no block.
            let left_out = matches!(block.branch, Branch::Waiting | Branch::Done);
            let copy = if left_out { "; a COPY in the text which is left out is not read, and so no such line in its copybook" } else { "" };
            self.not_done.extend(block.place.clone());
            self.problems.push(format!("{}: not supported: it has no {}, so all which follows would be a part of its last branch{copy}{}", block.opened, block.kind.end(), block.kind.page()));
        }
    }

    fn not_understood(&mut self, directive: &Rc<Tree>, why: &str) {
        self.not_done.extend(place_of(directive));
        self.problems.push(format!("{}: not supported: {why}", shown(directive)));
    }

    /// Takes the value of a condition, or tells why it has none.
    fn settled(&mut self, directive: &Rc<Tree>, holds: Result<bool, String>) -> Option<bool> {
        holds.map_err(|why| self.not_understood(directive, &why)).ok()
    }

    /// `EXEC ORACLE DEFINE`, `IFDEF`, `IFNDEF`, `ELSE` and `ENDIF` of Pro*COBOL (G 2-18).
    fn saw_oracle(&mut self, oracle: &Rc<Tree>) -> bool {
        let Some(kind) = oracle.children().into_iter().find(|c| c.is_node() && !c.is_node_named("sequenceNumber")) else {
            return false;
        };
        let symbol = || kind.child_named("symbol").map(|s| s.all_text().trim().to_string()).unwrap_or_default();
        match kind.name().unwrap_or_default() {
            "defines" => {
                if self.is_active() {
                    let name = symbol();
                    if let Some(why) = refused_symbol(&name) {
                        self.not_understood(oracle, &why);
                    }
                    self.define_symbol(&name);
                }
                false
            }
            "ifdef" | "ifndef" => {
                let holds = if self.is_active() { self.is_defined(&kind, &symbol()) } else { Some(false) };
                self.open(oracle, holds.map(|defined| defined == kind.is_node_named("ifdef")));
                true
            }
            "otherwise" => {
                self.next_branch(oracle, Some(true));
                true
            }
            "endif" => {
                self.blocks.pop();
                true
            }
            _ => false,
        }
    }

    /// Whether a symbol of Pro*COBOL is defined, in the program or on the command line. Pro*COBOL
    /// defines some itself where it is installed, "predefined operating system symbols include CMS,
    /// MVS, UNIX, and VMS" (G 2-18); whether it has those is not known, unless they are defined
    /// here. Any other symbol is taken as not defined. The condition is marked with which it is,
    /// so that the semantics can refuse the program, or tell what was taken as not defined.
    fn is_defined(&self, condition: &Rc<Tree>, symbol: &str) -> Option<bool> {
        const PREDEFINED: [&str; 4] = ["CMS", "MVS", "UNIX", "VMS"];
        let symbol = symbol.to_uppercase();
        if self.symbols.contains(&symbol) {
            return Some(true);
        }
        let unclear = PREDEFINED.contains(&symbol.as_str());
        let mark = NodeName::new(condition.namespace().unwrap_or_default(), if unclear { "unclear" } else { "undefined" });
        condition.add_child(Tree::new(Data::Start(mark)));
        (!unclear).then_some(false)
    }

    fn open(&mut self, directive: &Rc<Tree>, holds: Option<bool>) {
        let kind = match () {
            () if directive.has_child("mf") => Kind::Dollar,
            () if directive.descendant(&["iso", "instruction", "evaluate"]).is_some() => Kind::Evaluate,
            () if directive.has_child("iso") => Kind::If,
            () => Kind::Oracle,
        };
        let branch = match holds {
            Some(true) => Branch::Taken,
            Some(false) => Branch::Waiting,
            None => {
                self.not_done.extend(place_of(directive));
                Branch::Unclear
            }
        };
        self.blocks.push(Block { branch, opened: shown(directive), place: place_of(directive), kind, copybook: copybook_of(directive), has_else: false, subject: None, operand: None, negated: false });
    }

    fn next_branch(&mut self, directive: &Rc<Tree>, holds: Option<bool>) {
        if holds.is_none() {
            self.not_done.extend(place_of(directive));
        }
        let Some(block) = self.blocks.last_mut() else { return };
        block.branch = match (block.branch, holds) {
            (Branch::Unclear, _) | (Branch::Waiting, None) => Branch::Unclear,
            (Branch::Taken | Branch::Done, _) => Branch::Done,
            (Branch::Waiting, Some(true)) => Branch::Taken,
            (Branch::Waiting, Some(false)) => Branch::Waiting,
        };
    }

    /// Micro Focus: `$SET`, which gives constants, parameters and the directives which `$IF ... SET` asks for.
    fn set_of_micro_focus(&mut self, directive: &Rc<Tree>) {
        let Some(mf) = &mut self.micro_focus else { return };
        let Some(text) = (mf.by.text_of)(directive) else { return };
        for (name, value) in (mf.by.constants_of)(&text) {
            mf.perhaps.remove(&name);
            mf.constants.insert(name, value);
        }
        mf.parameters.extend((mf.by.parameters_of)(&text));
        mf.binlit_is_boolean = (mf.by.binlit_of)(&text).unwrap_or(mf.binlit_is_boolean);
        mf.by.given.push(text);
    }

    /// Conditional compilation as Micro Focus has it.
    pub fn with_micro_focus(&mut self, by: MicroFocus) {
        let constants = by.given.iter().flat_map(|t| (by.constants_of)(t)).collect();
        let parameters = by.given.iter().flat_map(|t| (by.parameters_of)(t)).collect();
        let binlit_is_boolean = by.given.iter().filter_map(|t| (by.binlit_of)(t)).next_back().unwrap_or(false);
        let level_78 = Level78::new();
        let decide = |code: &str| (by.refusal)(code, "a quotient which is no integer");
        let quotient = (!by.cuts_quotients).then(|| decide("USR014"));
        self.micro_focus = Some(OfMicroFocus { by, quotient, constants, variables: HashMap::new(), parameters, level_78, of_78: HashSet::new(), perhaps: HashMap::new(), any: None, binlit_is_boolean, after_picture: false });
    }

    /// Reads the program text of a line which counts, for the constants of level 78 which it defines.
    pub fn line(&mut self, text: &[char], in_copybook: bool) {
        let Some(mf) = &mut self.micro_focus else { return };
        // The constants of a program are not told to hold in the next one, nor not to.
        let upper = text.iter().collect::<String>().to_uppercase();
        if upper.split(|c: char| c.is_whitespace() || c == '.').any(|w| w == "PROGRAM-ID") {
            for name in mf.level_78_names() {
                let why = format!("{name} is of level 78 in a program before this one, and no page tells whether it is a constant of $IF here too (HRLHLHCOMP0N)");
                mf.perhaps.insert(name, why);
            }
        }
        for word in upper.split(|c: char| c.is_whitespace()).filter(|w| !w.is_empty()) {
            // No other picture starts with 1.
            mf.binlit_is_boolean |= mf.after_picture && word.starts_with('1');
            mf.after_picture = matches!(word, "PIC" | "PICTURE") || mf.after_picture && word == "IS";
        }
        for constant in mf.level_78.line(text, in_copybook) {
            let name = constant.name;
            if constant.may_change {
                let why = format!("{name} is of level 78 in text which REPLACING or REPLACE may change, which is done after $IF");
                mf.any = Some(why.clone());
                mf.perhaps.insert(name, why);
                continue;
            }
            let value = constant.value.map_or_else(|| Typed::Unknown(format!("the value of {name} is not known here")), |words| mf.value_of_78(&name, &words));
            mf.perhaps.remove(&name);
            mf.constants.insert(name.clone(), value);
            mf.of_78.insert(name);
        }
    }

    /// What a name in `$IF` stands for.
    fn constant(&self, name: &str) -> Result<Option<Typed>, String> {
        let given = self.variables.get(name).map(of_define);
        let Some(mf) = &self.micro_focus else { return Ok(given) };
        if let Some(why) = mf.perhaps.get(name) {
            return Err(why.clone());
        }
        match mf.constants.get(name).cloned().or(given) {
            None => mf.any.as_ref().map_or(Ok(None), |why| Err(format!("{name} may be defined: {why}"))),
            found => Ok(found),
        }
    }

    fn quotients(&self) -> Quotients<'_> {
        self.micro_focus.as_ref().and_then(|mf| mf.quotient.as_deref()).map_or(Quotients::Cut, Quotients::Refused)
    }

    /// "The BINLIT\"BOOLEAN\" Compiler directive must be in effect" for a boolean condition (YG_KLQcp4_rj44fxtt1Gug). An item of
    /// PICTURE 1 sets it too, from there on (GUID-9B910ADC).
    fn lone_booleans(&self) -> values::LoneBooleans<'_> {
        let refuses = |mf: &OfMicroFocus| mf.by.booleans_need_binlit && !mf.binlit_is_boolean;
        match self.micro_focus.as_ref().is_some_and(refuses) {
            true => values::LoneBooleans::Refused("a boolean value is a condition alone only with BINLIT\"BOOLEAN\" in effect, whose default is NUMERIC (YG_KLQcp4_rj44fxtt1Gug, GUID-9B910ADC)"),
            false => values::LoneBooleans::Taken,
        }
    }

    /// What a name in `>>IF` stands for.
    fn variable(&self, name: &str) -> Result<Option<Typed>, String> {
        let own = self.micro_focus.as_ref().and_then(|mf| mf.variables.get(name).cloned());
        Ok(own.or_else(|| self.variables.get(name).map(of_define)))
    }

    /// `>>DEFINE` of Micro Focus (GUID-1A4F8633).
    fn define_of_micro_focus(&mut self, directive: &Rc<Tree>, node: &Rc<Tree>, name: String) {
        let value = node.child_named("value").map(|v| values::value(&v.all_text(), &|name| self.variable(name), self.quotients()));
        let is_off = node.has_child("off");
        let parameter = node.has_child("parameter").then(|| self.micro_focus.as_ref().and_then(|mf| mf.parameters.get(&name).cloned()));
        if let Some(Err(why)) = &value {
            self.not_understood(directive, why);
        }
        // Without OVERRIDE or OFF, a variable which is defined keeps its value.
        let new = parameter.clone().flatten().or_else(|| value.clone().and_then(Result::ok));
        // One whose value is not known is told already.
        let is_known = !matches!(value, Some(Err(_)));
        let earlier = self.micro_focus.as_ref().and_then(|mf| mf.variables.get(&name));
        if let (false, false, true, Some(earlier)) = (is_off, node.has_child("override"), is_known, earlier) {
            // A parameter which no option gives is not defined, so it has not the same value either.
            if new.as_ref() != Some(earlier) && !matches!(earlier, Typed::Unknown(_)) {
                self.not_understood(directive, &format!("{name} is defined already, with another value, which needs OVERRIDE, or OFF before it (GUID-1A4F8633)"));
            }
        }
        let Some(mf) = &mut self.micro_focus else { return };
        if is_off {
            mf.variables.remove(&name);
            self.variables.remove(&name);
        } else if let Some(parameter) = parameter {
            // "If no DEFINE option is in effect for the name, it is not defined", whatever it was before.
            match parameter {
                Some(value) => mf.variables.insert(name, value),
                None => mf.variables.remove(&name),
            };
        } else {
            let value = value.unwrap_or(Ok(Typed::Plain)).unwrap_or_else(Typed::Unknown);
            mf.variables.insert(name, value);
        }
    }

    fn define_from(&mut self, directive: &Rc<Tree>, node: &Rc<Tree>) {
        let Some(name) = node.child_named("cdfVariable").map(|n| n.all_text()) else {
            if self.micro_focus.is_some() && node.has_child("unknown") {
                self.not_understood(directive, "it has not the format of >>DEFINE (GUID-1A4F8633)");
            }
            return;
        };
        if self.micro_focus.is_some() {
            return self.define_of_micro_focus(directive, node, name.trim().to_uppercase());
        }
        if node.has_child("off") {
            self.variables.remove(&name.to_uppercase());
        } else if node.has_child("parameter") {
            // Its value comes from outside, if it has one.
            if let Some(value) = self.parameters.get(&name.to_uppercase()).cloned() {
                self.define(&name, value);
            }
        } else {
            let value = node.child_named("value").map(|v| self.value_of(&v.all_text()));
            self.define(&name, value);
        }
    }

    /// `$SET CONSTANT NAME(value)`, which `$IF` asks for as it does for a level 78 (HRLHLHCOMP0N: "constant-name-1 はレベル 78
    /// の記述項または CONSTANT コンパイラ指令で定義する"), and `$SET DEFINE NAME(value)` of Micro Focus, whose value is
    /// a parameter: an integer, TRUE or FALSE in parentheses, or characters in quotes (GUID-57C303C9).
    fn define_constants(&mut self, node: &Rc<Tree>) {
        for (name, value) in node.children_named("constant").iter().filter_map(constant_of_directive) {
            self.define(name.all_text().trim(), Some(unquoted(&value)));
        }
        let settings: Vec<String> = node.children_named("setting").iter().map(|s| s.all_text()).collect();
        for pair in settings.windows(2) {
            let keyword = pair[0].trim().trim_start_matches('/').to_uppercase();
            let is_parameter = keyword == "DEFINE" && self.parameters_by_set;
            if keyword != "CONSTANT" && !is_parameter {
                continue;
            }
            if let Some((name, value)) = pair[1].split_once(['(', '"', '\'']) {
                let value = value.trim_end_matches([')', '"', '\'']);
                if !is_parameter {
                    self.define(name.trim(), Some(unquoted(value)));
                    continue;
                }
                let in_parentheses = pair[1][name.len()..].starts_with('(');
                self.parameters.insert(name.trim().to_uppercase(), Some(parameter(value, in_parentheses)));
            }
        }
    }

    /// `DEFINE(NAME, OTHER=value)` among the options after `CBL` or `PROCESS`.
    fn define_options(&mut self, options: &Rc<Tree>) {
        for option in options.children_named("option") {
            let text = option.all_text();
            let (name, rest) = text.split_once('(').unwrap_or((&text, ""));
            match name.trim().to_uppercase().as_str() {
                "DEFINE" | "DEF" => {}
                "NODEFINE" | "NODEF" => {
                    self.parameters.clear();
                    continue;
                }
                _ => continue,
            }
            let mut quote = None;
            let is_between = |c: char| {
                quote = if quote == Some(c) { None } else { quote.or(Some(c).filter(|c| matches!(c, '"' | '\''))) };
                c == ',' && quote.is_none()
            };
            for definition in rest.trim_end().trim_end_matches(')').split(is_between) {
                let (name, value) = definition.split_once('=').unwrap_or((definition, "B'1'"));
                self.parameters.insert(name.trim().to_uppercase(), Some(unquoted(value)));
            }
        }
    }

    fn value_of(&self, text: &str) -> String {
        match self.variables.get(&text.trim().to_uppercase()) {
            Some(Some(value)) => value.clone(),
            _ => unquoted(text),
        }
    }

    fn condition_of(&mut self, directive: &Rc<Tree>, node: &Rc<Tree>) -> Option<bool> {
        let text = condition_text(node);
        if self.has_not_known(node, &text) {
            return None;
        }
        let holds = match &self.micro_focus {
            Some(_) if directive.has_child("iso") => values::condition(&text, &|name| self.variable(name), self.quotients(), self.lone_booleans()),
            Some(mf) => match setting_of(&text) {
                Some(setting) => (mf.by.is_set)(&mf.by.given, setting),
                None => values::of_constant(&text, &|name| self.constant(name)),
            },
            None => Condition::new(self, &text).holds().ok_or_else(|| NOT_UNDERSTOOD.to_string()),
        };
        self.settled(directive, holds)
    }

    fn when(&mut self, directive: &Rc<Tree>, node: &Rc<Tree>) -> Option<bool> {
        if node.has_child("other") {
            return Some(true);
        }
        let text = condition_text(node);
        let block = self.blocks.last()?;
        let subject = block.subject.clone();
        if self.has_not_known(node, &format!("{} {text}", subject.as_deref().unwrap_or_default())) {
            return None;
        }
        let negated = block.negated;
        let holds = match (&self.micro_focus, &block.operand, &subject) {
            (Some(_), Some(operand), _) => {
                operand.as_ref().map_err(|why| format!("the operand of >>EVALUATE is not known: {why}")).and_then(|o| values::when(o, &text, &|name| self.variable(name), self.quotients()))
            }
            (Some(_), None, _) => values::condition(&text, &|name| self.variable(name), self.quotients(), self.lone_booleans()).map(|holds| holds != negated),
            (None, _, Some(subject)) => self.is_selected(subject, &text).ok_or_else(|| NOT_UNDERSTOOD.to_string()),
            (None, _, None) => Condition::new(self, &text).holds().map(|holds| holds != negated).ok_or_else(|| NOT_UNDERSTOOD.to_string()),
        };
        self.settled(directive, holds)
    }

    /// Whether `>>WHEN` with this text is taken for the operand of `>>EVALUATE`, for other dialects than Micro Focus.
    fn is_selected(&self, subject: &str, text: &str) -> Option<bool> {
        let words = words(text);
        match words.iter().position(|w| w == "THROUGH" || w == "THRU") {
            Some(at) => {
                let (from, to) = (words[..at].join(" "), words[at + 1..].join(" "));
                let from = Condition::new(self, &format!("{subject} >= {from}")).holds()?;
                let to = Condition::new(self, &format!("{subject} <= {to}")).holds()?;
                Some(from && to)
            }
            None => Condition::new(self, &format!("{subject} = {text}")).holds(),
        }
    }
}

impl OfMicroFocus {
    fn level_78_names(&self) -> Vec<String> {
        self.of_78.iter().cloned().collect()
    }

    /// The value of a constant of level 78, a literal, another constant or a calculation. One whose operators have two
    /// precedences is only known if it has one value by both orders, from the left and by precedence, as LEVEL78-PREC tells
    /// which holds (chq1747658133654).
    fn value_of_78(&self, name: &str, words: &[String]) -> Typed {
        let lookup = |n: &str| match self.perhaps.get(n) {
            Some(why) => Err(why.clone()),
            None => Ok(self.constants.get(n).cloned()),
        };
        let by_precedence = values::value(&words.join(" "), &lookup, Quotients::Cut);
        let is_flat = words.iter().skip(1).step_by(2).all(|w| matches!(w.as_str(), "+" | "-" | "*" | "/")) && words.len() % 2 == 1;
        let mixed = words.iter().any(|w| matches!(w.as_str(), "+" | "-")) && words.iter().any(|w| matches!(w.as_str(), "*" | "/"));
        let from_the_left = || {
            let text = words.iter().enumerate().fold(String::new(), |text, (i, w)| if i > 0 && i % 2 == 0 { format!("({text} {w})") } else { format!("{text} {w}") });
            values::value(&text, &lookup, Quotients::Cut)
        };
        match by_precedence {
            Ok(value) if !mixed || is_flat && from_the_left().as_ref() == Ok(&value) => value,
            Ok(_) => Typed::Unknown(format!("the value of {name} depends on the order of its operators, which LEVEL78-PREC tells (chq1747658133654) and is not followed for $IF")),
            Err(why) => Typed::Unknown(format!("the value of {name} is not known here: {why}")),
        }
    }
}

const NOT_UNDERSTOOD: &str = "its condition is not one which Cobaltite works out here: names and literals which are compared, DEFINED, SET, AND, OR and NOT, without calculations";

/// What `--define` gives a name.
fn of_define(value: &Value) -> Typed {
    value.as_ref().map_or(Typed::Plain, |v| Typed::Given(v.clone()))
}

/// The condition of a directive, or the text where one should be.
fn condition_text(node: &Rc<Tree>) -> String {
    if let Some(condition) = node.child_named("condition").or_else(|| node.child_named("unknown")) {
        return condition.all_text().trim().to_string();
    }
    let text = node.all_text();
    let text = text.trim_start().trim_start_matches(['$', '>']).trim_start();
    text.split_once(char::is_whitespace).map_or(String::new(), |(_, rest)| rest.trim().to_string())
}

/// The directive which `$IF directive SET` names.
fn setting_of(text: &str) -> Option<&str> {
    let at = text.trim_end().len().checked_sub(3)?;
    let (setting, set) = (text.get(..at)?, text.get(at..)?);
    (set.trim_end().eq_ignore_ascii_case("SET") && setting.ends_with([' ', ')', '"', '\''])).then(|| setting.trim())
}

impl Kind {
    fn end(self) -> &'static str {
        match self {
            Kind::Dollar => "$END",
            Kind::If => ">>END-IF",
            Kind::Evaluate => ">>END-EVALUATE",
            Kind::Oracle => "EXEC ORACLE ENDIF",
        }
    }

    fn page(self) -> &'static str {
        match self {
            Kind::Dollar => " (HRLHLHCOMP0M; COBCH0767 \"$END-IF expected\", gsc1742953194279 of the messages of Visual COBOL 12.0)",
            Kind::If => " (GUID-FA468BC8)",
            Kind::Evaluate => " (GUID-6AF0F900)",
            Kind::Oracle => " (GUID-945BCD1F of the Pro*COBOL Programmer's Guide 19)",
        }
    }
}

/// The copybook which a directive is in.
fn copybook_of(directive: &Rc<Tree>) -> Option<Rc<Replaced>> {
    directive.tokens().first().and_then(|t| t.replaced().cloned())
}

/// The file and the line of a directive.
fn place_of(directive: &Rc<Tree>) -> Option<(Option<String>, i32)> {
    directive.tokens().first().map(|t| (t.start().resource_name().map(str::to_string), t.start().linenumber))
}

/// Why Pro*COBOL does not take the name of a symbol: "A DEFINE SYMBOL name beginning with a number, or that includes a dash, causes
/// an unrecoverable error during precompilation" (Programmer's Guide 12.1 to 26, 2.5.2, GUID-1252DB09).
pub fn refused_symbol(name: &str) -> Option<String> {
    (name.starts_with(|c: char| c.is_ascii_digit()) || name.contains('-')).then(|| {
        format!("the symbol {name}, as a name which begins with a digit or has a hyphen is an error for Pro*COBOL (Programmer's Guide, 2.5.2, GUID-1252DB09)")
    })
}

/// A directive with its place, for a message.
fn shown(directive: &Rc<Tree>) -> String {
    let text = directive.all_text().split_whitespace().collect::<Vec<_>>().join(" ");
    // The $ before one of Micro Focus is not in the tree.
    let text = if directive.has_child("mf") && !text.starts_with('$') { format!("${text}") } else { text };
    let place = directive.tokens().first().map(|t| {
        let start = t.start();
        format!("{}line {}: ", start.resource_name().map(|r| format!("{r}: ")).unwrap_or_default(), start.linenumber)
    });
    format!("{}{text}", place.unwrap_or_default())
}

/// The value of a parameter of Micro Focus: TRUE and FALSE in parentheses are B'1' and B'0'
/// (GUID-57C303C9), as the parameters of IBM without a value (`define_options`).
pub fn parameter(value: &str, in_parentheses: bool) -> String {
    match value.trim().to_uppercase().as_str() {
        "TRUE" if in_parentheses => unquoted("B'1'"),
        "FALSE" if in_parentheses => unquoted("B'0'"),
        _ => unquoted(value),
    }
}

fn unquoted(text: &str) -> String {
    text.trim().trim_matches(['"', '\'']).replacen("B\"", "B'", 1)
}

/// The words of a condition: names in uppercase, literals with their quotes.
pub(super) fn words(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut words = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let start = i;
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c == '"' || c == '\'' {
            i += 1;
            while i < chars.len() && chars[i] != c {
                i += 1;
            }
            i = (i + 1).min(chars.len());
            words.push(chars[start..i].iter().collect());
        } else if c.is_alphanumeric() || c == '_' {
            while i < chars.len() && (chars[i].is_alphanumeric() || matches!(chars[i], '_' | '-' | '.')) {
                i += 1;
            }
            // B'1' or X'F1'
            if let Some(quote) = chars.get(i).filter(|c| i == start + 1 && matches!(c, '"' | '\'')) {
                i = chars.iter().skip(i + 1).position(|c| c == quote).map_or(chars.len(), |n| i + n + 2);
            }
            words.push(chars[start..i].iter().collect::<String>().to_uppercase());
        } else {
            i += 1;
            if matches!(c, '<' | '>') && i < chars.len() && matches!(chars[i], '=' | '>') {
                i += 1;
            }
            words.push(chars[start..i].iter().collect());
        }
    }
    words
}

/// Works out a condition. All of its methods give nothing if it is not clear
/// what the outcome is.
struct Condition<'a> {
    of: &'a ConditionalCompilation,
    words: Vec<String>,
    at: usize,
}

impl<'a> Condition<'a> {
    fn new(of: &'a ConditionalCompilation, text: &str) -> Condition<'a> {
        Condition { of, words: words(text), at: 0 }
    }

    fn holds(mut self) -> Option<bool> {
        let holds = self.disjunction()?;
        (self.at == self.words.len()).then_some(holds)
    }

    fn take(&mut self, word: &str) -> bool {
        let is = self.words.get(self.at).is_some_and(|w| w == word);
        self.at += is as usize;
        is
    }

    fn disjunction(&mut self) -> Option<bool> {
        let mut holds = self.conjunction()?;
        while self.take("OR") {
            holds |= self.conjunction()?;
        }
        Some(holds)
    }

    fn conjunction(&mut self) -> Option<bool> {
        let mut holds = self.term()?;
        while self.take("AND") {
            holds &= self.term()?;
        }
        Some(holds)
    }

    fn term(&mut self) -> Option<bool> {
        if self.take("NOT") {
            return self.term().map(|t| !t);
        }
        if self.take("(") {
            let holds = self.disjunction()?;
            return self.take(")").then_some(holds);
        }
        let left = self.words.get(self.at)?.clone();
        self.at += 1;
        self.take("IS");
        let negated = self.take("NOT");
        let known = self.of.variables.get(&left);
        let is_alone = !negated && self.words.get(self.at).is_none_or(|w| matches!(w.as_str(), "AND" | "OR" | ")"));
        let holds = if self.take("DEFINED") || self.take("SET") {
            known.is_some()
        } else if is_alone {
            // Only what is true or false stands alone: a boolean literal (GUID-0A232387), or a
            // variable with one as its value.
            let value = if left.starts_with("B'") || left.starts_with("B\"") { unquoted(&left) } else { known?.clone()? };
            match value.to_uppercase().as_str() {
                "B'1" => true,
                "B'0" => false,
                _ => return None,
            }
        } else {
            let compare = self.comparison()?;
            let right = self.words.get(self.at)?.clone();
            self.at += 1;
            // Anything but a single value is a calculation, which is too rare
            // to bother.
            if self.words.get(self.at).is_some_and(|w| matches!(w.as_str(), "+" | "-" | "*" | "/")) {
                return None;
            }
            match (self.operand(&left), self.operand(&right)) {
                (Some(l), Some(r)) => compare(order(&l, &r)),
                // Without a value there is nothing to compare with.
                _ => return Some(false),
            }
        };
        Some(holds != negated)
    }

    fn operand(&self, word: &str) -> Option<String> {
        if word.contains(['"', '\'']) || word.starts_with(|c: char| c.is_ascii_digit()) {
            return Some(unquoted(word));
        }
        self.of.variables.get(word)?.clone()
    }

    fn comparison(&mut self) -> Option<fn(std::cmp::Ordering) -> bool> {
        use std::cmp::Ordering;
        let word = self.words.get(self.at)?.clone();
        self.at += 1;
        let or_equal = |this: &mut Self| {
            this.take("THAN");
            let found = this.take("OR") && this.take("EQUAL");
            if found {
                this.take("TO");
            }
            found
        };
        Some(match word.as_str() {
            "=" => Ordering::is_eq,
            "<>" => Ordering::is_ne,
            "<" => Ordering::is_lt,
            ">" => Ordering::is_gt,
            "<=" => Ordering::is_le,
            ">=" => Ordering::is_ge,
            "EQUAL" | "EQUALS" => {
                self.take("TO");
                Ordering::is_eq
            }
            "GREATER" if or_equal(self) => Ordering::is_ge,
            "GREATER" => Ordering::is_gt,
            "LESS" if or_equal(self) => Ordering::is_le,
            "LESS" => Ordering::is_lt,
            _ => return None,
        })
    }
}

fn order(left: &str, right: &str) -> std::cmp::Ordering {
    match (left.parse::<f64>(), right.parse::<f64>()) {
        (Ok(l), Ok(r)) => l.total_cmp(&r),
        _ => left.cmp(right),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn holds(text: &str) -> Option<bool> {
        let mut c = ConditionalCompilation::default();
        c.define("OS", Some("UNIX".into()));
        c.define("LEVEL", Some("5".into()));
        c.define("DEBUG", None);
        c.define("ON", Some(unquoted("B'1'")));
        c.define("NO", Some(unquoted("B'0'")));
        Condition::new(&c, text).holds()
    }

    #[test]
    fn conditions() {
        for text in [
            "OS DEFINED",
            "os is defined",
            "WIN NOT DEFINED",
            "WIN IS NOT SET",
            "DEBUG SET",
            "OS = \"UNIX\"",
            "OS = 'UNIX' AND LEVEL > 4",
            "LEVEL IS GREATER THAN OR EQUAL TO 5",
            "LEVEL < 10",
            "LEVEL NOT EQUAL TO 4",
            "NOT (LEVEL = 4 OR OS = 'WIN')",
            "LEVEL <> 4",
            "ON AND (ON) AND NOT NO",
            "ON = B'1' AND NO <> b\"1\"",
            // A boolean literal stands alone too (GUID-0A232387).
            "B\"1\"",
            "NOT B\"0\" AND b'1'",
        ] {
            assert_eq!(holds(text), Some(true), "{text}");
        }
        for text in ["WIN DEFINED", "OS = 'WIN'", "WIN = 'X'", "LEVEL = 4 OR LEVEL < 2", "B\"0\"", "NOT B'1'"] {
            assert_eq!(holds(text), Some(false), "{text}");
        }
        for text in ["", "OS LIKE 'U'", "LEVEL = 4 + 1", "LEVEL", "ON AND LEVEL", "SOMETHING"] {
            assert_eq!(holds(text), None, "{text}");
        }
    }
}
