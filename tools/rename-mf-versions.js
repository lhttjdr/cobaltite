// Gives the versions of Micro Focus their new names in the whole repository, once (T0697): `MF:2.3U2` becomes
// `MF:VC-2.3-U2`, `MF:12` becomes `MF:LEVEL-12`. To be deleted in the commit which has its result.
//
//   node tools/rename-mf-versions.js          tells what it would change, and changes nothing
//   node tools/rename-mf-versions.js --diff   the same, with each line before and after
//   node tools/rename-mf-versions.js --write  changes the files, or none of them if it reports a problem; again it changes nothing
//   node tools/rename-mf-versions.js --check  fails if an old name is left, and lists what a reader must look at
//   --root <folder>                           another checkout than the one which has this file
//
// What it changes:
// - A: `MF:<old>` everywhere, and marks which name a product (`MF<2.3U1`). Levels in marks (`MF>=19`) stay numbers.
// - B: names without `MF:` only at the places of BARE, as `9.0` is a version of Oracle too.
// - C: the places of EXACT, where the code must know the form of the names.
// It leaves alone: reference/, testdata/, vendor/, .claude/; the tables `words/mf/*` and `words =`; titles of products
// and of manuals; pages; the versions of books in the specs of diagrams (`@2.1-2.2U2`, `versions:`); tools/mf-manuals;
// `MF:2.4`, `MF:25` and other names which there never were.
'use strict';
const fs = require('fs');
const path = require('path');
const { execFileSync } = require('child_process');

const args = process.argv.slice(2);
const at = args.indexOf('--root');
const ROOT = at >= 0 ? path.resolve(args[at + 1]) : path.resolve(__dirname, '..');
const [WRITE, CHECK, DIFF] = ['--write', '--check', '--diff'].map(a => args.includes(a));
const SELF = 'tools/rename-mf-versions.js';

const PRODUCTS = {
    '3.2': 'COBOL-3.2', 'OC4.1': 'OC-4.1', 'NE3.0': 'NE-3.0', 'NE3.1': 'NE-3.1', 'NE4.0': 'NE-4.0', 'NE5.0': 'NE-5.0', 'NE5.1': 'NE-5.1',
    'SX2.0': 'SX-2.0', 'SX2.2': 'SX-2.2', 'SX4.0SP1': 'SX-4.0-SP1', 'SX4.0SP2': 'SX-4.0-SP2', 'SX5.0': 'SX-5.0',
    '2.1': 'VC-2.1', '2.2': 'VC-2.2', '2.2U1': 'VC-2.2-U1', '2.2U2': 'VC-2.2-U2', '2.3': 'VC-2.3', '2.3U1': 'VC-2.3-U1', '2.3U2': 'VC-2.3-U2',
    '3.0': 'VC-3.0', '4.0': 'VC-4.0', '5.0': 'VC-5.0', '6.0': 'VC-6.0', '7.0': 'VC-7.0', '8.0': 'VC-8.0', '9.0': 'VC-9.0',
    '10.0': 'VC-10.0', '11.0': 'VC-11.0', '12.0': 'VC-12.0',
};
const LEVELS = {};
for (let l = 1; l <= 24; l++) LEVELS[l] = `LEVEL-${l}`;
const ALL = { ...PRODUCTS, ...LEVELS };

const either = names => Object.keys(names).sort((a, b) => b.length - a.length).map(n => n.replace(/\./g, '\\.')).join('|');
// The name ends here: `MF:3.0.` at the end of a sentence is one, `MF:3.0.1` and `MF:120` are none.
const END = '(?![A-Za-z0-9_]|\\.[A-Za-z0-9])';
const NAMED = new RegExp(`\\b(MF:)(${either(ALL)})${END}`, 'gi');
const MARKED = new RegExp(`\\b(MF(?:<|>=|=))(${either(PRODUCTS)})${END}`, 'g');
const renamed = (old, names) => {
    const name = names[old.toUpperCase()];
    return name && (/[a-z]/.test(old) ? name.toLowerCase() : name);
};
// The case of `mf:12` is that of its prefix, as 12 has none.
const everywhere = line => line
    .replace(NAMED, (_, mf, old) => mf + (mf === 'mf:' ? renamed(old, ALL).toLowerCase() : renamed(old, ALL)))
    .replace(MARKED, (_, mf, old) => mf + renamed(old, PRODUCTS))
    .replace(/--dialect MF:n\b/g, '--dialect MF:LEVEL-n');

// The literals of a line which have nothing but old names and `{}`: "NE3.0", "14 15 {}".
const literals = names => line => line.replace(/"([^"\\]*)"/g, (whole, text) => {
    const parts = text.split(' ');
    const is = p => renamed(p, names) !== undefined;
    return parts.some(is) && parts.every(p => is(p) || p === '{}') ? `"${parts.map(p => renamed(p, names) || p).join(' ')}"` : whole;
});
const first = names => line => line.replace(/"([^"]*)"/, (whole, text) => (renamed(text, names) ? `"${renamed(text, names)}"` : whole));

// B: the file, the lines, and what is done to them. `after` and `until`: only between these lines. `done`: what is there
// afterwards, for lines which are found by an old name. `optional`: need not be there.
const BARE = [
    { file: 'crates/cobaltite-rules/releases/MF.toml', lines: /^(\[release\."|parent = |stands-for = |latest = )/, change: literals(ALL) },
    { file: 'crates/cobaltite-grammars/words/MF-MANAGED.txt', lines: /^\S+ \S/, change: line => {
        const [, word, rest, end] = line.match(/^(\S+)(.*?)(\r?)$/);
        return word + rest.replace(/\S+/g, v => renamed(v, PRODUCTS) || v) + end;
    } },
    { file: 'crates/cobaltite-grammars/src/dialects.rs', lines: /\bfrom\("|\*v == "9\.0"|\.version, Some\("/, change: literals(PRODUCTS) },
    { file: 'crates/cobaltite-grammars/src/dialects.rs', lines: /^\s+\("[^"]+", "[^"]+", "(COBOL 3|Object COBOL|Net Express|Server Express|Enterprise Developer|Visual COBOL)/, change: first(PRODUCTS) },
    { file: 'crates/cobaltite-grammars/src/dialects.rs', lines: /or a product, as `2\.3U1`/, done: '`VC-2.3-U1`', change: line => line.replace('`2.3U1`', '`VC-2.3-U1`') },
    { file: 'crates/cobaltite-rules/src/lib.rs', lines: /const NET_EXPRESS_BYTES/, change: literals(PRODUCTS) },
    { file: 'crates/cobaltite-rules/src/lib.rs', lines: /that of a product, as `NE4\.0`/, done: '`NE-4.0`', change: line => line.replace('`NE4.0`', '`NE-4.0`') },
    { file: 'crates/cobaltite-rules/src/options.rs', lines: /const NODBCS_ON_EVERY_PLATFORM|version == "18"|micro_focus_product_before\("/, change: literals(ALL) },
    { file: 'crates/cobaltite-rules/src/options.rs', lines: /product_before\(|\bbefore\(\d+, "|(CAME|GONE)_WITH_|eq_ignore_ascii_case\("SX4\.0SP2"\)|^\s+\(1[12], "(NE|SX)/, change: literals(PRODUCTS) },
    { file: 'crates/cobaltite-rules/tests/releases.rs', after: /^\s+\("MF", &\[/, until: /^\s+\]\),/, lines: /"/, change: literals(ALL) },
    { file: 'crates/cobaltite-rules/tests/releases.rs', after: /^fn levels_of_micro_focus/, until: /^fn mistakes_in/, lines: /^(?!.*for none in).*"/, change: literals(ALL) },
    // Comes with the check of `syntax` in rule files (T0689), so it may not be there yet.
    { file: 'crates/cobaltite-rules/tests/files.rs', lines: /e\.contains\(", SX4\.0SP2, "\)/, optional: true, change: line => line.replace('", SX4.0SP2, "', '", SX-4.0-SP2, "').replace('", 24"', '", LEVEL-24"') },
    { file: 'crates/cobaltite-runtime/src/files.rs', lines: /V::of\(Some\("|=> MappingVersion::|for v in \["/, change: literals(ALL) },
    { file: 'crates/cobaltite-runtime/src/files.rs', lines: /is a level, as `12`, or a product, as `NE4\.0`/, done: '`LEVEL-12`', change: line => line.replace('`12`', '`LEVEL-12`').replace('`NE4.0`', '`NE-4.0`') },
    { file: 'crates/cobaltite-runtime/src/configuration.rs', lines: /Edition::of\(Some\("|for version in \["|\bpath\((windows|unix|None), "/, change: literals(ALL) },
    { file: 'crates/cobaltite-parser/tests/dialects.rs', lines: /\bwhich\(|\bspan\("|names\.join\(" "\), "|any\(\|v\| v == "/, change: literals(ALL) },
    { file: 'crates/cobaltite-parser/tests/dialects.rs', lines: /versions\("MF", .*first\(\)|\bbefore_6\("|before_2_3\.contains|\.version == Some\("|\.version, Some\("/, change: literals(PRODUCTS) },
    { file: 'crates/cobaltite-interp/tests/programs.rs', lines: /which Micro Focus level \S+ does not have/, done: 'which Micro Focus VC-', change: line => line.replace(/Micro Focus level (\S+)/, (whole, v) => (renamed(v, ALL) ? `Micro Focus ${renamed(v, ALL)}` : whole)) },
    // In prose, next to a name with `MF:`.
    ...['', 'zh/', 'ja/'].map(l => ({ file: `docs/${l}dialects/compatibility-notes/diagrams.md`, lines: /`MF:18`/, done: '`MF:LEVEL-18`', change: line => line.replace(/(?<![\w:.-])2\.3U2(?![\w])/g, 'VC-2.3-U2') })),
    { file: 'crates/cobaltite-project/src/tests.rs', lines: /at SX4\.0SP2 and IBM/, done: 'at SX-4.0-SP2 and IBM', change: line => line.replace('SX4.0SP2', 'SX-4.0-SP2') },
    { file: 'crates/cobaltite-interp/tests/micro_focus_dbcs.rs', lines: /^\/\/\/ and 2\.3U2 follow/, done: 'and VC-2.3-U2 follow', change: line => line.replace('2.3U2', 'VC-2.3-U2') },
    ...['', 'zh/', 'ja/'].map(l => ({ file: `docs/${l}execution/semantic-rules.md`, lines: /^(\[release\."|parent = )/, change: literals(ALL) })),
];

// C: each must be there as often as told, before or after.
const LEVEL_IN_TESTS = 'crates/cobaltite-parser/tests/dialects.rs';
const EXACT = [
    // In marks a name may have hyphens: `MF<VC-2.3-U1`.
    { file: 'crates/cobaltite-kg/src/grammar.rs', times: 1, from: '            "word"\n        ])],\n    );\n    def("nested"',
        to: '            // `VC-2.3-U1`: the word has the first hyphen and number.\n            all(els!["word", optional(els![noskip(els!["==.==", "number", optional(els!["==-==", "word"])])])])\n        ])],\n    );\n    def("nested"' },
    { file: 'crates/cobaltite-rules/src/options.rs', times: 1, from: 'let label = if version.parse::<u32>().is_ok() { format!("level {version}") } else { version.to_string() };',
        to: 'let label = version.strip_prefix("LEVEL-").map_or_else(|| version.to_string(), |level| format!("level {level}"));' },
    { file: 'crates/cobaltite-rules/src/options.rs', times: 1, from: 'of_version(&format!("MF:{level}")', to: 'of_version(&format!("MF:LEVEL-{level}")' },
    { file: 'crates/cobaltite-rules/src/options.rs', times: 1, from: 'contains(&format!("no directive of level {}", &refused[3..]))', to: 'contains(&format!("no directive of level {}", &refused["MF:LEVEL-".len()..]))' },
    { file: 'crates/cobaltite-rules/src/options.rs', times: 1, from: 'contains(&format!("no directive of level {}", &level[3..]))', to: 'contains(&format!("no directive of level {}", &level["MF:LEVEL-".len()..]))' },
    { file: 'crates/cobaltite-grammars/src/dialects.rs', times: 1, from: 'None => format!("{} MFLEVEL {}", self.title, v),',
        to: 'None => format!("{} MFLEVEL {}", self.title, self.micro_focus_level().unwrap_or_default()),' },
    { file: 'crates/cobaltite-grammars/src/dialects.rs', times: 1, from: '("MF", Some(v)) => match self.micro_focus_version().1 {', to: '("MF", Some(_)) => match self.micro_focus_version().1 {' },
    { file: 'crates/cobaltite-ir/src/functions.rs', times: 1, from: 'format!("Micro Focus level {v}")', to: 'format!("Micro Focus {v}")' },
    // The names tell what they are: no "MFLEVEL LEVEL-13", nor "MFLEVEL VC-2.1".
    { file: 'apps/cobaltite-cli/src/detect.rs', times: 1, from: '    let level = if d.name == "MF" { "MFLEVEL " } else { "" };\n    let (Some(first)', to: '    let (Some(first)' },
    { file: 'apps/cobaltite-cli/src/detect.rs', times: 1, from: 'format!("from {level}{first} on")', to: 'format!("from {first} on")' },
    { file: 'apps/cobaltite-cli/src/detect.rs', times: 1, from: 'format!("up to {level}{last}")', to: 'format!("up to {last}")' },
    { file: 'apps/cobaltite-cli/src/detect.rs', times: 1, from: '_ if first == last => format!("{level}{first}"),', to: '_ if first == last => first.to_string(),' },
    { file: 'apps/cobaltite-cli/src/detect.rs', times: 1, from: 'format!("{level}{first} to {last}")', to: 'format!("{first} to {last}")' },
    { file: 'apps/cobaltite-cli/src/detect.rs', times: 1, from: '"from MFLEVEL 13 on"', to: '"from LEVEL-13 on"' },
    { file: 'apps/cobaltite-cli/src/detect.rs', times: 1, from: '"up to MFLEVEL NE5.1"', to: '"up to NE-5.1"' },
    { file: 'apps/cobaltite-cli/src/detect.rs', times: 1, from: '"MFLEVEL 2.1 to 5.0"', to: '"VC-2.1 to VC-5.0"' },
    { file: 'apps/cobaltite-cli/src/detect.rs', times: 1, from: '"MFLEVEL 15"', to: '"LEVEL-15"' },
    { file: 'apps/cobaltite-cli/tests/detect.rs', times: 1, from: '"up to MFLEVEL NE5.1"', to: '"up to NE-5.1"' },
    // One question less for the dialect, which this takes away.
    { file: 'crates/cobaltite-rules/tests/dialect_questions.tsv', times: 1, from: 'apps/cobaltite-cli/src/detect.rs\tname of a dialect compared\t3', to: 'apps/cobaltite-cli/src/detect.rs\tname of a dialect compared\t2' },
    { file: LEVEL_IN_TESTS, times: 5, from: 'format!("MF:{level}")', to: 'format!("MF:LEVEL-{level}")' },
    { file: LEVEL_IN_TESTS, times: 5, from: 'format!("MF:{}", level - 1)', to: 'format!("MF:LEVEL-{}", level - 1)' },
];

const SKIPPED = /^(reference|testdata|vendor|\.claude)\//;
const BINARY = /\.(png|jpe?g|gif|ico|icns|pdf|zip|gz|jar|class|woff2?|ttf|cbl85|bin|dat|lock)$/i;
const files = execFileSync('git', ['-c', 'core.quotepath=off', 'ls-files', '-z', '-co', '--exclude-standard'], { cwd: ROOT, encoding: 'utf8', maxBuffer: 1 << 28 })
    .split('\0').filter(f => f && f !== SELF && !SKIPPED.test(f) && !BINARY.test(f) && fs.existsSync(path.join(ROOT, f))).sort();

// latin1 keeps every byte as it is, whatever the encoding of the file: the names are ASCII.
const read = f => fs.readFileSync(path.join(ROOT, f), 'latin1');
const count = (text, part) => text.split(part).length - 1;

const problems = [];
const results = [];
let changedFiles = 0, changedLines = 0;
for (const file of files) {
    const before = read(file);
    if (before.includes('\0')) continue;
    const bare = BARE.filter(b => b.file === file).map(b => ({ ...b, on: !b.after, hits: 0 }));
    const lines = before.split('\n').map(line => {
        let out = line;
        for (const b of bare) {
            if (b.until && b.on && b.until.test(line)) b.on = false;
            if (b.on && b.lines.test(line)) { b.hits++; out = b.change(out); }
            if (b.after && b.after.test(line)) b.on = true;
        }
        return everywhere(out);
    });
    for (const b of bare) if (!b.hits && !CHECK && !b.optional && !(b.done && before.includes(b.done))) problems.push(`${file}: no line for ${b.lines}`);
    let after = lines.join('\n');
    for (const e of EXACT.filter(e => e.file === file)) {
        const [from, to] = [e.from, e.to].map(t => (before.includes('\r\n') ? t.replace(/\n/g, '\r\n') : t));
        const [old, done] = [count(after, from), count(after, to)];
        if (old === e.times) after = after.split(from).join(to);
        else if (old !== 0 || done !== e.times) problems.push(`${file}: ${old} times instead of ${e.times}: ${e.from.split('\n')[0].trim()}`);
        if (CHECK && old) problems.push(`${file}: not yet changed: ${e.from.split('\n')[0].trim()}`);
    }
    if (after === before) continue;
    changedFiles++;
    const [a, b] = [before.split('\n'), after.split('\n')];
    const differing = a.length === b.length ? a.map((l, i) => i).filter(i => a[i] !== b[i]) : [];
    changedLines += differing.length;
    if (DIFF) for (const i of differing) console.log(Buffer.from(`${file}:${i + 1}\n- ${a[i].trim()}\n+ ${b[i].trim()}`, 'latin1').toString('utf8'));
    if (CHECK) problems.push(`${file}: has old names${differing.length ? `, first in line ${differing[0] + 1}` : ''}`);
    results.push([file, after]);
}
for (const f of new Set([...BARE, ...EXACT].map(e => e.file))) if (!files.includes(f)) problems.push(`${f}: is not there`);
// All or nothing: a problem means that the sources are not those which this was written for.
const writes = WRITE && !problems.length;
if (writes) for (const [file, after] of results) fs.writeFileSync(path.join(ROOT, file), after, 'latin1');

if (CHECK) {
    // Names which only Micro Focus has, without `MF:`: the versions of books, and what BARE does not know.
    const alone = /["`](OC4\.1|(?:NE|SX)[0-9]\.[0-9](?:SP[12])?|2\.[23]U[12])["`]/;
    for (const file of files.filter(f => /\.(rs|md|toml|tsx?|args)$/.test(f) && !f.includes('/tests/diagrams/'))) {
        read(file).split('\n').forEach((line, i) => {
            if (alone.test(line)) console.log(Buffer.from(`look at ${file}:${i + 1}: ${line.trim().slice(0, 160)}`, 'latin1').toString('utf8'));
        });
    }
}
console.log(`${changedFiles} files, ${changedLines} lines${writes ? ' changed' : ' with old names'}${WRITE && !writes ? ', none changed because of the problems' : ''}`);
for (const p of problems) console.error(`problem: ${p}`);
process.exitCode = problems.length ? 1 : 0;
