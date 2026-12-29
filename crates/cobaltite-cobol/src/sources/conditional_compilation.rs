//! Conditional compilation: which lines does a compiler get to see, given the
//! `>>IF` and `>>EVALUATE` directives of ISO COBOL, and the `$IF` of Micro
//! Focus?
//!
//! Java did not look at this; it parsed the text of all branches. That fails
//! when these hold things like alternative headers or documentation.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::data::{Data, NodeName};
use cobaltite_core::trees::{constant_of_directive, Tree};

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
    /// We can't tell which branch counts, and so all of them do.
    Unclear,
}

struct Block {
    branch: Branch,
    /// What `>>EVALUATE` compares with; `None` for `TRUE` and `FALSE`, and for `>>IF`.
    subject: Option<String>,
    /// `>>EVALUATE FALSE` of Micro Focus: a `>>WHEN` is taken when its condition is false
    /// (GUID-6AF0F900).
    negated: bool,
}

#[derive(Default)]
pub struct ConditionalCompilation {
    variables: HashMap<String, Value>,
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
        match kind.name().unwrap_or_default() {
            "if" => {
                let holds = self.condition_of(&kind);
                self.open(holds, None);
            }
            "elseIf" => {
                let holds = self.condition_of(&kind);
                self.next_branch(holds);
            }
            "else" => self.next_branch(Some(true)),
            "endIf" | "end" | "endEvaluate" => {
                self.blocks.pop();
            }
            "evaluate" => {
                let subject = kind.child_named("condition").map(|c| c.all_text());
                let negated = kind.has_child("false");
                let clear = subject.is_some() || kind.has_child("true") || negated;
                self.blocks.push(Block { branch: if clear { Branch::Waiting } else { Branch::Unclear }, subject, negated });
            }
            "when" => {
                let holds = self.when(&kind);
                self.next_branch(holds);
            }
            "define" if self.is_active() => self.define_from(&kind),
            "set" if self.is_active() => {
                self.define_from(&kind);
                self.define_constants(&kind);
            }
            _ => return false,
        }
        !matches!(kind.name(), Some("define" | "set"))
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
                    self.define(&symbol(), None);
                }
                false
            }
            "ifdef" | "ifndef" => {
                let holds = if self.is_active() { self.is_defined(&kind, &symbol()) } else { Some(false) };
                self.open(holds.map(|defined| defined == kind.is_node_named("ifdef")), None);
                true
            }
            "otherwise" => {
                self.next_branch(Some(true));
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
        if self.variables.contains_key(&symbol) {
            return Some(true);
        }
        let unclear = PREDEFINED.contains(&symbol.as_str());
        let mark = NodeName::new(condition.namespace().unwrap_or_default(), if unclear { "unclear" } else { "undefined" });
        condition.add_child(Tree::new(Data::Start(mark)));
        (!unclear).then_some(false)
    }

    fn open(&mut self, holds: Option<bool>, subject: Option<String>) {
        let branch = match holds {
            Some(true) => Branch::Taken,
            Some(false) => Branch::Waiting,
            None => Branch::Unclear,
        };
        self.blocks.push(Block { branch, subject, negated: false });
    }

    fn next_branch(&mut self, holds: Option<bool>) {
        let Some(block) = self.blocks.last_mut() else { return };
        block.branch = match (block.branch, holds) {
            (Branch::Unclear, _) | (Branch::Waiting, None) => Branch::Unclear,
            (Branch::Taken | Branch::Done, _) => Branch::Done,
            (Branch::Waiting, Some(true)) => Branch::Taken,
            (Branch::Waiting, Some(false)) => Branch::Waiting,
        };
    }

    fn define_from(&mut self, node: &Rc<Tree>) {
        let Some(name) = node.child_named("cdfVariable").map(|n| n.all_text()) else { return };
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

    fn condition_of(&self, node: &Rc<Tree>) -> Option<bool> {
        let text = node.child_named("condition")?.all_text();
        if self.has_not_known(node, &text) {
            return None;
        }
        Condition::new(self, &text).holds()
    }

    fn when(&self, node: &Rc<Tree>) -> Option<bool> {
        if node.has_child("other") {
            return Some(true);
        }
        let text = node.child_named("condition")?.all_text();
        let subject_text = self.blocks.last().and_then(|b| b.subject.clone()).unwrap_or_default();
        if self.has_not_known(node, &format!("{subject_text} {text}")) {
            return None;
        }
        let Some(subject) = self.blocks.last().and_then(|b| b.subject.as_ref()) else {
            let negated = self.blocks.last().is_some_and(|b| b.negated);
            return Condition::new(self, &text).holds().map(|holds| holds != negated);
        };
        let words = words(&text);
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
fn words(text: &str) -> Vec<String> {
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
