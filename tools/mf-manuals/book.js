// usage: node book.js <folder> <cdxfile> <prefix1> [prefix2 ...]
// prefixes are host-less paths like /documentation/net-express/nx30books/
const fs = require('fs'), path = require('path'), os = require('os');
// Run from the root of the repository; what is downloaded goes to reference/ (not in git).
const ROOT = 'reference/micro-focus/';
const WORK = (process.env.MF_WORK || path.join(os.tmpdir(), 'mf-manuals')) + '/';
const [folder, cdxfile, ...prefixes] = process.argv.slice(2);
const out = ROOT + folder + '/';
fs.mkdirSync(out, { recursive: true });
const sleep = ms => new Promise(r => setTimeout(r, ms));
// The books are those whose pages start so: by default the Language Reference (lr, lh).
const BOOKS = new RegExp(`^(${process.env.MF_BOOKS || "lr|lh"})[a-z0-9_-]*\\.(htm|html|gif|jpg|png)$`, "i");
const want = n => !/indx|cn\.htm$/i.test(n) && (BOOKS.test(n) || /^cyadir\.htm$/i.test(n));
const map = new Map(); // lname -> {url, ts, pi}
for (const line of fs.readFileSync(cdxfile, 'utf8').split(/\r?\n/)) {
  const [url, ts, mime] = line.split(' ');
  if (!url) continue;
  const p = url.replace(/^https?:\/\/[^/]+/, '').split(/[?#]/)[0];
  const pl = p.toLowerCase();
  const pi = prefixes.findIndex(x => pl.startsWith(x.toLowerCase()));
  if (pi < 0) continue;
  const rest = p.slice(prefixes[pi].length);
  if (rest.includes('/') || !want(rest)) continue;
  const k = rest.toLowerCase();
  if (!map.has(k)) map.set(k, []);
  map.get(k).push({ url, ts, pi });
}
const srcLog = out + 'sources.tsv';
const done = new Set(fs.existsSync(srcLog) ? fs.readFileSync(srcLog, 'utf8').split('\n').map(l => l.split('\t')[0]) : []);
let ok = 0, skip = 0, gone = 0, fail = [];
// Files which the Wayback Machine does not have (404, 403, or a page in place of the file) are
// written here, and not asked for again in later runs. MF_RETRY_GONE=1 asks for them again.
const goneLog = WORK + 'gone/' + folder + '.txt';
fs.mkdirSync(WORK + 'gone', { recursive: true });
const goneSet = new Set(process.env.MF_RETRY_GONE ? [] : (fs.existsSync(goneLog) ? fs.readFileSync(goneLog, 'utf8').split('\n').filter(Boolean) : []));
function markGone(name) { const k = name.toLowerCase(); if (!goneSet.has(k)) { goneSet.add(k); fs.appendFileSync(goneLog, k + '\n'); } }
const { execFile } = require('child_process');
function curl(url, dest) { return new Promise(res => execFile('curl', ['-sL', '-m', '180', '-A', 'Mozilla/5.0 (compatible; doc-archiver)', '-o', dest, '-w', '%{http_code}', url], (e, so) => res(parseInt(so) || 0))); }
function valid(name, f) { const b = fs.readFileSync(f); if (/\.(gif|png|jpe?g)$/i.test(name)) { const h = b.slice(0, 4).toString("latin1"); return h.startsWith("GIF8") || h === "\x89PNG" || (b[0] === 0xff && b[1] === 0xd8); } const t = b.slice(0, 2000).toString("latin1"); return b.length > 200 && !/<title>[^<]*(404|not found|error)/i.test(t) && !/^404 - Not Found/.test(t); }
// A file is asked for at most this many times when the archive is busy (429, or no answer), so
// that one file does not hold up the book; it is asked for again in the next run.
const TRIES = +(process.env.MF_TRIES || 4);
async function get(name, url, ts, tries = TRIES) {
  const dest = out + name;
  if (fs.existsSync(dest)) { skip++; return 'skip'; }
  if (goneSet.has(name.toLowerCase())) { gone++; return 'gone'; }
  const wb = `http://web.archive.org/web/${ts}id_/${url}`;
  const tmp = WORK + 'tmp/' + folder + '__' + name;
  for (let a = 0; a < tries; a++) {
    fs.mkdirSync(path.dirname(tmp), { recursive: true }); const st = await curl(wb, tmp);
    if (st === 200 && fs.existsSync(tmp) && !valid(name, tmp)) { try { fs.unlinkSync(tmp); } catch (e) {} return "bad"; }
    if (st === 200 && !fs.existsSync(tmp)) { fail.push(`empty ${name}`); return "fail"; }
    if (st === 200) {
      if (!fs.existsSync(dest)) { try { fs.copyFileSync(tmp, dest, fs.constants.COPYFILE_EXCL); fs.unlinkSync(tmp); } catch (e) { fail.push("copy " + name); return "fail"; } fs.appendFileSync(srcLog, `${name}\t${wb}\n`); } else fs.unlinkSync(tmp);
      ok++; return 'ok';
    }
    try { fs.unlinkSync(tmp); } catch (e) {}
    if (st === 404 || st === 403) { fail.push(`${st} ${name}`); return 'fail'; }
    if (a + 1 < tries) await sleep(st === 429 || st === 0 ? 90000 : 15000);
  }
  fail.push(`retry ${name}`); return 'busy';
}
async function pool(items, fn, n = 2) {
  let i = 0;
  await Promise.all(Array.from({ length: n }, async () => { while (i < items.length) { const it = items[i++]; await fn(it); await sleep(1500); } }));
}
(async () => {
  const items = [...map.entries()];
  // Each capture of a file is tried in turn; only when none of them gives the file is it gone.
  await pool(items, async ([k, cands]) => {
    const name = path.basename(cands[0].url.split(/[?#]/)[0]);
    if (goneSet.has(name.toLowerCase()) && !fs.existsSync(out + name)) { gone++; return; }
    cands.sort((a, b) => a.pi - b.pi || (a.ts < b.ts ? -1 : 1));
    let busy = false;
    for (const c of cands) {
      const r = await get(name, c.url, c.ts);
      if (r === 'ok' || r === 'skip') return;
      if (r === 'busy') busy = true;
    }
    const r2 = await get(name, cands[0].url, '2001');
    if (r2 === 'ok' || r2 === 'skip') return;
    if (r2 === 'busy') busy = true;
    if (!busy) { fail.push('gone ' + k); markGone(name); }
  });
  // images referenced by pages but not in CDX listing
  const have = new Set(fs.readdirSync(out).map(s => s.toLowerCase()));
  const imgs = new Set();
  for (const f of fs.readdirSync(out)) if (/\.html?$/i.test(f)) {
    const t = fs.readFileSync(out + f, 'latin1');
    for (const m of t.matchAll(/src\s*=\s*"?([^"'\s>]+\.(gif|jpg|png))/gi)) { const s = m[1]; if (!s.includes('/') && !have.has(s.toLowerCase())) imgs.add(s); }
  }
  // These are not in the index of the archive (cdx.txt), which was made for the same prefixes, so
  // the archive does not have them: of 352 in Object COBOL 4.1 none was there. They are only
  // asked for with MF_EXTRA_IMAGES=1: each under every prefix of the book, once (twice if the
  // archive is busy), and else it is gone.
  const e0 = [...map.values()].flat()[0];
  const host = e0 ? e0.url.match(/^https?:\/\/[^/]+/)[0].replace(':80', '') : 'http://supportline.microfocus.com';
  if (process.env.MF_EXTRA_IMAGES) await pool([...imgs], async s => {
    if (goneSet.has(s.toLowerCase())) { gone++; return; }
    let busy = false;
    for (const p of prefixes) {
      const r = await get(s, host + p, '2010', 2).then(r => r, () => 'busy');
      if (r === 'ok' || r === 'skip') return;
      if (r === 'busy') busy = true;
    }
    if (!busy) markGone(s);
  });
  // toc completeness
  const toc = fs.readdirSync(out).find(f => /^(lr|lh)tocc\.htm$/i.test(f));
  let report = `${folder}: cdx ${map.size}, ok ${ok}, skip ${skip}, known gone ${gone}, fail ${fail.length}, extra-imgs ${imgs.size}${process.env.MF_EXTRA_IMAGES ? ' tried' : ' not tried'}, gone list ${goneSet.size}`;
  if (toc) {
    const t = fs.readFileSync(out + toc, 'latin1');
    const pages = new Set([...t.matchAll(/"((?:lr|lh)[a-z0-9]+\.htm)/gi)].map(m => m[1].toLowerCase()));
    const now = new Set(fs.readdirSync(out).map(s => s.toLowerCase()));
    const miss = [...pages].filter(p => !now.has(p));
    report += `, toc pages ${pages.size}, missing ${miss.length}`;
    fs.mkdirSync(WORK + 'missing', { recursive: true }); fs.writeFileSync(WORK + 'missing/' + folder + '.txt', miss.join('\n'));
  }
  console.log(report);
  if (fail.length) console.log(fail.slice(0, 30).join('\n'));
})();
