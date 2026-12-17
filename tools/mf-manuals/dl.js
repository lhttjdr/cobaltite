// usage: node dl.js list.tsv   lines: timestamp<TAB>url<TAB>outpath ; sequential via curl, never overwrites
const fs = require('fs'), path = require('path'), os = require('os'), { execFile } = require('child_process');
const lines = fs.readFileSync(process.argv[2], 'utf8').split(/\r?\n/).filter(Boolean);
const TMP = path.join(process.env.MF_WORK || path.join(os.tmpdir(), 'mf-manuals'), 'tmp') + '/';
const sleep = ms => new Promise(r => setTimeout(r, ms));
const curl = (url, dest) => new Promise(res => execFile('curl', ['-sL', '-m', '180', '-A', 'Mozilla/5.0 (compatible; doc-archiver)', '-o', dest, '-w', '%{http_code}', url], (e, so) => res(parseInt(so) || 0)));
// As in book.js: a file is asked for at most $MF_TRIES times when the archive is busy, and one which
// it does not have (404, 403) is written to gone/ in the work folder and not asked for again, unless
// MF_RETRY_GONE=1.
const TRIES = +(process.env.MF_TRIES || 4);
const GONE = path.join(process.env.MF_WORK || path.join(os.tmpdir(), 'mf-manuals'), 'gone') + '/';
fs.mkdirSync(GONE, { recursive: true });
const goneLog = GONE + 'dl-' + path.basename(process.argv[2]) + '.txt';
const goneSet = new Set(process.env.MF_RETRY_GONE ? [] : (fs.existsSync(goneLog) ? fs.readFileSync(goneLog, 'utf8').split('\n').filter(Boolean) : []));
(async () => {
  let ok = 0, skip = 0, gone = 0, fail = [];
  for (const line of lines) {
    const [ts, url, out] = line.split('\t');
    if (fs.existsSync(out)) { skip++; continue; }
    if (goneSet.has(out)) { gone++; continue; }
    const wb = `http://web.archive.org/web/${ts}id_/${url}`, tmp = TMP + path.basename(out);
    let done = false;
    for (let a = 0; a < TRIES && !done; a++) {
      fs.mkdirSync(path.dirname(tmp), { recursive: true }); const st = await curl(wb, tmp);
      if (st === 200 && !fs.existsSync(tmp)) { fail.push(`empty	${line}`); done = true; break; }
      if (st === 200) {
        fs.mkdirSync(path.dirname(out), { recursive: true });
        if (!fs.existsSync(out)) { try { fs.copyFileSync(tmp, out, fs.constants.COPYFILE_EXCL); fs.unlinkSync(tmp); } catch (e) { fail.push("copy	" + line); done = true; break; } fs.appendFileSync(path.dirname(out) + '/sources.tsv', `${path.basename(out)}\t${wb}\n`); }
        ok++; done = true; break;
      }
      try { fs.unlinkSync(tmp); } catch (e) {}
      if (st === 404 || st === 403) { fail.push(`${st}\t${line}`); goneSet.add(out); fs.appendFileSync(goneLog, out + '\n'); done = true; break; }
      if (a + 1 < TRIES) await sleep(st === 429 || st === 0 ? 90000 : 15000);
    }
    if (!done) fail.push(`retry\t${line}`);
    await sleep(1500);
  }
  console.log(`${process.argv[2]}: ok ${ok} skip ${skip} known gone ${gone} fail ${fail.length}`);
  if (fail.length) fs.writeFileSync(process.argv[2] + '.fail', fail.join('\n') + '\n');
})();
