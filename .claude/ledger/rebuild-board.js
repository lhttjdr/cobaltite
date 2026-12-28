const fs=require('fs'),path=require('path');
const files=[...fs.readdirSync('tasks').filter(f=>/^T\d+.*\.md$/.test(f)).map(f=>'tasks/'+f),...fs.readdirSync('tasks/done').filter(f=>/^T\d+.*\.md$/.test(f)).map(f=>'tasks/done/'+f)];
const T=files.map(f=>{const s=fs.readFileSync(f,'utf8').replace(/\r/g,'');const fm=s.slice(4,s.indexOf('\n---\n',4));const g=k=>{const m=fm.match(new RegExp('^'+k+':\\s*(.*)$','m'));return m?m[1].trim().replace(/^"|"$/g,''):''};
 return {f,id:g('id'),title:g('title'),owner:g('owner'),pr:(p=>({'1':'high','2':'medium','3':'low'})[p]||p)(g('priority').split(' ')[0]),st:g('state'),prog:g('progress')||'0',dep:g('depends').replace(/[\[\]]/g,''),after:g('after'),short:g('short'),est:parseFloat(g('estimate_h'))||0,act:parseInt(g('actual_min'))||0}});
const ord={high:0,medium:1,low:2},sto={running:0,review:1,'ready-to-merge':2,blocked:3,planned:4,merged:5,dropped:6};
T.sort((a,b)=>(ord[a.pr]??3)-(ord[b.pr]??3)||(sto[a.st.split(' ')[0]]??4)-(sto[b.st.split(' ')[0]]??4)||a.id.localeCompare(b.id));
const rows=T.map(t=>`| [${t.id}](${t.f.replace('tasks/','tasks/')}) | ${t.title} | ${t.owner} | ${t.pr} | ${t.st} | ${t.prog}% | ${t.dep} |`).join('\n');
const goal=p=>{const L=T.filter(t=>t.pr===p&&t.st!=='dropped');const m=L.filter(t=>t.st==='merged').length;const run=L.filter(t=>['running','review','ready-to-merge'].includes(t.st)).length;const bl=L.filter(t=>t.st==='blocked').length;
 const E=L.reduce((s,t)=>s+t.est,0),D=L.reduce((s,t)=>s+(t.st==='merged'?t.est:t.est*(parseInt(t.prog)||0)/100),0),noest=L.filter(t=>!t.est).length,A=L.reduce((s,t)=>s+t.act,0);
 return `| ${p[0].toUpperCase()+p.slice(1)} priority | ${m}/${L.length} merged, ${run} active, ${bl} blocked | ${E?Math.round(100*D/E)+'% of '+E.toFixed(1)+' h':'—'} | ${(A/60).toFixed(1)} | ${E?(E-D).toFixed(1)+' h':'—'} | see 进度 | ${noest} without estimate |`};
let b=fs.readFileSync('board.md','utf8').replace(/\r/g,'');
const d=process.argv[2];
b=b.replace(/^# Board \(updated .*\)$/m,'# Board (updated '+d+')');
b=b.replace(/## Goals\n[\s\S]*?\n## Tasks\n[\s\S]*?\n(?=## )/,`## Goals\n\nGenerated from the task files (estimate_h, progress, actual_min). Ids: T0055–T0099 are created by the other session (根目录Agents文件), T0100 and up by the PM (agreed 2026-12-21 23:50).\n\n| Goal | Tasks | % by estimated hours | Actual h | Remaining h | Expected finish | Note |\n| --- | --- | --- | --- | --- | --- | --- |\n${goal('high')}\n${goal('medium')}\n${goal('low')}\n\n## Tasks\n\n| Id | Title | Owner | Priority | State | Progress | Depends |\n| --- | --- | --- | --- | --- | --- | --- |\n${rows}\n\n`);
fs.writeFileSync('board.md',b);
// Kanban view: board.html (self-contained, no network). Open it in a browser.
const esc=s=>String(s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
const cols=[['planned','排队'],['blocked','阻塞'],['running','进行中'],['review','审查/待测'],['ready-to-merge','待合并'],['merged','已合并'],['dropped','已放弃']];
const colOf=t=>{const s=t.st.split(' ')[0];return cols.some(c=>c[0]===s)?s:'planned'};
const card=t=>`<div class="card p-${esc(t.pr)}" data-pr="${esc(t.pr)}" data-q="${esc((t.id+' '+t.title+' '+t.owner).toLowerCase())}"><div class="h"><a href="${esc(t.f)}">${esc(t.id)}</a><span class="pr">${esc(t.pr)}</span></div><div class="t">${esc(t.title)}</div><div class="m">${esc(t.owner)}${t.est?' · 估 '+t.est+' h':''}${t.act?' · 实 '+(t.act/60).toFixed(1)+' h':''}${t.dep?' · 依赖 '+esc(t.dep):''}</div><div class="bar"><i style="width:${Math.min(100,parseInt(t.prog)||0)}%"></i></div></div>`;
const goalsHtml=['high','medium','low'].map(p=>{const L=T.filter(t=>t.pr===p&&t.st!=='dropped');const m=L.filter(t=>t.st==='merged').length;const E=L.reduce((s,t)=>s+t.est,0),D=L.reduce((s,t)=>s+(t.st==='merged'?t.est:t.est*(parseInt(t.prog)||0)/100),0);const pc=E?Math.round(100*D/E):0;return `<div class="goal"><b>${p}</b> ${m}/${L.length} 已合并 · 按工时 ${pc}%<div class="bar"><i style="width:${pc}%"></i></div></div>`}).join('');
const html=`<!DOCTYPE html><html lang="zh"><head><meta charset="utf-8"><title>Cobaltite board ${esc(d)}</title><style>
body{font:13px system-ui,sans-serif;margin:0;background:#f4f5f7;color:#172b4d}header{padding:10px 16px;background:#fff;border-bottom:1px solid #ddd;display:flex;gap:16px;align-items:center;flex-wrap:wrap}
.goal{min-width:200px}.bar{height:4px;background:#e3e5e8;border-radius:2px;margin-top:4px}.bar i{display:block;height:100%;background:#36b37e;border-radius:2px}
.cols{display:flex;gap:10px;padding:12px;overflow-x:auto;align-items:flex-start}.col{background:#ebecf0;border-radius:6px;min-width:250px;max-width:250px;padding:8px}.col h3{margin:0 0 8px;font-size:13px}
.col.closed .card{display:none}.col h3{cursor:pointer}.card{background:#fff;border-radius:4px;padding:6px 8px;margin-bottom:6px;box-shadow:0 1px 1px #0002;border-left:4px solid #999}
.p-high{border-left-color:#de350b}.p-medium{border-left-color:#ff991f}.p-low{border-left-color:#6b778c}.h{display:flex;justify-content:space-between}.h a{font-weight:600;color:#0052cc;text-decoration:none}.pr{color:#6b778c}.t{margin:2px 0}.m{color:#6b778c;font-size:12px}
input,select{font:inherit;padding:3px}</style></head><body><header><b>Cobaltite board</b><span>更新 ${esc(d)}</span>${goalsHtml}
<select id="pr"><option value="">全部优先级</option><option>high</option><option>medium</option><option>low</option></select><input id="q" placeholder="搜索 id / 标题 / 负责人"></header>
<div class="cols">${cols.map(([k,n])=>{const L=T.filter(t=>colOf(t)===k);return `<div class="col${k==='merged'||k==='dropped'?' closed':''}"><h3>${n} (<span>${L.length}</span>)${k==='merged'||k==='dropped'?' ▸':''}</h3>${L.map(card).join('')}</div>`}).join('')}</div>
<script>const f=()=>{const p=pr.value,s=q.value.toLowerCase();document.querySelectorAll('.card').forEach(c=>{c.hidden=(p&&c.dataset.pr!==p)||(s&&!c.dataset.q.includes(s))});document.querySelectorAll('.col').forEach(c=>{c.querySelector('h3 span').textContent=[...c.querySelectorAll('.card')].filter(x=>!x.hidden).length})};pr.onchange=f;q.oninput=f;
document.querySelectorAll('.col h3').forEach(h=>h.onclick=()=>h.parentNode.classList.toggle('closed'));</script></body></html>`;
fs.writeFileSync('board.html',html);
require('./network.js')(T,d);
