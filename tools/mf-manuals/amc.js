// usage: node amc.js <folder> <manual>            e.g.  node amc.js enterprise-developer-2.2-ja ED22
//        node amc.js <folder> <manual> <prefix>   e.g.  node amc.js server-express-2.2-ja SE22 lr
//        node amc.js <folder> <manual> <prefix> <dir>   e.g.  node amc.js server-express-5.0-ja SE50 lh .
// Fetches a Japanese manual of amc (https://www.amc.rocketsoftware.co.jp/manuals/<manual>/) into
// reference/micro-focus/<folder>. Run from the root of the repository. It never overwrites a file,
// so it can be stopped and run again; sources.tsv gives the address of each file.
//
// Without a prefix, the 2.x layout (<manual>/html/<page>.html, the contents in <manual>/tocView.html):
// every page under the node "COBOL 言語リファレンス" of the contents (or the node named by $MF_NODE,
// such as データベースアクセス), then the pages and pictures
// which those pages link to in the same folder (one step, not further); toc.tsv (toc-<node>.tsv for
// $MF_NODE) gives the title
// of each page of the contents.
//
// With a prefix, the older layout (Server Express 2.2: <manual>/books/<page>.htm): every page of
// the book reached from <prefix>tocc.htm through links whose names start with the prefix (lr for
// the Language Reference), and the pictures which they show. The fourth argument is the folder of
// the book under <manual>/ when it is not books/: "." for Server Express 4.0 SP1, 5.0 and 5.1
// (SE40, SE50, SE51), whose contents pages are scripts that write the links as HREF=\"…\" or HREF='…'.
const fs = require('fs'), path = require('path'), os = require('os'), { execFile } = require('child_process');
const [folder, manual, prefix, bookDir] = process.argv.slice(2);
const DIR = bookDir === undefined ? "books/" : bookDir === "." ? "" : bookDir.replace(/\/?$/, "/");
if (!folder || !manual) { console.error('usage: node amc.js <folder> <manual> [<prefix> [<dir>]]'); process.exit(1); }
const BASE = `https://www.amc.rocketsoftware.co.jp/manuals/${manual}/`;
const out = 'reference/micro-focus/' + folder + '/';
const TMP = path.join(process.env.MF_WORK || path.join(os.tmpdir(), 'mf-manuals'), 'tmp') + '/';
const PAUSE = +(process.env.MF_PAUSE || 1000);
fs.mkdirSync(out, { recursive: true }); fs.mkdirSync(TMP, { recursive: true });
const sleep = ms => new Promise(r => setTimeout(r, ms));
const curl = (url, dest) => new Promise(res => execFile('curl', ['-s', '-m', '120', '-A', 'Mozilla/5.0', '-o', dest, '-w', '%{http_code}', url], (e, so) => res(parseInt(so) || 0)));
const srcLog = out + 'sources.tsv';
let ok = 0, skip = 0, fail = [];
// Fetches <dir><name> to the folder, unless it is there; true if it is there afterwards.
async function get(dir, name) {
  const dest = out + name;
  if (fs.existsSync(dest)) { skip++; return true; }
  const url = BASE + dir + name, tmp = TMP + folder + '__' + name;
  for (let a = 0; a < 3; a++) {
    const st = await curl(url, tmp);
    await sleep(PAUSE);
    if (st === 200 && fs.existsSync(tmp)) {
      fs.copyFileSync(tmp, dest, fs.constants.COPYFILE_EXCL); fs.unlinkSync(tmp);
      fs.appendFileSync(srcLog, `${name}\t${url}\n`); ok++; return true;
    }
    try { fs.unlinkSync(tmp); } catch (e) {}
    if (st === 404 || st === 403) { fail.push(`${st} ${name}`); return false; }
    await sleep(15000);
  }
  fail.push(`retry ${name}`); return false;
}
const ent = s => s.replace(/&nbsp;/g, ' ').replace(/&amp;/g, '&').replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&quot;/g, '"').trim();
function report(what) {
  console.log(`${folder}: ${what}, ok ${ok}, skip ${skip}, fail ${fail.length}`);
  if (fail.length) console.log(fail.slice(0, 30).join('\n'));
}

async function newLayout() {
  const tocTmp = TMP + folder + '__tocView.html';
  if ((await curl(BASE + 'tocView.html', tocTmp)) !== 200) { console.log(`${folder}: no tocView.html`); process.exit(1); }
  const toc = fs.readFileSync(tocTmp, 'utf8');
  // The node of the Language Reference: the first container named so, and its <DIV> with the subtree.
  const node = process.env.MF_NODE || 'COBOL 言語リファレンス';
  const at = toc.search(new RegExp('container_obj\\.gif[^>]*>(<a [^>]*>)?(&nbsp;|\\s)*' + node + '\\s*<'));
  if (at < 0) { console.log(`${folder}: no node "${node}" in the contents`); process.exit(1); }
  const i = toc.indexOf('<DIV', at); let depth = 0, end = i;
  const re = /<\/?DIV\b/gi; re.lastIndex = i;
  for (let m; (m = re.exec(toc));) { depth += m[0][1] === '/' ? -1 : 1; if (depth === 0) { end = m.index; break; } }
  const pages = new Map();
  for (const m of toc.slice(i, end).matchAll(/href="(?:\.\/)?html\/([^"#?]+)"[^>]*>([^<]*)/g)) if (!pages.has(m[1])) pages.set(m[1], ent(m[2]));
  fs.writeFileSync(out + (process.env.MF_NODE ? `toc-${node}.tsv` : 'toc.tsv'), [...pages].map(([p, t]) => `${p}\t${t}`).join('\n') + '\n');
  for (const p of pages.keys()) await get('html/', p);
  // One step further: pages and pictures which the pages of the Language Reference link to.
  const more = new Set();
  for (const p of pages.keys()) {
    if (!fs.existsSync(out + p)) continue;
    const t = fs.readFileSync(out + p, 'utf8');
    for (const m of t.matchAll(/(?:href|src)\s*=\s*"([^"#?:/]+\.(?:html?|gif|png|jpe?g))/gi)) if (!pages.has(m[1])) more.add(m[1]);
  }
  for (const p of more) await get('html/', p);
  report(`toc pages ${pages.size}, linked ${more.size}`);
}

async function oldLayout(pre) {
  pre = pre.toLowerCase();
  const seen = new Set(), queue = [pre + 'tocc.htm'], pics = new Set();
  while (queue.length) {
    const p = queue.shift();
    if (seen.has(p)) continue;
    seen.add(p);
    if (!(await get(DIR, p))) continue;
    const t = fs.readFileSync(out + p, 'latin1');
    // Any name of the book in the text: the contents of SE40, SE50 and SE51 build their links in scripts.
    for (const m of t.matchAll(new RegExp(`\\b(${pre}[a-z0-9_]*\\.html?)\\b`, 'gi'))) { const n = m[1].toLowerCase(); if (!seen.has(n)) queue.push(n); }
    for (const m of t.matchAll(/src\s*=\s*\\?["']?([^"' >#?:/\\]+\.(?:gif|png|jpe?g))/gi)) pics.add(m[1]);
  }
  for (const p of pics) await get(DIR, p);
  report(`books ${pre} pages ${seen.size}, pictures ${pics.size}`);
}

(prefix ? oldLayout(prefix) : newLayout());
