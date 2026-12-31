// node test.js state.json out/ : makes every view from a saved answer of /api/state, and the charts as files to look at.
const fs = require('fs'), {MAKE, figures, detail, parts} = require('./page/app.js'), [, , file, out] = process.argv;
const S = JSON.parse(fs.readFileSync(file, 'utf8')); S.now = Date.now() / 1000; S.open = new Set(S.tasks.filter(t => !['merged', 'done', 'dropped'].includes(t.state)).map(t => t.id));
const V = {'--ink': '#191919', '--soft': '#666', '--line': '#e2e2df', '--none': '#b9b9b5', '--s1': '#257de0', '--s2': '#f47230', '--s3': '#00b894', '--s4': '#f2a600'};
const bad = {...S.tasks[0], id: 'T9999', short: '<img src=x onerror=1>', title: '<b>', events: [{at: 1, verb: 'pass', gate: 'code', what: '<script>'}]};
for (const batch of ['', '297']) for (const [k, make] of Object.entries(MAKE)) {
  const h = make([...(['done', 'batches'].includes(k) ? [...S.tasks, ...S.archive] : S.tasks).filter(t => !batch || t.batch === batch), ...(batch ? [] : [bad])], S, {hours: 12, width: 1400, all: {}});
  if (/>undefined|undefined"|undefined %|NaN|<img src=x|<script>/.test(h)) throw new Error(k + ': ' + h.match(/.{60}(>undefined|undefined"|undefined %|NaN|<img src=x|<script>).{20}/)?.[0]);
  const s = h.match(/<svg[\s\S]*<\/svg>/); if (s) fs.writeFileSync(`${out}/${k}${batch}.svg`, s[0].replace('<svg', '<svg xmlns="http://www.w3.org/2000/svg" font-family="sans-serif" font-size="12"').replace(/var\((--\w+)\)/g, (_, v) => V[v]).replace(/(<svg[^>]*>)/, '$1<rect width="100%" height="100%" fill="#fff"/>'));
  console.log(k, batch, h.length);
}
for (const t of [...S.tasks, ...S.archive]) for (const h of [detail(t), JSON.stringify(parts(t, S.now))]) if (/>undefined|"undefined|NaN/.test(h)) throw new Error(t.id);
if (/<script>/.test(detail(bad))) throw new Error('not escaped'); console.log(figures(S).replace(/<[^>]+>/g, ' '));
