// AOV and AOE of the open tasks, from the task files: network.md, network-aov.svg, network-aoe.svg.
// Called by rebuild-board.js. Frontmatter: `depends` (must be finished before), `after` (only an order: same files),
// `short` (a plain Chinese name for the pictures), estimate_h, progress.
const fs=require('fs');
module.exports=(T,date)=>{
 const warn=[],open=new Map(T.filter(t=>!['merged','dropped'].includes(t.st.split(' ')[0])).map(t=>[t.id,t]));
 const all=new Set(T.map(t=>t.id)),ids=s=>[...new Set(s.match(/T\d{4}/g)||[])];
 // The network is that of the high tasks and of what they wait for.
 const N=new Map(),take=id=>{const t=open.get(id);if(!t||N.has(id))return;const hard=ids(t.dep),soft=ids(t.after);
  for(const d of [...hard,...soft])if(!all.has(d))warn.push(`${id} depends on ${d}, which does not exist`);
  const n={id,t,name:t.short||t.title,hard:hard.filter(d=>open.has(d)),soft:soft.filter(d=>open.has(d)&&!hard.includes(d)),next:[],
   rest:t.est*(1-Math.min(100,parseInt(t.prog)||0)/100)};
  if(!t.est)warn.push(`${id} has no estimate`);
  N.set(id,n);[...n.hard,...n.soft].forEach(take)};
 [...open.values()].filter(t=>t.pr==='high').forEach(t=>take(t.id));
 const pred=n=>[...n.hard,...n.soft];
 for(const n of N.values())pred(n).forEach(d=>N.get(d).next.push(n.id));
 const order=[],mark={},visit=(id,way)=>{if(mark[id]===2)return;if(mark[id]===1)throw new Error('circle of dependencies: '+[...way,id].join(' -> '));mark[id]=1;pred(N.get(id)).forEach(d=>visit(d,[...way,id]));mark[id]=2;order.push(N.get(id))};
 [...N.keys()].sort().forEach(id=>visit(id,[]));
 for(const n of order){n.es=Math.max(0,...pred(n).map(d=>N.get(d).ef));n.ef=n.es+n.rest;n.level=Math.max(0,...pred(n).map(d=>N.get(d).level+1))}
 const end=Math.max(0,...order.map(n=>n.ef));
 for(const n of [...order].reverse()){n.lf=Math.min(end,...n.next.map(d=>N.get(d).lf-N.get(d).rest));n.slack=n.lf-n.ef;n.crit=n.slack<0.005}
 const linked=order.filter(n=>pred(n).length||n.next.length),alone=order.filter(n=>!pred(n).length&&!n.next.length);
 // Rows: the longest way first, each way in one row.
 const place=list=>{const row=new Map();let r=0;const tail=n=>n.rest+Math.max(0,...n.next.map(d=>tail(N.get(d))));
  const go=(n,at)=>{row.set(n.id,at);const kids=n.next.map(d=>N.get(d)).filter(k=>!row.has(k.id)).sort((a,b)=>tail(b)-tail(a));kids.forEach((k,i)=>{if(!row.has(k.id))go(k,i===0?at:++r)})};
  list.filter(n=>!pred(n).length).sort((a,b)=>tail(b)-tail(a)||a.id.localeCompare(b.id)).forEach(n=>{go(n,r);r++});return [row,r]};
 const esc=s=>String(s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
 const wide=c=>/[\u2e80-\uffff]/.test(c)?2:1,cut=(s,w)=>{let l=0,o='';for(const c of s){l+=wide(c);if(l>w)return o+'…';o+=c}return o};
 const h=x=>(Math.round(x*10)/10)+' h',RED='#c62828',GREY='#607080';
 const fill={running:'#e3f2fd',review:'#fff8e1','ready-to-merge':'#e8f5e9',blocked:'#fce4ec',planned:'#ffffff'},said={running:'进行中',review:'审查或修改',"ready-to-merge":'待合并',blocked:'卡住',planned:'未开始'};
 const svg=(w,hh,body)=>`<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${hh}" viewBox="0 0 ${w} ${hh}" font-family="system-ui,'Noto Sans CJK SC','Microsoft YaHei',sans-serif" font-size="12"><defs><marker id="a" viewBox="0 0 8 8" refX="8" refY="4" markerWidth="7" markerHeight="7" orient="auto"><path d="M0 0L8 4L0 8z" fill="context-stroke"/></marker></defs><rect width="100%" height="100%" fill="#fafbfc"/>${body}</svg>\n`;
 const state=n=>n.t.st.split(' ')[0];
 // AOV: a box for each task, an arrow for each "before".
 {const [row,rows]=place(linked),W=196,H=40,DX=246,DY=54,x=n=>16+n.level*DX,y=n=>44+row.get(n.id)*DY;let s='',b='';
  for(const n of linked)for(const d of pred(n)){const p=N.get(d),x1=x(p)+W,y1=y(p)+H/2,x2=x(n)-2,y2=y(n)+H/2,c=p.crit&&n.crit&&Math.abs(p.ef-n.es)<0.005;
   s+=`<path d="M${x1} ${y1}C${x1+30} ${y1} ${x2-30} ${y2} ${x2} ${y2}" fill="none" stroke="${c?RED:GREY}" stroke-width="${c?2.5:1.3}"${n.soft.includes(d)?' stroke-dasharray="5 4"':''} marker-end="url(#a)"/>`}
  for(const n of linked)b+=`<g><title>${esc(n.id+' '+n.t.title)}</title><rect x="${x(n)}" y="${y(n)}" width="${W}" height="${H}" rx="5" fill="${fill[state(n)]||'#fff'}" stroke="${n.crit?RED:GREY}" stroke-width="${n.crit?2.5:1}"/><text x="${x(n)+8}" y="${y(n)+16}">${esc(cut(n.name,28))}</text><text x="${x(n)+8}" y="${y(n)+32}" fill="${GREY}" font-size="11">${n.id} · 剩 ${h(n.rest)} · ${said[state(n)]||n.t.st}</text></g>`;
  const w=Math.max(720,32+(Math.max(0,...linked.map(n=>n.level))+1)*DX);
  fs.writeFileSync('network-aov.svg',svg(w,60+rows*DY,`<text x="16" y="22" font-size="14" font-weight="600">AOV：先后关系（${date}）</text><text x="290" y="22" fill="${GREY}">红 = 关键路径；虚线 = 改同样的文件，只是排队；蓝 = 进行中，黄 = 审查或修改，绿 = 待合并</text>${s}${b}`))}
 // AOE: a line for each task on the scale of hours, a numbered event at its beginning and end, dotted for its slack.
 let events=0;
 {const [row,rows]=place(linked),X=46,U=Math.max(40,Math.min(90,1000/Math.max(1,end))),DY=48,x=v=>X+v*U,y=n=>78+row.get(n.id)*DY;let s='',b='';
  for(let v=0;v<=Math.ceil(end);v++)s+=`<line x1="${x(v)}" y1="44" x2="${x(v)}" y2="${70+rows*DY}" stroke="#e3e7ea"/><text x="${x(v)}" y="40" text-anchor="middle" fill="${GREY}" font-size="11">${v} h</text>`;
  const ev=(vx,vy,n,c)=>`<circle cx="${vx}" cy="${vy}" r="9" fill="#fff" stroke="${c?RED:GREY}" stroke-width="${c?2.2:1.2}"/><text x="${vx}" y="${vy+4}" text-anchor="middle" font-size="10">${n}</text>`;
  const num=new Map();[...linked].sort((a,z)=>a.ef-z.ef||a.id.localeCompare(z.id)).forEach(n=>num.set(n.id,++events));
  for(const n of linked){const c=n.crit?RED:GREY,x1=x(n.es),x2=x(n.ef),yy=y(n),P=pred(n);
   if(!P.length)b+=ev(x1,yy,0,n.crit);
   for(const d of P){const p=N.get(d);if(y(p)!==yy||Math.abs(p.ef-n.es)>0.005)s+=`<path d="M${x(p.ef)} ${y(p)}L${x1} ${yy}" stroke="${p.crit&&n.crit?RED:'#9aa7b1'}" stroke-dasharray="4 3" fill="none"/>`}
   s+=`<line x1="${x1}" y1="${yy}" x2="${x2}" y2="${yy}" stroke="${c}" stroke-width="${n.crit?4:2.4}"/>`;
   if(n.slack>0.005&&!n.next.length)s+=`<line x1="${x2}" y1="${yy}" x2="${x(n.lf)}" y2="${yy}" stroke="#b7c2ca" stroke-dasharray="2 5"/>`;
   const room=Math.max(8,Math.floor((x2-x1-14)/6.2)),long=n.rest>0.05&&room>=14,zero=n.rest<=0.05&&n.next.some(d=>row.get(d)===row.get(n.id));
   b+=`<g><title>${esc(n.id+' '+n.t.title+' '+h(n.rest)+', slack '+h(n.slack))}</title>${ev(x2,yy,num.get(n.id),n.crit)}${long?`<text x="${x1+13}" y="${yy-7}" font-size="11" fill="${n.crit?RED:'#263238'}">${esc(cut(n.name,room))}</text>`:!n.next.length?`<text x="${x2+13}" y="${yy-6}" font-size="11">${esc(cut(n.name,30))}</text>`:zero?'':`<text x="${x1-4}" y="${yy+21}" font-size="10" fill="${GREY}">${esc(cut(n.name,24))}</text>`}</g>`}
  fs.writeFileSync('network-aoe.svg',svg(Math.max(760,x(Math.ceil(end))+230),90+rows*DY,`<text x="16" y="20" font-size="14" font-weight="600">AOE：最早时间和关键路径（${date}）</text><text x="330" y="20" fill="${GREY}">线 = 任务，长度 = 剩余估计工时；圆 = 事件；红 = 关键路径，点线 = 余量</text>${s}${b}`))}
 const row=n=>`| [${n.id}](${n.t.f}) | ${n.name.replace(/\|/g,'/')} | ${said[state(n)]||n.t.st} | ${h(n.rest)} | ${h(n.es)} | ${h(n.ef)} | ${h(n.lf-n.rest)} | ${h(n.lf)} | ${n.crit?'**0**':h(n.slack)} | ${[...n.hard,...n.soft.map(d=>d+'（排队）')].join(', ')} |`;
 const head='| 任务 | 名称 | 状态 | 剩余 | 最早开始 | 最早完成 | 最迟开始 | 最迟完成 | 余量 | 等待 |\n| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |\n';
 const crit=order.filter(n=>n.crit&&n.rest>0.005);
 fs.writeFileSync('network.md',`# AOV 和 AOE（${date}）

由 \`rebuild-board.js\` 从任务文件生成，不要手改。范围：未完成的高优先级任务，以及它们等待的任务。

- **关键路径：** ${crit.map(n=>`${n.name}（${h(n.rest)}）`).join(' → ')||'无'}，共 **${h(end)}**。
- 未完成 ${order.length} 个，剩余估计 ${h(order.reduce((a,n)=>a+n.rest,0))}；有先后关系的 ${linked.length} 个，独立的 ${alone.length} 个。
- 工时是估计值，进度 100% 而在审查或修改中的任务按 0 计。时间按「谁都不用等机器和人手」计算，所以是最短时间。
${warn.map(w=>'- 要补的数据：'+w).join('\n')}

## AOV

![AOV](network-aov.svg)

## AOE

![AOE](network-aoe.svg)

## 有先后关系的任务

${head}${[...linked].sort((a,b)=>a.slack-b.slack||a.es-b.es||a.id.localeCompare(b.id)).map(row).join('\n')}

## 独立的任务

${head}${[...alone].sort((a,b)=>a.slack-b.slack||a.id.localeCompare(b.id)).map(row).join('\n')}
`.replace(/\n{3,}/g,'\n\n'));
 console.log(`network: critical path ${h(end)}: ${crit.map(n=>n.id).join(' -> ')}${warn.length?'\n'+warn.join('\n'):''}`);
};
