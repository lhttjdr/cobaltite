//! First pass: collects all definitions.

use std::collections::HashMap;
use std::rc::Rc;

use cobaltite_core::data::TokenRef;
use cobaltite_core::trees::Tree;

use crate::syntax::*;
use crate::*;

pub(crate) fn programs(tree: &Rc<Tree>, parent: Option<ProgramId>, model: &mut Model) {
    for c in tree.children() {
        if is_unit(&c) {
            let id = model.programs.len();
            let p = program(&c, parent, &model.programs);
            model.programs.push(p);
            programs(&c, Some(id), model);
        } else {
            programs(&c, parent, model);
        }
    }
}

/// Like [`first_below`], but stays out of nested programs.
fn part(unit: &Rc<Tree>, name: &str) -> Option<Rc<Tree>> {
    unit.children().iter().filter(|c| !is_unit(c)).find_map(|c| {
        if c.is_node_named(name) { Some(c.clone()) } else { part(c, name) }
    })
}

/// `before`: the programs of the file which come before this one.
fn program(unit: &Rc<Tree>, parent: Option<ProgramId>, before: &[Program]) -> Program {
    let name = part(unit, "identificationDivision")
        .and_then(|d| first_below(&d, "programName").or_else(|| first_below(&d, "name")))
        .map(|n| name_of(&n).trim_matches(['"', '\'']).to_string())
        .unwrap_or_default();
    let contained = ["classDefinition", "valueTypeDefinition", "interfaceDefinition"];
    let is_object = contained.iter().any(|n| unit.has_child(n))
        || ["factoryDefinition", "instanceDefinition", "propertyDefinition"].iter().any(|n| unit.is_node_named(n));
    let mut p = Program {
        name,
        parent,
        node: unit.clone(),
        is_object,
        is_initial: part(unit, "programIdParagraph").is_some_and(|i| says(&i, "INITIAL")),
        all_intrinsic: false,
        pictures: PictureSettings::default(),
        items: Vec::new(),
        conditions: Vec::new(),
        indexes: Vec::new(),
        constants: Vec::new(),
        files: Vec::new(),
        procedures: Vec::new(),
        others: Vec::new(),
        references: Vec::new(),
        flow: Flow::default(),
        uses: Vec::new(),
        calls: Vec::new(),
        entries: Vec::new(),
        pending: Vec::new(),
        issues: Vec::new(),
        gaps: Vec::new(),
        utf32_alphabets: Vec::new(),
        names: HashMap::new(),
    };
    if let Some(n) = part(unit, "classIdParagraph").and_then(|i| first_below(&i, "typeParameterizedName")) {
        p.other(&n, "class");
    }
    if let Some(d) = part(unit, "environmentDivision") {
        p.environment(&d);
    }
    if let Some(d) = part(unit, "dataDivision") {
        let (section, file, open, last) = (Section::Other, None, Vec::new(), None);
        DataBuilder { p: &mut p, before, section, file, open, last, after_gap: false }.walk(&d);
    }
    if let Some(d) = part(unit, "procedureDivision") {
        p.collect_procedures(&d, None);
    }
    p
}

impl Program {
    fn define(&mut self, name: &str, definition: Definition) {
        self.names.entry(name.to_string()).or_default().push(definition);
    }

    fn other(&mut self, node: &Rc<Tree>, kind: &'static str) {
        let name = name_of(node);
        self.others.push(OtherName { name: name.clone(), name_node: node.clone(), kind });
        self.define(&name, Definition::Other(self.others.len() - 1));
    }

    fn environment(&mut self, node: &Rc<Tree>) {
        // The grammar skips the rest of the paragraph if it comes across
        // something it does not know.
        if node.is_node_named("specialNamesParagraph") && has_own_text(node) {
            self.gaps.push(node.clone());
        }
        for c in node.children() {
            match c.name().unwrap_or_default() {
                "copyStatement" if was_expanded(&c) => {}
                "copyStatement" => self.gaps.push(c.clone()),
                _ if is_skipped_text(&c) => self.gaps.push(c.clone()),
                "decimalIsComma" => self.pictures.decimal_point_is_comma = true,
                "currencySignIs" => self.currency(&c),
                "alphabetIs" => {
                    self.first_identifier(&c, "alphabet name");
                    let utf32 = first_below(&c, "alphabetType").is_some_and(|t| name_of(&t).starts_with("UTF32"));
                    if let Some(n) = first_below(&c, "identifier").filter(|_| utf32) {
                        self.utf32_alphabets.push(name_of(&n));
                    }
                }
                "classSpecifier" => self.first(&c, "className", "class"),
                "interfaceSpecifier" => self.first(&c, "interfaceName", "interface"),
                "delegateSpecifier" => self.first(&c, "delegateName", "delegate"),
                "enumSpecifier" => self.first(&c, "enumName", "enumeration"),
                "propertySpecifier" => self.first(&c, "propertyName", "property"),
                "functionSpecifier" => {
                    self.all_intrinsic |= says(&c, "ALL");
                    for n in c.children_named("functionName") {
                        let kind = if functions::is_intrinsic(&name_of(&n)) { "intrinsic function" } else { "function" };
                        self.other(&n, kind);
                    }
                }
                "classIs" => self.first_identifier(&c, "class name"),
                "localeIs" => self.first_identifier(&c, "locale name"),
                "mnemonicName" => self.other(&c, "mnemonic name"),
                "conditionName" => self.other(&c, "switch condition"),
                "symbolicConstantIs" => {
                    for w in c.children_named("symbolicConstant") {
                        self.other(&w, "symbolic constant");
                    }
                }
                "positioningUnitIs" | "printingModeIs" => {}
                "symbolicChars" => {
                    for w in all_below(&c, "cobolWord") {
                        self.other(&w, "symbolic character");
                    }
                }
                "selectStatement" => {
                    if let Some(n) = first_below(&c, "fileName") {
                        let f = self.file(&n);
                        self.files[f].select = Some(c.clone());
                    }
                }
                _ => self.environment(&c),
            }
        }
    }

    fn first_identifier(&mut self, node: &Rc<Tree>, kind: &'static str) {
        self.first(node, "identifier", kind);
    }

    fn first(&mut self, node: &Rc<Tree>, name: &str, kind: &'static str) {
        if let Some(n) = first_below(node, name) {
            self.other(&n, kind);
        }
    }

    /// CURRENCY SIGN IS literal [WITH PICTURE SYMBOL literal]
    fn currency(&mut self, node: &Rc<Tree>) {
        let clause = first_below(node, "symbol").or_else(|| first_below(node, "sign"));
        let literal = clause.and_then(|c| first_below(&c, "literal"));
        let symbol = literal.map(|l| text_of(&l)).and_then(|t| t.trim_matches(['"', '\'']).chars().next());
        if let Some(c) = symbol {
            if self.pictures.currency == PictureSettings::default().currency {
                self.pictures.currency.clear();
            }
            self.pictures.currency.push(c);
        }
    }

    /// The file with the name in `node`, which is added if needed.
    fn file(&mut self, node: &Rc<Tree>) -> usize {
        let name = name_of(node);
        if let Some(i) = self.files.iter().position(|f| f.name == name) {
            return i;
        }
        self.files.push(File {
            name: name.clone(),
            name_node: node.clone(),
            select: None,
            description: None,
            is_sort_file: false,
            global: false,
            records: Vec::new(),
        });
        let i = self.files.len() - 1;
        self.define(&name, Definition::File(i));
        i
    }

    fn collect_procedures(&mut self, node: &Rc<Tree>, section: Option<usize>) {
        for c in node.children() {
            let (name, is_section) = match c.name().unwrap_or_default() {
                "section" | "declarativeSection" => ("sectionName", true),
                "paragraph" => ("paragraphName", false),
                // Statements do not contain procedures.
                "sentence" => continue,
                _ if is_unit(&c) => continue,
                "copyStatement" => {
                    if !was_expanded(&c) {
                        self.gaps.push(c.clone());
                    }
                    continue;
                }
                _ => {
                    self.collect_procedures(&c, section);
                    continue;
                }
            };
            let Some(name_node) = first_below(&c, name) else { continue };
            self.procedures.push(Procedure {
                name: name_of(&name_node),
                node: c.clone(),
                name_node,
                is_section,
                section: if is_section { None } else { section },
            });
            if is_section {
                self.collect_procedures(&c, Some(self.procedures.len() - 1));
            }
        }
    }
}

/// Did the preprocessor put the text of the copybook after this statement ?
/// (An empty copybook looks like a missing one.)
pub(crate) fn was_expanded(copy: &Rc<Tree>) -> bool {
    let Some(start) = copy.start_position() else { return false };
    let Some(next) = token_after(copy) else { return false };
    let mut replaced = next.replaced();
    while let Some(r) = replaced {
        if r.start.position_in_file == start.position_in_file && r.start.resource_name() == start.resource_name() {
            return true;
        }
        replaced = r.context.as_ref();
    }
    false
}

/// The first token after a node.
fn token_after(node: &Rc<Tree>) -> Option<TokenRef> {
    let mut node = node.clone();
    while let Some(parent) = node.parent() {
        let siblings = parent.children().into_iter().skip(node.child_index() as usize + 1);
        if let Some(t) = siblings.into_iter().find_map(|s| s.raw_start_token()) {
            return Some(t);
        }
        node = parent;
    }
    None
}

struct DataBuilder<'a> {
    p: &'a mut Program,
    before: &'a [Program],
    section: Section,
    file: Option<usize>,
    /// The items which are still open, from the level 01 item inwards.
    open: Vec<ItemId>,
    last: Option<ItemId>,
    after_gap: bool,
}

impl DataBuilder<'_> {
    fn enter(&mut self, section: Section, node: &Rc<Tree>) {
        self.section = section;
        self.file = None;
        self.open.clear();
        self.last = None;
        self.walk(node);
    }

    fn walk(&mut self, node: &Rc<Tree>) {
        for c in node.children() {
            match c.name().unwrap_or_default() {
                "fileSection" => self.enter(Section::File, &c),
                "workingStorageSection" => self.enter(Section::WorkingStorage, &c),
                "localStorageSection" => self.enter(Section::LocalStorage, &c),
                "linkageSection" => self.enter(Section::Linkage, &c),
                "communicationSection" | "reportSection" | "screenSection" | "threadLocalStorageSection"
                | "objectStorageSection" | "basedStorageSection" | "constantSection" | "windowSection" => self.enter(Section::Other, &c),
                "fdFileDescriptionEntry" | "sdFileDescriptionEntry" => self.file_description(&c),
                "dataDescriptionEntry" => self.entry(&c),
                "constantEntry" => self.constant(&c),
                "communicationDescriptionEntry" => {
                    for n in all_below(&c, "cdName") {
                        self.p.other(&n, "communication description");
                    }
                    for n in all_below(&c, "dataName") {
                        self.p.other(&n, "communication field");
                    }
                }
                "reportDescriptionEntry" => {
                    if let Some(n) = first_below(&c, "reportName") {
                        self.p.other(&n, "report");
                    }
                }
                "reportGroupDescriptionEntry" => {
                    if let Some(n) = c.child_named("dataName") {
                        self.p.other(&n, "report group");
                    }
                }
                "screenDescriptionEntry" | "windowDescriptionEntry" => {
                    if let Some(n) = c.child_named("screenName") {
                        self.p.other(&n, "screen item");
                    }
                }
                "copyStatement" if was_expanded(&c) => {}
                "copyStatement" => self.gap(&c),
                _ if is_skipped_text(&c) => self.gap(&c),
                "execSQLStatement" => {
                    if says(&c, "SQLCA") || says(&c, "SQLDA") {
                        // These are known to be records of their own.
                        self.p.gaps.push(c.clone());
                    } else if says(&c, "INCLUDE") {
                        self.gap(&c);
                    }
                }
                _ => self.walk(&c),
            }
        }
    }

    /// What is missing here may belong to the items which are still open.
    fn gap(&mut self, node: &Rc<Tree>) {
        self.p.gaps.push(node.clone());
        for &i in &self.open {
            self.p.items[i].incomplete = true;
        }
        self.after_gap = true;
    }

    fn file_description(&mut self, node: &Rc<Tree>) {
        let Some(name) = first_below(node, "fileName") else { return };
        let f = self.p.file(&name);
        let file = &mut self.p.files[f];
        file.description = Some(node.clone());
        file.is_sort_file = node.is_node_named("sdFileDescriptionEntry");
        file.global = first_below(node, "globalClause").is_some();
        self.file = Some(f);
        self.open.clear();
        self.last = None;
    }

    fn constant(&mut self, node: &Rc<Tree>) {
        let Some(name_node) = node.child_named("entryName") else { return };
        let name = name_of(&name_node);
        let value = ["constantValueClause", "literal", "identifier"].iter().find_map(|n| node.child_named(n));
        let value = value.map(|v| first_below(&v, "literal").unwrap_or(v)).map(|v| text_of(&v)).unwrap_or_default();
        self.p.constants.push(Constant {
            name: name.clone(),
            node: node.clone(),
            name_node,
            global: node.has_child("globalClause"),
            value,
        });
        self.p.define(&name, Definition::Constant(self.p.constants.len() - 1));
    }

    /// How sure we are that something missing before this point is an error.
    fn certainty(&self) -> Certainty {
        if self.p.gaps.is_empty() { Certainty::Sure } else { Certainty::Unsure }
    }

    fn entry(&mut self, node: &Rc<Tree>) {
        let Some(level) = node.child_named("levelNumber").and_then(|n| text_of(&n).parse::<u32>().ok()) else {
            self.gap(node);
            return;
        };
        let name_node = node.child_named("entryName").filter(|n| name_of(n) != "FILLER");
        if level == 88 {
            return self.condition(node, name_node);
        }

        // Find what it is a part of.
        let parent = match level {
            1 | 77 => {
                self.open.clear();
                None
            }
            66 => self.open.first().copied(),
            _ => {
                while self.open.last().is_some_and(|&i| self.p.items[i].level >= level) {
                    self.open.pop();
                }
                self.open.last().copied()
            }
        };
        if parent.is_none() && !matches!(level, 1 | 77) {
            // Happens after a COPY, or when a copybook is analysed by itself.
            let certainty = self.certainty();
            self.p.issue(certainty, node, format!("level {level:02} item without a level 01 item"));
            if level == 66 {
                return;
            }
        }

        let id = self.p.items.len();
        let item = self.item(node, level, name_node, parent);
        let name = item.name.clone();
        self.p.items.push(item);
        if let Some(name) = &name {
            self.p.define(name, Definition::Item(id));
        }
        for n in all_below(node, "indexedBy").iter().flat_map(|n| all_below(n, "indexName")) {
            let name = name_of(&n);
            self.p.indexes.push(Index { name: name.clone(), name_node: n, item: id });
            self.p.define(&name, Definition::Index(self.p.indexes.len() - 1));
        }

        if level == 66 {
            self.p.items[id].renames = self.renames(node, id);
            return;
        }
        match parent {
            Some(parent) => self.p.items[parent].children.push(id),
            None => {
                if let Some(f) = self.file {
                    self.p.files[f].records.push(id);
                }
            }
        }
        if let Some(clause) = node.child_named("redefinesClause") {
            self.redefines(&clause, id);
        }
        self.varying(node, id);
        self.sql_type(node, id);
        self.typed(node, id);
        self.open.push(id);
        self.last = Some(id);
    }

    /// TYPE, USAGE with the name of a type, and SAME AS: the item gets what the
    /// other one has, and copies of all in it.
    fn typed(&mut self, node: &Rc<Tree>, id: ItemId) {
        let type_name = node.child_named("typeNameTypeClause").and_then(|c| c.child_named("typeName"));
        let usage = || first_below(&node.child_named("usageClause")?, "typedefName");
        let same = || node.child_named("sameAsClause").and_then(|c| c.child_named("dataName"));
        let (name_node, found) = if let Some(n) = type_name.or_else(usage) {
            let found = self.type_called(&name_of(&n), id);
            (n, found)
        } else if let Some(n) = same() {
            let found = self.item_called(&name_of(&n), id);
            (n, found)
        } else {
            return;
        };
        let Some((program, source)) = found else { return };
        let outcome = Outcome::Resolved(Target { program, definition: Definition::Item(source) });
        let name = name_of(&name_node);
        self.p.references.push(Reference { name, qualifiers: Vec::new(), node: name_node, outcome });
        self.copy(program, source, id);
    }

    /// An earlier TYPEDEF, in this program or a global one around it.
    fn type_called(&self, name: &str, id: ItemId) -> Option<(ProgramId, ItemId)> {
        let is_type = |x: &DataItem| x.is_type() && x.name.as_deref() == Some(name);
        if let Some(i) = self.p.items[..id].iter().position(is_type) {
            return Some((self.before.len(), i));
        }
        let mut around = self.p.parent;
        while let Some(program) = around {
            let p = &self.before[program];
            if let Some(i) = p.items.iter().position(|x| is_type(x) && (x.global || p.is_object)) {
                return Some((program, i));
            }
            around = p.parent;
        }
        None
    }

    /// The only earlier item with this name which is already complete.
    fn item_called(&self, name: &str, id: ItemId) -> Option<(ProgramId, ItemId)> {
        let is_open = |i: ItemId| self.open.contains(&i) && self.p.items[id].parent.is_some();
        let mut found = (0..id).filter(|&i| {
            self.p.items[i].name.as_deref() == Some(name) && self.p.items[i].level != 66 && !self.p.is_in_type(i) && !is_open(i)
        });
        let one = found.next()?;
        found.next().is_none().then_some((self.before.len(), one))
    }

    fn copy(&mut self, program: ProgramId, source: ItemId, id: ItemId) {
        let of = if program == self.before.len() { &*self.p } else { &self.before[program] };
        let mut all = Vec::new();
        collect(of, source, &mut all);
        if of.items[source].parent.is_none() {
            all.extend((0..of.items.len()).filter(|&i| of.items[i].level == 66 && of.items[i].parent == Some(source)));
        }
        let first = self.p.items.len();
        let mut copies: HashMap<ItemId, ItemId> = all.iter().enumerate().map(|(n, &i)| (i, first + n)).collect();
        copies.insert(source, id);

        let from = of.items[source].clone();
        let base = |level: u32| if level == 77 { 1 } else { level };
        let to = &self.p.items[id];
        let (level, section, sign) = (base(to.level), self.section, from.sign.or(to.sign));
        let (synchronized, utf32) = (from.synchronized || to.synchronized, from.utf32 || to.utf32);
        let copied = |i: ItemId| DataItem {
            level: match of.items[i].level {
                66 => 66,
                l => (level + l.saturating_sub(base(from.level))).min(49),
            },
            parent: of.items[i].parent.map(|p| copies[&p]),
            children: of.items[i].children.iter().map(|c| copies[c]).collect(),
            section,
            file: None,
            redefines: of.items[i].redefines.map(|r| copies[&r]),
            renames: of.items[i].renames.map(|(a, b)| (copies[&a], copies[&b])),
            synchronized: of.items[i].synchronized || synchronized,
            utf32: of.items[i].utf32 || utf32,
            copy_of: Some(of.items[i].copy_of.unwrap_or((program, i))),
            ..of.items[i].clone()
        };
        let items: Vec<DataItem> = all.iter().map(|&i| copied(i)).collect();
        let conditions: Vec<Condition> =
            of.conditions.iter().filter_map(|c| Some(Condition { item: *copies.get(&c.item)?, ..c.clone() })).collect();
        let indexes: Vec<Index> =
            of.indexes.iter().filter_map(|x| Some(Index { item: *copies.get(&x.item)?, ..x.clone() })).collect();

        let to = &mut self.p.items[id];
        to.children = from.children.iter().map(|c| copies[c]).collect();
        to.type_of = Some((program, source));
        // The USAGE of a group around it does not count, and the SIGN only for
        // the item itself, not for what is in it.
        to.usage = from.usage;
        to.picture = to.picture.take().or(from.picture);
        to.occurs = to.occurs.or(from.occurs);
        if to.value_clause.is_none() {
            (to.value_clause, to.value) = (from.value_clause, from.value);
        }
        to.sign = sign;
        to.synchronized = synchronized;
        to.synchronized_itself |= from.synchronized_itself;
        to.utf32 = utf32;
        to.justified |= from.justified;
        to.blank_when_zero |= from.blank_when_zero;
        // Not for SAME AS.
        to.external |= from.external && from.node.has_child("typedefClause");
        to.incomplete |= from.incomplete;

        for item in items {
            if let Some(name) = item.name.clone() {
                self.p.define(&name, Definition::Item(self.p.items.len()));
            }
            self.p.items.push(item);
        }
        for c in conditions {
            self.p.define(&c.name, Definition::Condition(self.p.conditions.len()));
            self.p.conditions.push(c);
        }
        for x in indexes {
            self.p.define(&x.name, Definition::Index(self.p.indexes.len()));
            self.p.indexes.push(x);
        }
    }

    /// Pro*COBOL makes a group of `NAME PIC X(n) VARYING`: NAME-LEN, with
    /// the length of the string, and NAME-ARR, with its text.
    fn varying(&mut self, node: &Rc<Tree>, id: ItemId) {
        let Some(clause) = node.child_named("pictureClause").filter(|c| says(c, "VARYING")) else { return };
        let Some(picture) = self.p.items[id].picture.take() else { return };
        if picture.category != Category::Alphanumeric {
            let text = format!("VARYING needs a picture like X(10), not {}", picture.text);
            self.p.issue(Certainty::Unsure, &clause, text);
            return;
        }
        self.part(&clause, id, "LEN", made_up("S9(4)"), Usage::Binary);
        self.part(&clause, id, "ARR", picture, Usage::Display);
    }

    /// What the Db2 precompiler makes of `NAME USAGE IS SQL TYPE IS ...`, see
    /// "Declaring LOB host variables" in its Application Programming Guide.
    fn sql_type(&mut self, node: &Rc<Tree>, id: ItemId) {
        let Some(clause) = node.child_named("usageClause") else { return };
        let Some(sql) = first_below(&clause, "sqlType") else { return };
        let text = name_of(&sql).replace('(', " ( ").replace(')', " ) ");
        let words: Vec<&str> = text.split_whitespace().skip(2).filter(|w| *w != "IS").collect();
        // An XML AS CLOB is kept like a CLOB.
        let words = words.strip_prefix(&["XML", "AS"]).unwrap_or(&words);
        let number = || made_up("S9(9)");
        match words {
            [name, ..] | [.., name] if name.ends_with("LOCATOR") => {
                self.p.items[id].picture = Some(number());
                self.p.items[id].usage = Usage::NativeBinary;
            }
            ["BLOB-FILE" | "CLOB-FILE" | "DBCLOB-FILE"] => {
                for suffix in ["NAME-LENGTH", "DATA-LENGTH", "FILE-OPTION"] {
                    self.part(&clause, id, suffix, number(), Usage::NativeBinary);
                }
                self.part(&clause, id, "NAME", made_up("X(255)"), Usage::Display);
            }
            [kind @ ("BLOB" | "CLOB" | "DBCLOB" | "BINARY"), "(", length @ .., ")"] if lob_length(length).is_some() => {
                let length = lob_length(length).unwrap_or_default();
                let bytes = made_up(&format!("X({length})"));
                match *kind {
                    "BINARY" => {
                        self.p.items[id].picture = Some(bytes);
                        self.p.items[id].usage = Usage::Display;
                        return;
                    }
                    "DBCLOB" => {
                        self.part(&clause, id, "LENGTH", number(), Usage::NativeBinary);
                        self.part(&clause, id, "DATA", made_up(&format!("G({length})")), Usage::Display1);
                    }
                    _ => {
                        self.part(&clause, id, "LENGTH", number(), Usage::NativeBinary);
                        self.part(&clause, id, "DATA", bytes, Usage::Display);
                    }
                }
            }
            // ROWID and VARBINARY: it makes items whose names we do not know.
            _ => self.p.gaps.push(sql),
        }
    }

    /// Adds an item which a precompiler makes out of the clause of another one.
    fn part(&mut self, clause: &Rc<Tree>, id: ItemId, suffix: &str, picture: Picture, usage: Usage) {
        let of = &self.p.items[id];
        let item = DataItem {
            level: if of.level < 5 || of.level == 77 { 5 } else { 49 },
            name: of.name.as_ref().map(|n| format!("{n}-{suffix}")),
            // Not the entry: that is the group's.
            node: clause.clone(),
            name_node: of.name_node.clone(),
            parent: Some(id),
            children: Vec::new(),
            section: of.section,
            file: None,
            picture: Some(picture),
            usage,
            sign: None,
            occurs: None,
            redefines: None,
            renames: None,
            synchronized: false,
            synchronized_itself: false,
            utf32: false,
            justified: false,
            blank_when_zero: false,
            global: of.global,
            external: of.external,
            value: None,
            value_clause: None,
            type_of: None,
            copy_of: None,
            incomplete: false,
            after_gap: false,
            layout: None,
        };
        let child = self.p.items.len();
        if let Some(name) = item.name.clone() {
            self.p.define(&name, Definition::Item(child));
        }
        self.p.items.push(item);
        self.p.items[id].children.push(child);
    }

    fn item(&mut self, node: &Rc<Tree>, level: u32, name_node: Option<Rc<Tree>>, parent: Option<ItemId>) -> DataItem {
        let clause = |n: &str| node.child_named(n);
        let mut picture = None;
        if let Some(s) = clause("pictureClause").and_then(|c| first_below(&c, "pictureString")) {
            match Picture::parse(&text_of(&s), &self.p.pictures) {
                Ok(pic) => picture = Some(pic),
                Err(e) => self.p.issue(Certainty::Unsure, &s, e.to_string()),
            }
        }
        let own_usage =
            clause("usageClause").and_then(|c| first_below(&c, "usageOperand")).map(|u| Usage::from_text(&name_of(&u)));
        let inherited = parent.map(|i| self.p.items[i].usage.clone()).filter(|u| *u != Usage::Display);
        let usage = own_usage.or(inherited).unwrap_or(match picture.as_ref().map(|p| p.category) {
            Some(Category::National | Category::NationalEdited) => Usage::National,
            Some(Category::Dbcs) => Usage::Display1,
            _ => Usage::Display,
        });
        let sign = clause("signClause")
            .map(|c| Sign { leading: c.has_child("leading"), separate: c.has_child("separate") })
            .or_else(|| parent.and_then(|i| self.p.items[i].sign));
        let occurs = clause("occursClause").map(|c| {
            let number = |part: &str| {
                let n = c.child_named("fixed")?.child_named(part)?;
                self.number(&text_of(&n))
            };
            let variable = c.has_child("dependingOn") || c.has_child("dynamic") || c.has_child("any");
            let max = number("max");
            // OCCURS n TIMES DEPENDING ON: from 1.
            Occurs { min: if variable { number("min").or(max.map(|_| 1)) } else { max }, max, variable }
        });
        DataItem {
            level,
            name: name_node.as_ref().map(|n| name_of(n)),
            node: node.clone(),
            name_node,
            parent,
            children: Vec::new(),
            section: self.section,
            file: if parent.is_none() { self.file } else { None },
            picture,
            usage,
            sign,
            occurs,
            redefines: None,
            renames: None,
            utf32: match clause("encodingClause") {
                // One for alphanumeric and one for national items.
                Some(c) => all_below(&c, "alphabetName").iter().any(|n| self.p.utf32_alphabets.contains(&name_of(n))),
                None => parent.is_some_and(|i| self.p.items[i].utf32),
            },
            synchronized: clause("synchronizedClause").is_some()
                || parent.is_some_and(|i| self.p.items[i].synchronized),
            synchronized_itself: clause("synchronizedClause").is_some(),
            justified: clause("justifiedClause").is_some(),
            blank_when_zero: clause("blankWhenZeroClause").is_some(),
            global: clause("globalClause").is_some(),
            external: clause("externalClause").is_some(),
            value: clause("valueClause").map(|v| text_after_keyword(&v)),
            value_clause: clause("valueClause"),
            type_of: None,
            copy_of: None,
            incomplete: false,
            after_gap: std::mem::take(&mut self.after_gap) && parent.is_some(),
            layout: None,
        }
    }

    /// An integer literal, or a constant for one.
    fn number(&self, text: &str) -> Option<u64> {
        text.parse().ok().or_else(|| {
            let name = text.to_uppercase();
            self.p.constants.iter().find(|c| c.name == name).and_then(|c| c.value.parse().ok())
        })
    }

    fn condition(&mut self, node: &Rc<Tree>, name_node: Option<Rc<Tree>>) {
        let Some(item) = self.last else {
            let certainty = self.certainty();
            self.p.issue(certainty, node, "level 88 without an item to apply to".into());
            return;
        };
        let Some(name_node) = name_node else { return };
        let name = name_of(&name_node);
        let values = node.child_named("valueClause").map(|v| text_after_keyword(&v)).unwrap_or_default();
        self.p.conditions.push(Condition { name: name.clone(), node: node.clone(), name_node, item, values });
        self.p.define(&name, Definition::Condition(self.p.conditions.len() - 1));
    }

    /// The redefined item is an earlier one with the same parent.
    fn redefines(&mut self, clause: &Rc<Tree>, id: ItemId) {
        let Some(name_node) = first_below(clause, "dataName") else { return };
        let name = name_of(&name_node);
        let (parent, section) = (self.p.items[id].parent, self.p.items[id].section);
        let target = (0..id).rev().find(|&i| {
            let item = &self.p.items[i];
            item.parent == parent && item.section == section && item.level != 66 && item.name.as_ref() == Some(&name)
        });
        if target.is_none() {
            let text = format!("{name} is not an earlier item at this level, so it cannot be redefined");
            let certainty = self.certainty();
            self.p.issue(certainty, &name_node, text);
        }
        self.p.items[id].redefines = target;
        self.resolved(&name_node, name, target);
    }

    /// RENAMES refers to items in the same record.
    fn renames(&mut self, node: &Rc<Tree>, id: ItemId) -> Option<(ItemId, ItemId)> {
        let record = self.p.items[id].parent?;
        let mut found = Vec::new();
        for n in all_below(&node.child_named("renamesClause")?, "qualifiedDataName") {
            let name_node = n.child_named("dataName")?;
            let name = name_of(&name_node);
            let qualifiers: Vec<String> =
                n.child_named("qualifier").map(|q| q.children_named("dataName").iter().map(|d| name_of(d)).collect()).unwrap_or_default();
            let target = (record + 1..id).find(|&i| {
                let item = &self.p.items[i];
                item.name.as_ref() == Some(&name)
                    && item.level != 66
                    && self.p.record_of(i) == record
                    && resolve::qualifies(&self.p.containers(i), &qualifiers)
            });
            if target.is_none() {
                let certainty = self.certainty();
                self.p.issue(certainty, &name_node, format!("{name} is not in this record, so it cannot be renamed"));
            }
            self.resolved(&name_node, name, target);
            found.push(target?);
        }
        Some((*found.first()?, *found.last()?))
    }

    fn resolved(&mut self, node: &Rc<Tree>, name: String, target: Option<ItemId>) {
        let outcome = match target {
            // The program's id is filled in by the resolver.
            Some(i) => Outcome::Resolved(Target { program: usize::MAX, definition: Definition::Item(i) }),
            None => Outcome::Undefined,
        };
        self.p.references.push(Reference { name, qualifiers: Vec::new(), node: node.clone(), outcome });
    }
}

/// What is in a group, from the outside to the inside.
fn collect(p: &Program, id: ItemId, out: &mut Vec<ItemId>) {
    for &c in &p.items[id].children {
        out.push(c);
        collect(p, c, out);
    }
}

/// The picture of an item which is not in the source.
fn made_up(picture: &str) -> Picture {
    Picture::parse(picture, &PictureSettings::default()).expect("a valid picture")
}

/// `40`, `40K` or `40 K`, up to 2G - 1.
fn lob_length(words: &[&str]) -> Option<u64> {
    let text = words.concat();
    let digits = text.trim_end_matches(['K', 'M', 'G']);
    let unit = match &text[digits.len()..] {
        "" => 1,
        "K" => 1 << 10,
        "M" => 1 << 20,
        "G" => 1 << 30,
        _ => return None,
    };
    let length = digits.parse::<u64>().ok()?.checked_mul(unit)?;
    // 2G is meant as the largest one.
    (1..=1 << 31).contains(&length).then(|| length.min((1 << 31) - 1))
}

/// `VALUE IS 1 2` as `1 2`.
fn text_after_keyword(clause: &Tree) -> String {
    let text = text_of(clause);
    let mut rest = text.as_str();
    for words in [["VALUES", "VALUE"], ["ARE", "IS"]] {
        for w in words {
            let Some((head, tail)) = rest.split_at_checked(w.len()) else { continue };
            if head.eq_ignore_ascii_case(w) && tail.starts_with([' ', '"', '\'']) {
                rest = tail.trim_start();
                break;
            }
        }
    }
    rest.to_string()
}
