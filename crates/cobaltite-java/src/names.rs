//! Names for Java.

use std::collections::HashSet;

const RESERVED: [&str; 62] = [
    "abstract", "assert", "boolean", "break", "byte", "case", "catch", "char", "class", "const", "continue", "default",
    "do", "double", "else", "enum", "extends", "false", "final", "finally", "float", "for", "goto", "if", "implements",
    "import", "instanceof", "int", "interface", "long", "native", "new", "null", "package", "private", "protected",
    "public", "record", "return", "short", "static", "strictfp", "super", "switch", "synchronized", "this", "throw",
    "throws", "transient", "true", "try", "var", "void", "volatile", "while", "yield", "args", "program", "_", "sealed",
    // A field with this name hides the packages.
    "permits", "java",
];

/// The classes of java.lang which the runtime uses by their simple names. A class of this name in the package without a name, or
/// in a program, would hide them there. The runtime has the other ones in full (`java.lang.Error`), as programs of these names are
/// translated with their own: put no name here without need, for it changes the class to start.
pub(crate) const JAVA_LANG: [&str; 40] = [
    "ArithmeticException", "AssertionError", "AutoCloseable", "Boolean", "Character", "CharSequence", "Class", "ClassCastException",
    "ClassNotFoundException", "Comparable", "Double", "Exception", "ExceptionInInitializerError", "Float",
    "IllegalArgumentException", "IllegalStateException", "IndexOutOfBoundsException", "Integer",
    "LinkageError", "Long", "Math", "NoSuchFieldException", "NoSuchMethodException", "Number", "NumberFormatException", "Object", "OutOfMemoryError", "Override",
    "ReflectiveOperationException", "Runtime", "RuntimeException",
    "Short", "StackTraceElement", "StackWalker", "String", "StringBuilder", "SuppressWarnings",
    "System", "Thread", "Throwable",
];

/// The classes which the translation imports, see `Translator::class`.
pub(crate) const IMPORTED: [&str; 5] = ["BigDecimal", "RoundingMode", "LocalDate", "Arrays", "Objects"];

/// Prefixes which only tell that it is working storage, and nothing to a
/// reader of Java.
const PREFIXES: [&str; 4] = ["WS-", "LS-", "WK-", "W-"];

/// The methods which a `Cobol.Area` has without a parameter, as the one of an item has none, and those with the names of its own.
pub(crate) const AREA: [&str; 25] = [
    "text", "set", "get", "put", "part", "initialize", "getClass", "hashCode", "equals", "toString", "clone", "finalize",
    "notify", "notifyAll", "wait", "size", "address", "fromCopy", "room", "rawText", "saved", "forget", "now", "isThere", "checkAddress",
];

/// The words of a name. Numbers in front, as in `1000-INIT`, go to the end.
fn words(name: &str) -> Vec<String> {
    let clean: String = name.chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).collect();
    let mut words: Vec<String> = clean.split('-').filter(|w| !w.is_empty()).map(str::to_lowercase).collect();
    let is_number = |w: &String| w.starts_with(|c: char| c.is_ascii_digit());
    if let Some(n) = words.iter().position(|w| !is_number(w)) {
        words.rotate_left(n);
    }
    words
}

fn capital(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map(|c| c.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

fn with_letter(name: String, letter: &str) -> String {
    if name.starts_with(char::is_alphabetic) { name } else { format!("{letter}{name}") }
}

/// `CustomerRecord`
pub(crate) fn class_name(name: &str) -> String {
    with_letter(words(name).iter().map(|w| capital(w)).collect(), "P")
}

/// `customerRecord`
pub(crate) fn camel(name: &str) -> String {
    let words = words(name);
    let out = words.iter().enumerate().map(|(i, w)| if i == 0 { w.clone() } else { capital(w) }).collect();
    with_letter(out, "p")
}

/// `CUSTOMER_RECORD`
pub(crate) fn constant(name: &str) -> String {
    with_letter(words(name).join("_").to_uppercase(), "P_")
}

pub(crate) fn without_prefix(name: &str) -> &str {
    PREFIXES.iter().find_map(|p| name.strip_prefix(p)).filter(|n| !n.is_empty()).unwrap_or(name)
}

/// The first word which all of several names have, with the hyphen: the fields
/// of a class do not need it. Nothing if there would not be a name any more.
pub(crate) fn common_prefix<'n>(names: &[&'n str]) -> &'n str {
    let Some(end) = names.first().filter(|_| names.len() > 1).and_then(|n| n.find('-')) else { return "" };
    let prefix = &names[0][..=end];
    let is_common = |n: &&str| n.strip_prefix(prefix).is_some_and(|rest| rest.starts_with(|c: char| c.is_alphabetic()));
    if names.iter().all(is_common) { prefix } else { "" }
}

/// Names which have to be different from each other.
#[derive(Clone, Default, Debug)]
pub(crate) struct Scope(HashSet<String>);

/// The names which the classes of the runtime and of Java have: no class of a program takes one of these.
pub(crate) fn program_scope() -> Scope {
    let mut scope = Scope::with(&[
        "Cobol", "CobolFile", "KeyedFile", "CobolSort", "CobolSwitches", "CobolUnit", "CobaltiteUnitTest", "HexFloat", "Functions", "CobolSql",
        "CobolMarkup", "CobolDescription", "CobolDatabase", "CobolLibrary", "CobolByteFiles", "CobolWholeFiles", "Unspecified", "Factory", "Instance",
    ]);
    JAVA_LANG.iter().chain(&IMPORTED).for_each(|n| scope.reserve(n));
    scope
}

impl Scope {
    pub fn with(names: &[&str]) -> Scope {
        Scope(names.iter().map(|n| n.to_string()).collect())
    }

    /// For a name which nothing else can have.
    pub fn reserve(&mut self, name: &str) {
        self.0.insert(name.to_string());
    }

    fn is_free(&self, name: &str) -> bool {
        !self.0.contains(name) && !RESERVED.contains(&name)
    }

    /// The name, or one like it if it is taken.
    pub fn add(&mut self, name: &str) -> String {
        let free = std::iter::once(name.to_string())
            .chain((2..).map(|i| format!("{name}{i}")))
            .find(|n| self.is_free(n))
            .expect("there is always another number");
        self.0.insert(free.clone());
        free
    }

    /// The name of a method for an item in a `Cobol.Area`, with the one which
    /// sets it, and the one for its characters.
    pub fn add_method(&mut self, name: &str, has_text: bool) -> String {
        let full = camel(name);
        let all = |n: &String| {
            let more = has_text.then(|| format!("{n}Text"));
            [n.clone(), crate::areas::setter(n)].into_iter().chain(more).collect::<Vec<_>>()
        };
        let free = [camel(without_prefix(name)), full.clone()]
            .into_iter()
            .chain((2..).map(|i| format!("{full}{i}")))
            .find(|n| !AREA.contains(&&**n) && all(n).iter().all(|n| self.is_free(n)))
            .expect("there is always another number");
        self.0.extend(all(&free));
        free
    }

    /// The name of an item, if possible without its prefix.
    pub fn add_item(&mut self, name: &str) -> String {
        let short = camel(without_prefix(name));
        if self.is_free(&short) { self.add(&short) } else { self.add(&camel(name)) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The class of a group extends `Cobol.Area`: an item with the name of a method there, as SIZE in the group of CBL_CHECK_FILE_EXIST
    /// (HRCLRHCALL1I), has another name, else javac refuses the class.
    #[test]
    fn items_have_no_name_of_a_method_of_the_area() {
        let source = include_str!("Cobol.java").replace("\r\n", "\n");
        let area = source.split("\n    static class Area {\n").nth(1).unwrap().split("\n    }\n").next().unwrap();
        let methods: Vec<&str> = area.lines().filter(|l| l.starts_with("        ") && !l.starts_with("         ") && l.ends_with("() {") && !l.contains("private "))
            .map(|l| l.trim_end_matches("() {").rsplit(' ').next().unwrap()).collect();
        assert!(methods.contains(&"size") && methods.contains(&"address"), "{methods:?}");
        assert_eq!(methods.iter().filter(|m| !AREA.contains(m)).collect::<Vec<_>>(), [&""; 0]);
    }

    #[test]
    fn names() {
        assert_eq!(camel("CALC-TOTAL"), "calcTotal");
        assert_eq!(camel("1000-INIT-FILES"), "initFiles1000");
        assert_eq!(camel("100"), "p100");
        assert_eq!(class_name("PAY01"), "Pay01");
        assert_eq!(constant("2000-READ"), "READ_2000");
        let mut s = Scope::default();
        assert_eq!(s.add_item("WS-COUNT"), "count");
        assert_eq!(s.add_item("COUNT"), "count2");
        assert_eq!(s.add_item("WS-CLASS"), "wsClass");
    }

    /// The words of a Java source which are the names of classes: not in comments and texts, nor after a point.
    fn class_words(source: &str) -> HashSet<String> {
        let mut out = HashSet::new();
        let mut rest = source;
        let mut before = ' ';
        while let Some(c) = rest.chars().next() {
            let size = if rest.starts_with("/*") {
                rest.find("*/").unwrap() + 2
            } else if rest.starts_with("//") {
                rest.find('\n').unwrap_or(rest.len())
            } else if c == '"' || c == '\'' {
                let mut end = 1;
                while !rest[end..].starts_with(c) {
                    end += rest[end..].chars().take(if rest[end..].starts_with('\\') { 2 } else { 1 }).map(char::len_utf8).sum::<usize>();
                }
                end + 1
            } else if c.is_alphanumeric() || c == '_' {
                let end = rest.find(|d: char| !d.is_alphanumeric() && d != '_').unwrap_or(rest.len());
                if c.is_uppercase() && before != '.' {
                    out.insert(rest[..end].to_string());
                }
                end
            } else {
                c.len_utf8()
            };
            before = rest[..size].chars().next_back().unwrap();
            rest = &rest[size..];
        }
        out
    }

    /// Every class of java.lang (Java 17) which the runtime uses is kept from the programs, and no other one.
    #[test]
    fn the_runtime_uses_these_of_java_lang() {
        let lang = "AbstractMethodError AbstractStringBuilder Appendable ApplicationShutdownHooks ArithmeticException ArrayIndexOutOfBoundsException ArrayStoreException AssertionError AssertionStatusDirectives AutoCloseable Boolean BootstrapMethodError Byte Character CharacterData CharacterDataPrivateUse CharacterDataUndefined CharacterName CharSequence Class ClassCastException ClassCircularityError ClassFormatError ClassLoader ClassNotFoundException ClassValue Cloneable CloneNotSupportedException Comparable Compiler CompoundEnumeration ConditionalSpecialCasing Deprecated Double Enum EnumConstantNotPresentException Error Exception ExceptionInInitializerError FdLibm Float FunctionalInterface IllegalAccessError IllegalAccessException IllegalArgumentException IllegalCallerException IllegalMonitorStateException IllegalStateException IllegalThreadStateException IncompatibleClassChangeError IndexOutOfBoundsException InheritableThreadLocal InstantiationError InstantiationException Integer InternalError InterruptedException Iterable LayerInstantiationException LinkageError LiveStackFrame LiveStackFrameInfo Long Math Module ModuleLayer NamedPackage NegativeArraySizeException NoClassDefFoundError NoSuchFieldError NoSuchFieldException NoSuchMethodError NoSuchMethodException NullPointerException Number NumberFormatException Object OutOfMemoryError Override Package Process ProcessBuilder ProcessEnvironment ProcessHandle ProcessHandleImpl ProcessImpl PublicMethods Readable Record ReflectiveOperationException Runnable Runtime RuntimeException RuntimePermission SafeVarargs SecurityException SecurityManager Short Shutdown StackFrameInfo StackOverflowError StackStreamFactory StackTraceElement StackWalker StrictMath String StringBuffer StringBuilder StringCoding StringConcatHelper StringIndexOutOfBoundsException SuppressWarnings System Terminator Thread ThreadDeath ThreadGroup ThreadLocal Throwable TypeNotPresentException UnknownError UnsatisfiedLinkError UnsupportedClassVersionError UnsupportedOperationException VerifyError VersionProps VirtualMachineError Void WeakPairMap";
        let sources = [
            crate::SQL, crate::DESCRIPTION, crate::DATABASE, crate::UNSPECIFIED, crate::MARKUP, crate::RUNTIME, crate::FILES, crate::KEYED_FILES,
            crate::SORT, crate::FLOATS, crate::FUNCTIONS, crate::UNIT_TEST, include_str!("CobolLibrary.java"),
            include_str!("CobolByteFiles.java"), include_str!("CobolWholeFiles.java"),
        ];
        let words: HashSet<String> = sources.iter().flat_map(|s| class_words(s)).collect();
        let used: Vec<&str> = lang.split(' ').filter(|n| words.contains(*n)).collect();
        assert_eq!(used, JAVA_LANG);
    }
}
