import re
def load(p):
    global s; s=open(p).read()
def r(a,b,n=1):
    global s
    assert s.count(a)>=1,a; s=s.replace(a,b,n)
p='crates/cobaltite-semantics/src/uses.rs'; load(p)
i=s.index("pub fn by_place(place: &Place)"); j=s.index("\n}\n",i)+3
OLD=s[i:j].replace("pub fn by_place(","pub fn by_place_old(")
r("    pub words: Vec<String>,\n","    pub words: Vec<String>,\n    pub phrase: Vec<String>,\n")
r("/// Which operand the child is since","""/// The words since the operand before, the last two; a list keeps those of its first name.
fn phrase_before(parent: &Rc<Tree>, child: &Rc<Tree>) -> Vec<String> {
    let mut run: Vec<String> = Vec::new();
    let mut after = false;
    for c in parent.children() {
        if Rc::ptr_eq(&c, child) {
            break;
        }
        if let Some(t) = c.token() {
            if counts(&t) && t.text().chars().any(|ch| ch.is_alphabetic()) {
                if after {
                    run.clear();
                }
                after = false;
                run.push(t.text().to_uppercase());
            }
        } else if c.is_node() {
            after = true;
        }
    }
    let n = run.len().saturating_sub(2);
    run.split_off(n)
}

fn is_name_alone(e: &Rc<Tree>) -> bool {
    let parts: Vec<Rc<Tree>> = e.children().into_iter().filter(|c| c.is_node()).collect();
    matches!(parts.as_slice(), [p] if p.is_node_named("identifierAtom"))
}

/// Which operand the child is since""")
i=s.index('        if s.has_child("to") {\n            facts.insert("TO");'); j=s.index('        if path.iter().any(|n| is_program_address(n))')
s=s[:i]+'''        if s.is_node_named("enterStatement") && path.iter().find(|n| n.is_node_named("arithmeticExpression")).is_some_and(is_name_alone) {
            facts.insert("ALONE");
        }
        let children = s.children();
        let behind = path.get(1).and_then(|n| children.iter().position(|c| Rc::ptr_eq(c, n))).map_or(0, |i| i + 1);
        let kind = children[behind..].iter().find_map(|c| [("to", "TO"), ("up", "UP"), ("down", "DOWN")].into_iter().find(|(n, _)| c.is_node_named(n)));
        if let Some((_, fact)) = kind {
            facts.insert(fact);
        }
'''+s[j:]
r("""    let (number, next) = match at {
        Some(i) => (number_before(&path[i - 1], &path[i]), next_word(&path[i - 1], &path[i])),
        None => (1, None),
    };
    Place { rules, words, number, next, facts }""","""    let (number, next, phrase) = match at {
        Some(i) => (number_before(&path[i - 1], &path[i]), next_word(&path[i - 1], &path[i]), (1..=i).rev().map(|j| phrase_before(&path[j - 1], &path[j])).find(|w| !w.is_empty()).unwrap_or_default()),
        None => (1, None, Vec::new()),
    };
    Place { rules, words, phrase, number, next, facts }""")
r("""    if within(&VALUES) {
        return uses(Read);""","""    if kind == "enterStatement" && fact("ALONE") && !within(&["subscript", "referenceModifier", "function", "functionWithoutKeyword"]) {
        return uses(Any);
    }
    if within(&VALUES) {
        return uses(Read);""")
r("""    let fact = |f: &str|""","""    let said = |words: &[&str]| p.phrase.iter().any(|w| words.contains(&w.as_str()));
    let fact = |f: &str|""")
r("""        let program = p.words.iter().rev().find(|w| ["PROGRAM", "PROCEDURE", "FUNCTION"].contains(&w.as_str()));
        return uses(if fact("PROGRAM_ADDRESS") || program.is_some_and(|w| w == "PROGRAM") { Read } else { Any });""","""        return uses(if fact("PROGRAM_ADDRESS") { Read } else { Any });""")
r("""                if has("SIZE") {""","""                if said(&["SIZE"]) && p.number == 1 {""")
r("""                            let p = path(node);
                            let is_set_size = p.get(1).is_some_and(|n| keywords_before(&p[0], n).split(' ').any(|w| w == "SIZE"));""","""                            let p = self::place(node);
                            let is_set_size = p.number == 1 && p.phrase.iter().any(|w| w == "SIZE");""")
r("""        ("writeStatement" | "rewriteStatement", _) if has("KEY") => Read,""","""        ("writeStatement" | "rewriteStatement", "qualifiedDataName" | "dataName") => Read,""")
r("""} else if has("BEFORE") {""","""} else if said(&["BEFORE"]) {""")
r("""        // REPLY: which way the value goes has no page; the name behind UPON is a mnemonic name (NoUse above).
        ("replyStatement", "identifier") => Any,
""","")
r("""within(&["onException"]) || has("NAMED")""","""within(&["onException"]) || said(&["NAMED"]) && p.number == 1""")
r("""if p.words.windows(2).any(|w| w[0] == "ADDRESS" && w[1] == "OF" || w[0] == "ADDRESS" && w[1] == "IN")""","""if said(&["ADDRESS"]) && p.number == 1""")
r("""} else if has("STATUS") || has("RETURNING") {""","""} else if said(&["STATUS", "RETURNING"]) {""")
i=s.index("        // ENTER\n        (\"enterStatement\", _) => {"); j=s.index("        // STOP, EXIT, GOBACK\n"); s=s[:i]+"        (\"enterStatement\", \"identifier\") => Write,\n"+s[j:]
s+="\n/// The arms of 0f42a7005, word for word, for the control.\n"+OLD
open(p,'w').write(s)
p='crates/cobaltite-semantics/src/lib.rs'; load(p); s=re.sub(r"\bby_place\b","by_place, by_place_old",s,1); open(p,'w').write(s)

p='crates/cobaltite-semantics/tests/forms.rs'; load(p)
r("const F_CD: u16 = 1 << 11;","const F_CD: u16 = 1 << 11;\nconst F_ALONE: u16 = 1 << 12;")
r("const ALL: [(&str, u16); 12] = [","const ALL: [(&str, u16); 13] = [\n        (\"ALONE\", F_ALONE),")
# state: phrases before, words of this phrase, rounds of a repetition
r("fn insert_state(","type Round = (Vec<String>, Vec<String>);\n\nfn insert_state(")
r("    words: Vec<String>,\n    run:","    words: Vec<String>,\n    seen: BTreeSet<Vec<String>>,\n    full: Vec<String>,\n    rounds: BTreeSet<Round>,\n    run:")
r("LState { words: Vec::new(),","LState { words: Vec::new(), seen: BTreeSet::new(), full: Vec::new(), rounds: BTreeSet::new(),")
r("            self.words.push(part.to_string());","            self.words.push(part.to_string());\n            self.full.push(part.to_string());\n            self.rounds.clear();")
r("    fn operand(&mut self) {","    fn operand(&mut self) {\n        if !self.full.is_empty() {\n            let full = std::mem::take(&mut self.full);\n            self.seen.insert(full);\n        }")
r("words: Vec<String>, number: usize, next: Option<String>,","words: Vec<String>, seen: BTreeSet<Vec<String>>, rounds: BTreeSet<Round>, number: usize, next: Option<String>,")
r("tag: Option<Rc<Expr>>, words: Vec<String>, facts: u16","tag: Option<Rc<Expr>>, at: usize, run: Vec<String>, words: Vec<String>, seen: BTreeSet<Vec<String>>, facts: u16")
r("words: s.words.clone(),","at,\n                    run: s.run.clone(),\n                    words: s.words.clone(),\n                    seen: s.seen.clone(),")
r("words: o.words.clone(),","words: o.words.clone(),\n                    seen: before.clone(),\n                    rounds: rounds.clone(),")
r("                let mut o = s;\n                o.operand();","                let mut o = s;\n                let (before, rounds) = (o.seen.clone(), o.rounds.clone());\n                o.operand();")
r("""fn insert_state(set: &mut LSet, st: LState) {
    let k = st.key();
    match set.get(&k) {
        Some(old) if old.words.len() <= st.words.len() => {}
        _ => {
            set.insert(k, st);
        }
    }""","""fn insert_state(set: &mut LSet, mut st: LState) {
    let k = st.key();
    match set.get_mut(&k) {
        Some(old) if old.words.len() <= st.words.len() => {
            old.seen.extend(st.seen);
            old.rounds.extend(st.rounds);
        }
        Some(old) => {
            st.seen.extend(old.seen.iter().cloned());
            st.rounds.extend(old.rounds.iter().cloned());
            *old = st;
        }
        None => {
            set.insert(k, st);
        }
    }""")
r("                        if !all.contains_key(&k) {\n","                        if all.get(&k).is_none_or(|a| !s.seen.is_subset(&a.seen) || !s.rounds.is_subset(&a.rounds)) {\n")
r("                for _ in 0..2 {","                for _ in 0..6 {")
r("                    let next = self.walk_set(b, qualified, local, frontier.clone(), out, depth + 1);","""                    let next = self.walk_set(b, qualified, local, frontier.clone(), out, depth + 1);""")
r("                let mut frontier = self.walk_set(b,","                let mut frontier = self.walk_set(b,")
r("            Expr::Choice(alts) | Expr::Permuted(alts) => {","""            Expr::Permuted(alts) => {
                let mut all = states;
                for _ in 0..2 {
                    let from = all.clone();
                    for a in alts {
                        for (_, s) in self.walk_set(a, qualified, local, from.clone(), out, depth + 1) {
                            insert_state(&mut all, s);
                        }
                    }
                }
                all
            }
            Expr::Choice(alts) => {""")
r("""            match map.get(&id) {
                Some(old) => {
                    if let (Trans::Place { words: old_w, .. }, Trans::Place { words: new_w, .. }) = (old.as_ref(), t.as_ref()) {
                        if new_w.len() >= old_w.len() {
                            continue;
                        }
                    }
                    map.insert(id, t);
                }""","""            match map.get(&id) {
                Some(old) => {
                    let short = if t.words().len() < old.words().len() { &t } else { old };
                    let mut c = (**short).clone();
                    let other = if t.words().len() < old.words().len() { old } else { &t };
                    match (&mut c, other.as_ref()) {
                        (Trans::Place { seen, rounds, .. }, Trans::Place { seen: more, rounds: again, .. }) => {
                            seen.extend(more.iter().cloned());
                            rounds.extend(again.iter().cloned());
                        }
                        (Trans::Rule { seen, .. }, Trans::Rule { seen: more, .. }) => seen.extend(more.iter().cloned()),
                        _ => unreachable!(),
                    }
                    map.insert(id, Rc::new(c));
                }""")
r("impl Trans {","""impl Trans {
    fn need(&self) -> bool {
        match self {
            Trans::Place { need, .. } | Trans::Rule { need, .. } => *need,
        }
    }
    fn words(&self) -> &Vec<String> {
        match self {
            Trans::Place { words, .. } | Trans::Rule { words, .. } => words,
        }
    }""")
s=s.replace("facts: u16, possible: u16 }","facts: u16, possible: u16, need: bool }").replace("possible: 0,","possible: 0,\n                    need: false,")
r("Trans::Rule { name, qualified, tag, words, facts, possible } => {\n                let t","Trans::Rule { name, qualified, tag, at, run, words, facts, possible, .. } => {\n                let t")
r('format!("P|{kind}|{}|{number}|{:?}|{facts}|{possible}", key.name(), next)','format!("{}|P|{kind}|{}|{}|{number}|{:?}|{facts}|{possible}", self.need(), key.at, key.name(), next)')
r('format!("R|{name}|{}|{t}|{facts}|{possible}|{}", qualified.as_deref().unwrap_or(""), words.join(" "))','format!("{}|R|{name}|{}|{t}|{facts}|{possible}|{at}|{}|{}", self.need(), qualified.as_deref().unwrap_or(""), words.join(" "), run.join(" "))')
r("Trans::Place { kind, key, words, number, next, facts, possible } =>","Trans::Place { kind, key, words, seen: before, rounds, number, next, facts, possible, need } =>")
r("Trans::Rule { name, qualified, tag, words, facts, possible } =>","Trans::Rule { name, qualified, tag, at, run, words, seen: before, facts, possible, need } =>")
r("struct Key {\n","struct Key {\n    at: usize,\n")
s=s.replace("Key { rule: local.to_string()","Key { at: name.as_ptr() as usize, rule: local.to_string()").replace("Key { rule: rule.clone()","Key { at: 0, rule: rule.clone()")
r("fn emit_rule(&self, name: &str,","fn emit_rule(&self, at: usize, name: &str,")
s=s.replace("self.emit_rule(name, None","self.emit_rule(name.as_ptr() as usize, name, None").replace("self.emit_rule(&rule.name,","self.emit_rule(name.as_ptr() as usize, &rule.name,")
s=s.replace("outer: &[String], inherited: u16","outer: &[String], outer_seen: &BTreeSet<Vec<String>>, outer_run: &[String], outer_at: &str, outer_need: bool, inherited: u16").replace("&mut chain, &[], 0, 0",'&mut chain, &[], &BTreeSet::new(), &[], "", false, 0, 0').replace("chain, &below, f,","chain, &below, &below_seen, &below_run, &below_at, outer_need || *need, f,")
r("let below: Vec<String> = outer.iter().chain(words).cloned().collect();","""let below: Vec<String> = outer.iter().chain(words).cloned().collect();
                        let below_seen: BTreeSet<Vec<String>> = outer_seen.union(before).cloned().collect();
                        let below_run: Vec<String> = if run.is_empty() { outer_run.to_vec() } else { run.clone() };
                        let below_at = format!("{outer_at}/{at}");""")
r('let vkey = format!("','let vkey = format!("{below_at}|{below_run:?}|{outer_need}|{need}|')
r("                        for v in variants {","                        if outer_need || *need {\n                            variants.retain(|v| v & (F_TO | F_UP | F_DOWN) != 0);\n                        }\n                        for v in variants {")
r("                        let mut variants = vec![base];","                        let mut variants = vec![base];\n                        if statement == \"enterStatement\" && kind == \"arithmeticExpression\" {\n                            variants.push(base | F_ALONE);\n                        }")
r("words: outer.iter().chain(words).cloned().collect(), number:","words: outer.iter().chain(words).cloned().collect(), phrase: if key.words.is_empty() { outer_run.to_vec() } else { key.words.split_whitespace().map(String::from).collect() }, number:")
r("                                key: key.clone(),\n",'                                key: key.clone(),\n                                before: outer_seen.union(before).cloned().collect(),\n                                rounds: rounds.iter().map(|(w, r)| (outer.iter().chain(w).cloned().collect(), if r.is_empty() { outer_run.to_vec() } else { r.clone() })).collect(),\n                                ats: format!("{outer_at}/{}", key.at),\n')
r("    key: Key,\n}\n\nconst F_FROM","    key: Key,\n    before: BTreeSet<Vec<String>>,\n    rounds: BTreeSet<Round>,\n    ats: String,\n}\n\nconst F_FROM")
r('format!("{} {}", path_of(&w), w.key.name())','format!("{} {} {}", path_of(&w), w.key.name(), w.ats)')
r("                    let start = out.len();","""                    let need = parts[i + 1..].iter().any(|rest| {
                        let m = self.masks_of(rest, qualified, local, 0);
                        !m.is_empty() && m.iter().all(|m| m & (F_TO | F_UP | F_DOWN) != 0)
                    });
                    let start = out.len();""")
r("                        if changed {","                        if need && !t.need() {\n                            let mut c = (**t).clone();\n                            match &mut c {\n                                Trans::Place { need, .. } | Trans::Rule { need, .. } => *need = true,\n                            }\n                            *t = Rc::new(c);\n                        }\n                        if changed {")
r("p.uses.iter().filter(|u| u.step.is_some_and(|s| steps.contains(&s)))","p.uses.iter().filter(|u| u.step.is_some_and(|s| steps.contains(&s)) || !u.implicit && std::iter::successors(Some(u.node.clone()), |n| n.parent()).any(|n| n.is_node_named(\"paragraph\") && n.child_named(\"paragraphName\").is_some_and(|name| name.all_text().trim().eq_ignore_ascii_case(\"MAIN-P\"))))")
i=s.index("fn rds_022_one_rule_in_several_statements"); s=s[:i]+re.sub(r"\n( +)number: ",r"\n\1phrase: vec![],\n\1number: ",s[i:])
s+='''
#[test]
fn try_dump() {
    use cobaltite_semantics::by_place_old;
    let def = cobaltite_kg::parse_grammar(&cobaltite_kg::kg_grammars(), "Cobol.kg", GRAMMAR).unwrap();
    let ways = statement_ways(&def, &items_from_names(), |_| true);
    let mut lines = BTreeSet::new();
    let mut one: BTreeMap<(&str, String), BTreeSet<(String, String)>> = BTreeMap::new();
    for w in &ways {
        let id = format!("{}\\t{}\\t{}#{}#{}\\t{}", w.statement, path_of(w), w.ats, w.place.phrase.join(" "), w.place.number, facts_text(&w.place.facts));
        lines.insert(format!("WAY\\t{id}\\t{}\\tsame", answer_text(by_place(&w.place))));
        for (arms, ask) in [("new", by_place as fn(&Place) -> Option<Answer>), ("old", by_place_old)] {
            let near = answer_text(ask(&w.place));
            let next = w.place.next.as_deref() == Some("AS");
            one.entry((arms, format!("{id}\\t{next}"))).or_default().insert((near.clone(), w.place.words.join(" ")));
            for run in &w.before {
                let mut far = w.place.clone();
                far.words = run.iter().chain(&w.place.words).cloned().collect();
                let far = answer_text(ask(&far));
                if far != near {
                    lines.insert(format!("EARLIER\\t{arms}\\t{id}\\t{near}\\t{far}\\t{}", run.join(" ")));
                }
            }
        }
    }
    for ((arms, id), answers) in &one {
        if answers.iter().map(|a| &a.0).collect::<BTreeSet<_>>().len() > 1 {
            lines.insert(format!("WAYS\\t{arms}\\t{id}\\t{answers:?}"));
        }
    }
    for r in rows(FORMS, 6) {
        let setup = setup(r[0]);
        let source = program_for("C000", r[1], r[2]);
        let results = setup.parser.parse_string(&source);
        if !results.valid {
            lines.insert(format!("BAD\\t{}\\t{}\\t{:?}", r[0], r[2], results.errors));
            continue;
        }
        let tree = results.tree.unwrap();
        let kind = main_statement(&tree).unwrap();
        let model = analyze(&tree, setup.options.clone());
        let uses = main_uses(&model).into_iter().collect::<Vec<_>>().join(" ");
        lines.insert(format!("LINE\\t{}\\t{}\\t{}\\t{uses}\\t{}", r[0], r[2], r[3], has_skipped_text(&kind)));
        for u in &model.programs[0].references {
            let p = cobaltite_semantics::place(&u.node);
            let is_place = std::iter::successors(Some(u.node.clone()), |n| n.parent()).take_while(|n| !n.is_node_named("statement")).any(|n| n.name().is_some_and(cobaltite_semantics::is_name_kind));
            if !is_place || !p.rules.first().is_some_and(|s| kind.is_node_named(s)) {
                continue;
            }
            let end = p.rules.iter().skip(1).position(|r| cobaltite_semantics::is_name_kind(r)).map_or(p.rules.len(), |i| i + 2);
            lines.insert(format!("SHOWN\\t{}\\t{}\\t{}#{}\\t{}", kind.name().unwrap(), p.rules[..end].join("/"), p.phrase.join(" "), p.number, r[2]));
            if by_place(&p).is_none() {
                lines.insert(format!("NONE\\t{}\\t{}", r[2], p.rules.join("/")));
            }
        }
    }
    std::fs::write("/tmp/t1268-dump.tsv", lines.into_iter().collect::<Vec<_>>().join("\\n")).unwrap();
}
'''
open(p,'w').write(s)
