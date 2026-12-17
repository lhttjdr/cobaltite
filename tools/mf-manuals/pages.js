// usage: node pages.js <folder> <site> <list>    e.g.  node pages.js visual-cobol-3.0-ja VC30/Eclipse reference/micro-focus/visual-cobol-5.0-ja/sub-GUID-FF3488E2-F637-4405-AAEC-AA6B16519832.txt
// Fetches the pages named in <list> (one a line, as sub-<page>.txt of subtree.js has them) and the
// pictures which they show, from https://www.amc.rocketsoftware.co.jp/manuals/<site>/ into
// reference/micro-focus/<folder>. For the help of Visual COBOL and Enterprise Developer 3.0 and 4.0,
// which has no mf-toc.html: the list of the same node of 5.0 stands for their contents, and a page
// which the older version does not have answers 404. Run from the root of the repository. It never
// overwrites a file; sources.tsv in the folder gets the address of each file it fetched, and
// missing-<list> the pages which answered 404.
const fs = require('fs'), path = require('path'), { execFileSync } = require('child_process');
const [folder, site, list] = process.argv.slice(2);
if (!folder || !site || !list) { console.error('usage: node pages.js <folder> <site> <list>'); process.exit(1); }
const out = 'reference/micro-focus/' + folder + '/';
const BASE = `https://www.amc.rocketsoftware.co.jp/manuals/${site}/`;
const PAUSE = +(process.env.MF_PAUSE || 500);
const sleep = ms => Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);
fs.mkdirSync(out, { recursive: true });
let ok = 0, skip = 0;
const missing = [], fail = [];
function get(name) {
  const dest = out + name;
  if (fs.existsSync(dest)) { skip++; return true; }
  const tmp = dest + '.part';
  for (let a = 0; a < 3; a++) {
    let st = 0;
    try { st = +execFileSync('curl', ['-s', '-m', '120', '-A', 'Mozilla/5.0', '-o', tmp, '-w', '%{http_code}', BASE + name]); } catch (e) {}
    sleep(PAUSE);
    if (st === 200) {
      fs.renameSync(tmp, dest);
      fs.appendFileSync(out + 'sources.tsv', `${name}\t${BASE + name}\n`);
      ok++;
      return true;
    }
    try { fs.unlinkSync(tmp); } catch (e) {}
    if (st === 404) { missing.push(name); return false; }
  }
  fail.push(name);
  return false;
}
const pages = fs.readFileSync(list, 'utf8').split(/\r?\n/).map(s => s.trim()).filter(Boolean);
const pics = new Set();
for (const p of pages) {
  if (!get(p)) continue;
  const t = fs.readFileSync(out + p, 'utf8');
  for (const m of t.matchAll(/src="([^"#?:/]+\.(?:png|gif|jpe?g|svg))"/gi)) pics.add(m[1]);
}
for (const p of pics) get(p);
fs.writeFileSync(out + 'missing-' + path.basename(list), missing.join('\n') + (missing.length ? '\n' : ''));
console.log(`${folder}: pages ${pages.length}, pictures ${pics.size}, ok ${ok}, skip ${skip}, 404 ${missing.length}, failed ${fail.length}`);
if (fail.length) console.log('failed: ' + fail.join(' '));
