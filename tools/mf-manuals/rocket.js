// usage: node rocket.js <folder> <bundle> [<page>...]   e.g.  node rocket.js server-express-5.1-wp2 serverexpress_dg_51wrappack2_html lhpref.htm dbpref.htm
// Fetches pages of a bundle of the documentation of Rocket Software (docs.rocketsoftware.com, which
// now has the books of Micro Focus) into reference/micro-focus/<folder>. The contents come from
// https://docs-be.rocketsoftware.com/api/bundle/<bundle>/toc and are kept as toc.json; each page from
// .../api/bundle/<bundle>/page/<page>, whose topic_html is written to <page> with its title. With pages
// named, only the entries under them (they included) are fetched, else the whole bundle; a page which
// the contents name more than once (the parts of a chapter, with #s001 and so on) is fetched once.
// Run from the root of the repository. It never overwrites a file; sources.tsv in the folder gets the
// address of each page, and toc-<page>.tsv the title of each page under <page>.
const fs = require('fs'), { execFileSync } = require('child_process');
const [folder, bundle, ...roots] = process.argv.slice(2);
if (!folder || !bundle) { console.error('usage: node rocket.js <folder> <bundle> [<page>...]'); process.exit(1); }
const out = 'reference/micro-focus/' + folder + '/';
const API = `https://docs-be.rocketsoftware.com/api/bundle/${bundle}/`;
const PAUSE = +(process.env.MF_PAUSE || 300);
const sleep = ms => Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);
fs.mkdirSync(out, { recursive: true });
function curl(url, dest) {
  for (let a = 0; a < 3; a++) {
    let st = 0;
    try { st = +execFileSync('curl', ['-s', '-m', '120', '-A', 'Mozilla/5.0', '-o', dest, '-w', '%{http_code}', url]); } catch (e) {}
    sleep(PAUSE);
    if (st === 200 || st === 404) return st;
    sleep(10000);
  }
  return 0;
}
if (!fs.existsSync(out + 'toc.json')) {
  if (curl(API + 'toc', out + 'toc.json.part') !== 200) { console.log(`${bundle}: no contents`); process.exit(1); }
  fs.renameSync(out + 'toc.json.part', out + 'toc.json');
  fs.appendFileSync(out + 'sources.tsv', `toc.json\t${API}toc\n`);
}
const toc = JSON.parse(fs.readFileSync(out + 'toc.json', 'utf8'));
const page = e => (e.url || '').split('/').pop().split('#')[0];
const pages = new Map(); // page -> title
function take(es) { for (const e of es) { const p = page(e); if (p && !pages.has(p)) pages.set(p, e.title); take(e.childEntries || []); } }
if (!roots.length) take(toc);
for (const r of roots) {
  const found = [];
  (function find(es) { for (const e of es) { if (page(e) === r) found.push(e); else find(e.childEntries || []); } })(toc);
  if (!found.length) { console.log(`${bundle}: ${r} is not in the contents`); process.exitCode = 1; continue; }
  const before = new Set(pages.keys());
  take(found);
  const under = new Map(); (function t(es) { for (const e of es) { const p = page(e); if (p && !under.has(p)) under.set(p, e.title); t(e.childEntries || []); } })(found);
  fs.writeFileSync(out + `toc-${r}.tsv`, [...under].map(([p, t]) => `${p}\t${t}`).join('\n') + '\n');
}
let ok = 0, skip = 0;
const fail = [];
const esc = s => s.replace(/&/g, '&amp;').replace(/</g, '&lt;');
for (const [p, title] of pages) {
  if (fs.existsSync(out + p)) { skip++; continue; }
  const tmp = out + p + '.json.part';
  const st = curl(API + 'page/' + p, tmp);
  let j = null;
  try { if (st === 200) j = JSON.parse(fs.readFileSync(tmp, 'utf8')); } catch (e) {}
  try { fs.unlinkSync(tmp); } catch (e) {}
  if (!j || !j.topic_html) { fail.push(`${st} ${p}`); continue; }
  fs.writeFileSync(out + p, `<!DOCTYPE html>\n<html><head><meta charset="utf-8"><title>${esc(j.title || title)}</title></head><body>\n${j.topic_html}\n</body></html>\n`);
  fs.appendFileSync(out + 'sources.tsv', `${p}\t${API}page/${p}\n`);
  ok++;
}
console.log(`${folder}: pages ${pages.size}, ok ${ok}, skip ${skip}, failed ${fail.length}`);
if (fail.length) console.log(fail.slice(0, 30).join('\n'));
