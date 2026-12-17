// usage: node subtree.js <folder> <site> <page>...    e.g.  node subtree.js visual-cobol-11.0-ja VC110/Eclipse GUID-56868D50-F836-4FA3-9255-8BCE6F895D1B.html
// Fetches the pages under each <page> of the contents (reference/micro-focus/<folder>/mf-toc.html, the
// tree of the help of Visual COBOL and Enterprise Developer 3.0 and later), the page itself included, and
// the pictures which they show, from https://www.amc.rocketsoftware.co.jp/manuals/<site>/ into
// reference/micro-focus/<folder>. Run from the root of the repository. It never overwrites a file;
// sources.tsv in the folder gets the address of each file it fetched, sub-<page>.txt the pages of the subtree.
const fs = require('fs'), { execFileSync } = require('child_process');
const [folder, site, ...roots] = process.argv.slice(2);
if (!folder || !site || !roots.length) { console.error('usage: node subtree.js <folder> <site> <page>...'); process.exit(1); }
const out = 'reference/micro-focus/' + folder + '/';
const BASE = `https://www.amc.rocketsoftware.co.jp/manuals/${site}/`;
const PAUSE = +(process.env.MF_PAUSE || 500);
const toc = fs.readFileSync(out + 'mf-toc.html', 'utf8');
const sleep = ms => Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);
let ok = 0, skip = 0;
const fail = [];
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
    if (st === 404 || st === 403) break;
    sleep(15000);
  }
  fail.push(name);
  return false;
}
for (const root of roots) {
  // The entry of the page, and the <div> of the entry: what lies inside it is the subtree.
  const at = toc.indexOf(`href="${root}"`);
  if (at < 0) { console.log(`${folder}: ${root} is not in mf-toc.html`); process.exitCode = 1; continue; }
  const start = toc.lastIndexOf('<div class="entry', at);
  const re = /<\/?div\b/gi;
  re.lastIndex = start;
  let depth = 0, end = toc.length;
  for (let m; (m = re.exec(toc));) { depth += m[0][1] === '/' ? -1 : 1; if (depth === 0) { end = m.index; break; } }
  const pages = [...new Set([...toc.slice(start, end).matchAll(/href="([^"#?:/]+\.html)"/g)].map(m => m[1]))];
  fs.writeFileSync(out + 'sub-' + root.replace(/\.html$/, '') + '.txt', pages.join('\n') + '\n');
  for (const p of pages) get(p);
  const pictures = new Set();
  for (const p of pages) {
    if (!fs.existsSync(out + p)) continue;
    for (const m of fs.readFileSync(out + p, 'utf8').matchAll(/src="([^"#?:/]+\.(?:png|gif|jpe?g|svg))"/gi)) pictures.add(m[1]);
  }
  for (const p of pictures) get(p);
  console.log(`${folder} ${root}: pages ${pages.length}, pictures ${pictures.size}`);
}
console.log(`${folder}: fetched ${ok}, there already ${skip}, failed ${fail.length}${fail.length ? '\n' + fail.join('\n') : ''}`);
