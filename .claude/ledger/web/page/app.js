// The live board: makes each view as text from /api/state. The makers are plain functions, so that web/test.js can run them.
'use strict';
const esc = s => String(s ?? '').replace(/[&<>"']/g, c => ({'&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;'}[c]));
const LOOPS = {study: ['先行调查', '--s1'], design: ['内部设计', '--s2'], code: ['代码', '--s3'], unit: ['单体测试', '--s4']};
const PRIO = {high: '高', medium: '中', low: '低'};
const VERB = {submit: '提交审查', pass: '审查通过', return: '退回'};
const VIEWS = [['kanban', '看板'], ['wbs', 'WBS'], ['gantt', '甘特图'], ['burn', '燃尽图'], ['aoe', 'AOE'], ['aov', 'AOV'], ['table', '表格'], ['batches', '批次'], ['done', '已完成']];
const closed = t => ['merged', 'done', 'dropped'].includes(t.state);
const inWork = t => ['doing', 'running', 'review', 'blocked', 'merge-queue', 'ready-to-merge'].includes(t.state) || !closed(t) && t.events.length > 0;
const STEPS = {study: '调查', design: '设计', code: '实装', unit: '测试'};
const MARKS = {passed: ['✓', 'good'], submitted: ['◔', 'warn'], returned: ['↩', 'bad'], open: ['○', '']};
const pad = n => String(n).padStart(2, '0');
const clock = s => { const d = new Date(s * 1000); return `${d.getMonth() + 1}-${d.getDate()} ${pad(d.getHours())}:${pad(d.getMinutes())}`; };
const byPoints = (a, b) => (b.points ?? -1) - (a.points ?? -1) || a.id.localeCompare(b.id);

// The kanban column is flow only: todo / doing / blocked / merge-queue / done.
// The WBS sub-tasks (调查, 设计, 实装, 测试) are shown as a checklist on the card, never as a column.
function columnOf(t) {
  if (closed(t)) return 'done';
  if (t.state === 'blocked') return 'blocked';
  if (t.state === 'merge-queue' || t.state === 'ready-to-merge') return 'merge';
  if (t.state === 'doing' || t.state === 'running' || t.state === 'review') return 'doing';
  return t.events.length > 0 ? 'doing' : 'plan';
}
function wbsLine(t) {
  if (closed(t) && !t.events.length) return '';
  const g = t.gates || {};
  return '<div class="wbs">' + Object.entries(STEPS).map(([k, n]) => {
    const [m, c] = MARKS[g[k] || 'open'] || MARKS.open;
    return `<span class="${c}" title="${LOOPS[k][0]}"><b>${n}</b> ${m}</span>`;
  }).join('') + '</div>';
}
// The board badge is the generic flow state only (the PM's vocabulary). What a development task is doing inside
// — its WBS sub-tasks 调查/设计/实装/测试 — belongs to the development skill and is shown in the WBS and gantt views.
function badge(t) {
  if (closed(t)) return t.state === 'dropped' ? ['不做', ''] : ['✓ 已合并', 'good'];
  if (t.state === 'blocked') return ['■ 卡住', 'bad'];
  if (t.state === 'merge-queue' || t.state === 'ready-to-merge') return ['◔ 确认中', 'warn'];
  if (!inWork(t)) return ['', ''];
  return ['● 进行中', ''];
}
function card(t) {
  const [b, kind] = badge(t), n = t.returns?.[t.loop] || 0;
  return `<button class="card" data-id="${esc(t.id)}"><div>${esc(t.short)}</div>` +
    (b ? `<div class="badge ${kind}">${b}${n && !inWork(t) ? '' : ''}</div>` : '') +
    (!closed(t) && inWork(t) && t.progress != null ? `<div class="prog" data-p="${t.progress}" role="progressbar" aria-valuenow="${t.progress}"><i style="width:${t.progress}%"></i></div>` : '') +
    `<div class="meta"><span>${esc(t.id)}</span>${t.batch ? `<span>第 ${esc(t.batch)} 批</span>` : ''}<span>${PRIO[t.priority] || ''}</span>${t.points != null ? `<span>${t.points} 分</span>` : ''}${t.est ? `<span>${t.est} h</span>` : ''}</div></button>`;
}
function kanbanCols(L, S, ui, key) {
  const cols = [['plan', '待办', '--none'], ['doing', '进行中', '--s1'], ['blocked', '卡住', '--bad'], ['merge', '确认中', '--good'], ['done', '✓ 已完成', '--good']];
  return '<div class="columns">' + cols.map(([k, name, color]) => {
    let C = L.filter(t => columnOf(t) === k);
    if (k === 'done') C.sort((a, b) => (b.end || 0) - (a.end || 0)); else C.sort(byPoints);
    const mk = key + ':' + k, max = ui.all?.[mk] ? C.length : 15;
    return `<section class="column"><h2><i class="dot" style="background:var(${color})"></i>${name} <small>${C.length}</small></h2>` +
      C.slice(0, max).map(card).join('') + (C.length > 15 ? `<button class="more" data-more="${mk}">${ui.all?.[mk] ? '收起' : `显示其余 ${C.length - 15} 个`}</button>` : '') +
      (C.length ? '' : '<p class="note">没有任务</p>') + '</section>';
  }).join('') + '</div>';
}
// The board is grouped by batch, each batch an accordion section; tasks with no batch stay at the bottom as Backlog.
function kanban(T, S, ui) {
  const T2 = T.filter(t => !closed(t));  // open tasks only: sprint groups add their closed ones, Backlog shows open alone
  const cols = new Set(ui.collapsed || []), opened = new Set(ui.opened || []);
  const batches = [...new Set([...T.map(t => t.sprint || t.batch || ''), ...T.map(t => t.from_sprint || '').filter(Boolean), ...Object.keys(S.batches || {})])].sort((a, b) => (a === '') - (b === '') || Number(b) - Number(a));
  const newest = batches.find(b => b !== '') || '';
  const group = b => {
    const L = b ? T.filter(t => (t.sprint || t.batch || '') === b) : T2.filter(t => !(t.sprint || t.batch)), key = b ? 'batch:' + b : 'backlog';
    const shut = cols.has(key) ? true : (opened.has(key) ? false : b !== newest);
    const name = b ? `Sprint ${b}（第 ${b} 批）` : 'Backlog（未分配）';
    const counts = ['doing', 'blocked', 'merge', 'done'].map(k => [k, L.filter(t => columnOf(t) === k).length]).filter(([, n]) => n > 0)
      .map(([k, n]) => `${k === 'doing' ? '进行中' : k === 'blocked' ? '卡住' : k === 'merge' ? '确认中' : '已完成'} ${n}`).join(' · ');
    const moved = b ? T.filter(t => t.from_sprint === b) : [];
    const note = moved.length ? `<p class="note">结转至 Sprint 306（未完成，同一任务号继续）：${moved.map(t => esc(t.id)).join('、')}</p>` : '';
    return `<section class="batch-group"><h4><button class="tw" data-toggle="${esc(key)}" title="${shut ? '展开' : '折叠'}">${shut ? '▸' : '▾'}</button>${esc(name)} <small>${L.length} 个${counts ? ' · ' + counts : ''}${moved.length ? ` · 结转 ${moved.length}` : ''}</small></h4>` +
      (shut ? '' : note + kanbanCols(L, S, ui, key)) + '</section>';
  };
  const sprints = batches.filter(b => b !== ''), back = batches.includes('') ? T2.filter(t => !(t.sprint || t.batch)) : [];
  const shutS = cols.has('sprints') ? true : !opened.has('sprints') && false;
  const shutB = cols.has('backlog') ? true : !opened.has('backlog');
  const recent = [...S.tasks, ...(S.archive || [])].filter(t => closed(t) && t.state !== 'dropped' && t.end && S.now - t.end < 86400).sort((a, b) => b.end - a.end);
  return `<section class="layer"><h2><button class="tw" data-toggle="sprints">${shutS ? '▸' : '▾'}</button>Sprints（冲刺）<small>${sprints.length} 个批次，${sprints.reduce((a, b) => a + T2.filter(t => (t.sprint || t.batch) === b).length, 0)} 个任务</small></h2>` +
    (shutS ? '' : (sprints.length ? sprints.map(group).join('') : '<p class="note">没有批次</p>')) + '</section>' +
    `<section class="layer layer-backlog"><h2><button class="tw" data-toggle="backlog">${shutB ? '▸' : '▾'}</button>Backlog（待办池）<small>${back.length} 个</small></h2>` +
    (shutB ? '' : (back.length ? kanbanCols(back, S, ui, 'backlog') : '<p class="note">没有待办任务</p>')) + '</section>';
}

// What a task did when: a part for each hand-in and each review; before the first record of a loop only "in work" is known.
function parts(t, now) {
  const out = [], E = t.events.filter(e => LOOPS[e.gate]); let at = t.start ?? E[0]?.at;
  if (at == null) return out;
  const stop = t.end ?? now;
  if (!E.length) { out.push({from: at, to: stop, gate: '', what: '进行中（没有分环节的记录）'}); return out; }
  for (let i = 0; i < E.length; i++) {
    const e = E[i], review = e.verb !== 'submit';
    if (e.at > at) out.push(i ? {from: at, to: e.at, gate: e.gate, review, what: `${LOOPS[e.gate][0]}：${review ? '审查' : '编写或修改'}`}
                              : {from: at, to: e.at, gate: '', what: '进行中（没有分环节的记录）'});
    at = Math.max(at, e.at);
  }
  const l = E[E.length - 1];
  if (!closed(t) && stop > at) {
    const gate = t.loop === 'batch' ? '' : t.loop, wait = gate === 'unit' && t.gates.code === 'passed' && t.gates.unit === 'open';
    out.push({from: at, to: stop, gate, review: l.verb === 'submit', wait, what: !gate ? '等集成测试' : wait ? '等机器做单体测试' : `${LOOPS[gate][0]}：${l.verb === 'submit' ? '等审查' : '编写或修改'}`});
  }
  return out;
}
function gantt(T, S, ui) {
  const now = S.now, back = ui.hours * 3600, from = now - back, ahead = Math.max(3600, back * .3), W = Math.max(760, ui.width - 30), LEFT = 236, RH = 26, TOP = 26;
  const X = s => LEFT + (Math.min(Math.max(s, from), now + ahead) - from) / (back + ahead) * (W - LEFT - 10);
  const L0 = T.map(t => [t, parts(t, now)])
    .sort(([a], [b]) => closed(a) - closed(b) || (closed(a) ? b.end - a.end : (a.start ?? 0) - (b.start ?? 0)));
  // WBS tree: a parent node gets a summary row, its children follow indented; a child can have children again.
  // A child with no time segment yet (todo) still gets its row under its parent.
  const pairs = new Map(L0.map(([t, P]) => [t.id, [t, P]])), kids = new Map();
  for (const [t] of L0) if (t.parent && pairs.has(t.parent)) { if (!kids.has(t.parent)) kids.set(t.parent, []); kids.get(t.parent).push(t.id); }
  const order = [], seen = new Set(), cset = new Set(ui.collapsed || []);
  const add = (id, depth, force) => {
    if (seen.has(id)) return; seen.add(id);
    const [t, P] = pairs.get(id), ch = (kids.get(id) || []).filter(c => !seen.has(c));
    if (ch.length) {
      let a = Infinity, z = -Infinity;
      const span1 = (id2, d) => { const [ct, cp] = pairs.get(id2); for (const p of cp) { a = Math.min(a, p.from); z = Math.max(z, p.to); } for (const c2 of (kids.get(id2) || [])) span1(c2, d + 1); };
      for (const c of ch) span1(c, 0);
      order.push({t, P: [], depth, group: true, count: ch.length, a, z, shut: cset.has(id)});
      if (!cset.has(id)) for (const c of ch) add(c, depth + 1, true);
    } else if (P.length || force) order.push({t, P, depth, group: false});
  };
  for (const [t] of L0) if (!(t.parent && pairs.has(t.parent))) add(t.id, 0, false);
  const L = order, max = ui.all?.gantt ? L.length : 60, R = L.slice(0, max);
  if (!R.length) return '<p class="note">这个范围内没有任务。</p>';
  const H = TOP + R.length * RH + 8, step = [900, 1800, 3600, 7200, 14400, 28800, 43200, 86400].find(s => (back + ahead) / s <= (W - LEFT) / 80) || 86400;
  const zone = new Date(now * 1000).getTimezoneOffset() * 60; let grid = '';
  for (let s = Math.ceil((from - zone) / step) * step + zone; s < now + ahead; s += step)
    grid += `<line x1="${X(s).toFixed(1)}" x2="${X(s).toFixed(1)}" y1="${TOP - 6}" y2="${H}" stroke="var(--line)"/><text class="soft" x="${(X(s) + 3).toFixed(1)}" y="12">${step >= 86400 ? clock(s).split(' ')[0] : clock(s)}</text>`;
  const rows = R.map((r, i) => {
    const t = r.t, P = r.P, y = TOP + i * RH, indent = r.depth * 14;
    const tw = r.group ? (r.shut ? '▸' : '▾') : '', label = (r.depth ? '· ' : '') + t.id + ' ' + t.short, name = [...label]; let used = 0, cut = '';
    for (const c of name) { used += c.charCodeAt(0) > 255 ? 12 : 6.8; if (used > LEFT - 38 - indent) { cut += '…'; break; } cut += c; }
    let s = `<g data-id="${esc(t.id)}" style="cursor:pointer"><rect x="0" y="${y}" width="${W}" height="${RH}" fill="transparent" data-tip="${esc(t.id + '  ' + t.short + (r.group ? `（${r.count} 个子节点）` : ''))}"/>` +
      (r.group ? `<text class="tw" data-toggle="${esc(t.id)}" x="${4 + indent}" y="${y + 18}" style="cursor:pointer">${tw}</text>` : '') +
      `<text x="${(r.group ? 18 : 4) + indent}" y="${y + 17}" ${r.group ? 'font-weight="600"' : ''}>${esc(cut)}</text>`;
    if (r.group) {
      if (r.z >= r.a) {
        const a = Math.max(from, r.a), z = Math.min(now + ahead, Math.max(r.z, r.a));
        s += `<rect x="${X(a).toFixed(1)}" y="${y + 10}" width="${Math.max(4, X(z) - X(a)).toFixed(1)}" height="6" rx="3" fill="var(--soft)" fill-opacity=".45" data-tip="${esc(`${t.short}\n${r.count} 个子节点的合计跨度`)}"/>`;
      }
    } else if (!P.length) s += `<text x="${X(now) - 4}" y="${y + 17}" text-anchor="end" class="soft">未开始</text>`;
    for (const p of P) {
      if (p.to < from) continue;
      const a = X(p.from), w = Math.max(2, X(p.to) - a - 1), color = p.gate ? `var(${LOOPS[p.gate][1]})` : 'var(--none)';
      const light = p.review || p.wait;
      s += `<rect x="${a.toFixed(1)}" y="${y + 5}" width="${w.toFixed(1)}" height="${RH - 10}" rx="3" fill="${color}" ${light ? `fill-opacity=".28" stroke="${color}"` : ''} data-tip="${esc(`${t.short}\n${p.what}\n${clock(p.from)} 到 ${p.to === now ? '现在' : clock(p.to)}，${span(p.to - p.from)}`)}"/>`;
    }
    const rest = closed(t) ? 0 : t.est * (1 - t.progress / 100) * 3600;
    if (rest > 0) s += `<rect x="${X(now).toFixed(1)}" y="${y + 8}" width="${Math.max(2, X(now + rest) - X(now)).toFixed(1)}" height="${RH - 16}" rx="3" fill="none" stroke="var(--soft)" stroke-dasharray="3 3" data-tip="${esc(`${t.short}\n剩余估计 ${span(rest)}（估计工时 × 未完成比例）`)}"/>`;
    return s + '</g>';
  }).join('');
  return `<div class="legend">${Object.values(LOOPS).map(([n, c]) => `<span><i style="background:var(${c})"></i>${n}</span>`).join('')}<span><i style="background:var(--none)"></i>未分环节</span><span><i style="border:1px solid var(--soft);opacity:.7;background:color-mix(in srgb,var(--soft) 25%,transparent)"></i>浅色：在审查或等机器</span><span><i style="border:1px dashed var(--soft)"></i>剩余估计工时</span></div>` +
    `<div class="chart"><svg width="${W}" height="${H}" role="img" aria-label="甘特图，${R.length} 个任务">${grid}${rows}<line x1="${X(now)}" x2="${X(now)}" y1="${TOP - 6}" y2="${H}" stroke="var(--ink)" stroke-width="1.5"/><text x="${X(now) + 4}" y="${H - 2}" class="soft">现在</text></svg></div>` +
    (L.length > 60 ? `<button class="more" data-more="gantt">${ui.all?.gantt ? '收起' : `显示其余 ${L.length - 60} 个`}</button>` : '') +
    '<p class="note">虚线只是各任务自己的剩余估计，没有计入先后关系、机器和人手；先后关系见 AOE。</p>';
}
const span = s => s < 5400 ? `${Math.round(s / 60)} 分钟` : `${(s / 3600).toFixed(1)} 小时`;

function burn(T, S, ui) {
  const now = S.now, B = S.burn.filter(b => now - b[0] < Math.max(24, ui.hours) * 3600); if (B.length < 2) return '<p class="note">数据不够。</p>';
  const W = Math.max(700, ui.width - 30), H = 380, l = 56, r = 90, t = 14, b = 34, x0 = B[0][0], x1 = B[B.length - 1][0];
  const lo = Math.floor(Math.min(...B.map(p => p[2])) / 50) * 50, hi = Math.ceil(Math.max(...B.map(p => p[1])) / 50) * 50 || 50;
  const X = s => l + (s - x0) / (x1 - x0 || 1) * (W - l - r), Y = v => t + (hi - v) / (hi - lo || 1) * (H - t - b);
  const path = k => B.map((p, i) => `${i ? 'L' : 'M'}${X(p[0]).toFixed(1)} ${Y(p[k]).toFixed(1)}`).join('');
  let grid = ''; const step = Math.max(50, Math.ceil((hi - lo) / 6 / 50) * 50);
  for (let v = lo; v <= hi; v += step) grid += `<line x1="${l}" x2="${W - r}" y1="${Y(v)}" y2="${Y(v)}" stroke="var(--line)"/><text class="soft" x="${l - 8}" y="${Y(v) + 4}" text-anchor="end">${v}</text>`;
  const n = Math.max(1, Math.floor((W - l - r) / 110));
  for (let i = 0; i <= n; i++) { const s = x0 + (x1 - x0) * i / n; grid += `<text class="soft" x="${X(s)}" y="${H - 10}" text-anchor="middle">${clock(s)}</text>`; }
  const hit = B.map((p, i) => { const a = i ? (X(B[i - 1][0]) + X(p[0])) / 2 : l, z = i < B.length - 1 ? (X(p[0]) + X(B[i + 1][0])) / 2 : W - r;
    return `<rect x="${a.toFixed(1)}" y="${t}" width="${Math.max(1, z - a).toFixed(1)}" height="${H - t - b}" fill="transparent" data-tip="${esc(`${clock(p[0])}\n全部 ${p[1]}，已完成 ${p[2]}，未完成 ${p[1] - p[2]}`)}"/>`; }).join('');
  const e = B[B.length - 1], f = B[0];
  return `<p>从 ${clock(f[0])} 起新增 ${e[1] - f[1]} 个，完成 ${e[2] - f[2]} 个，未完成 ${f[1] - f[2]} → <b>${e[1] - e[2]}</b>。</p><div class="chart"><svg width="${W}" height="${H}" role="img" aria-label="全部任务和已完成任务">${grid}` +
    `<path d="${path(1)}L${X(x1)} ${Y(e[2])}${[...B].reverse().map(p => `L${X(p[0]).toFixed(1)} ${Y(p[2]).toFixed(1)}`).join('')}Z" fill="var(--soft)" fill-opacity=".1"/>` +
    `<path d="${path(1)}" fill="none" stroke="var(--s2)" stroke-width="2"/><path d="${path(2)}" fill="none" stroke="var(--s1)" stroke-width="2"/>` +
    `<text x="${W - r + 8}" y="${Y(e[1]) + 4}">全部 ${e[1]}</text><text x="${W - r + 8}" y="${Y(e[2]) + 4}">完成 ${e[2]}</text>${hit}</svg></div><p class="note">两条线之间就是未完成的任务。变窄才说明在收敛。</p>`;
}
function table(T, S) {
  const L = T.filter(t => !closed(t)).sort((a, b) => inWork(b) - inWork(a) || byPoints(a, b));
  return `<div class="chart" style="padding:0"><table><thead><tr><th>编号</th><th>任务</th><th>环节</th><th>状态</th><th class="n">退回</th><th class="n">分数</th><th>优先级</th><th>批次</th><th class="n">估计 h</th><th class="n">进度</th><th>要等</th></tr></thead><tbody>` +
    L.map(t => { const k = columnOf(t), open = t.deps.filter(d => S.open.has(d)); return `<tr data-id="${esc(t.id)}"><td>${esc(t.id)}</td><td>${esc(t.short)}</td><td>${k === 'plan' ? '待办' : k === 'batch' ? '集成测试' : LOOPS[k][0]}</td><td class="${badge(t)[1]}">${badge(t)[0]}</td><td class="n">${Object.values(t.returns || {}).reduce((a, b) => a + b, 0) || ''}</td><td class="n">${t.points ?? ''}</td><td>${PRIO[t.priority] || ''}</td><td>${esc(t.batch)}</td><td class="n">${t.est || ''}</td><td class="n">${t.progress} %</td><td>${open.map(esc).join(' ')}</td></tr>`; }).join('') + '</tbody></table></div>';
}
const network = k => `<p class="note">高优先级任务和它们要等的任务，每分钟按账本重画一次。${k === 'aoe' ? '线的长度是剩余估计工时，红色是关键路径。' : '箭头表示先后，红色是关键路径。'}</p><div class="chart net"><img src="/${k}.svg?${Math.floor(Date.now() / 60000)}" alt="${k.toUpperCase()} 网络图"></div>`;
// Every closed task, the newest first or by number.
function done(T, S, ui) {
  const byId = (a, b) => a.id < b.id ? -1 : 1, L = T.filter(closed).sort(ui.sort === 'id' ? byId : (a, b) => (b.end || 0) - (a.end || 0) || byId(b, a)), no = L.filter(t => t.state === 'dropped').length;
  return `<p>找到 ${L.length} 个：合并 ${L.length - no} 个，决定不做 ${no} 个。任务文件都在账本的 tasks/done/ 里，不会删除。</p><div class="chart" style="padding:0"><table><thead><tr><th><button class="link" data-sort="id">编号${ui.sort === 'id' ? ' ↑' : ''}</button></th><th>任务</th><th>结果</th><th>优先级</th><th>批次</th><th class="n">估计 h</th><th><button class="link" data-sort="end">完成时间${ui.sort === 'id' ? '' : ' ↓'}</button></th></tr></thead><tbody>` +
    L.map(t => `<tr data-id="${esc(t.id)}"><td>${esc(t.id)}</td><td>${esc(t.short)}</td><td class="${badge(t)[1]}">${badge(t)[0]}</td><td>${PRIO[t.priority] || ''}</td><td>${esc(t.batch)}</td><td class="n">${t.est || ''}</td><td>${t.end ? clock(t.end) : ''}</td></tr>`).join('') +
    `</tbody></table></div>`;
}
// Every batch, the newest first: how much it held, when it was closed, how often reviews returned a task.
function batches(T, S) {
  const B = new Map(); for (const t of T) if (t.batch) (B.get(t.batch) || B.set(t.batch, []).get(t.batch)).push(t);
  const rows = [...B].sort((a, b) => b[0] - a[0]).map(([b, L]) => {
    const fin = L.filter(closed), ends = fin.map(t => t.end).filter(Boolean).sort((x, y) => x - y), left = L.length - fin.length, no = fin.filter(t => t.state === 'dropped').length;
    return `<tr data-batch="${esc(b)}"><td><button class="link">第 ${esc(b)} 批</button></td><td class="${left ? '' : 'good'}">${left ? (fin.length || L.some(inWork) ? '进行中' : '计划') : '✓ 已合并'}</td><td class="n">${L.length}</td><td class="n">${fin.length - no}</td><td class="n">${no || ''}</td><td class="n">${left || ''}</td><td class="n">${L.reduce((s, t) => s + t.est, 0).toFixed(1)}</td><td class="n">${S.returns[b] ?? '–'}</td><td>${!left && ends.length ? clock(ends[ends.length >> 1]) : ''}</td></tr>`;
  });
  return `<p>共 ${rows.length} 批。点一行看这一批的任务。</p><div class="chart" style="padding:0"><table><thead><tr><th>批次</th><th>状态</th><th class="n">任务</th><th class="n">合并</th><th class="n">不做</th><th class="n">未完成</th><th class="n">估计 h</th><th class="n">审查退回</th><th>合并时间</th></tr></thead><tbody>${rows.join('')}</tbody></table></div><p class="note">较早的任务文件没有写批次，这里按任务记录和合并时间推出；第 187 批以前没有账本记录，审查退回从第 291 批开始记。</p>`;
}
function wbs(T, S, ui) {
  const All = [...T, ...(S.archive || [])], byId = new Map(All.map(t => [t.id, t])), openIds = new Set(T.map(t => t.id));
  const kids = new Map();
  for (const t of All) {
    const p = t.parent && byId.has(t.parent) && openIds.has(t.parent) ? t.parent : '';
    if (p) { if (!kids.has(p)) kids.set(p, []); kids.get(p).push(t); }
  }
  for (const L of kids.values()) L.sort(byPoints);
  const roots = T.filter(t => !(t.parent && openIds.has(t.parent))).sort(byPoints);
  const collapsed = new Set(ui.collapsed || []);
  // A task's children are its four process sub-tasks (调查/设计/实装/测试). A slice cut out of a task B is placed under
  // the sub-task where it was cut (the task file's split_at:; default design), so no slice stands beside the four steps.
  const row = (t, depth) => {
    const [b, kind] = badge(t), n = kids.get(t.id) || [];
    const sum = n.reduce((a, c) => a + (c.est || 0), 0);
    const g = t.gates || {}, r = t.returns || {};
    const shut = collapsed.has(t.id);
    const mark = `<button class="tw" data-toggle="${esc(t.id)}" title="${shut ? '展开' : '折叠'}">${shut ? '▸' : '▾'}</button>`;
    let out = `<tr data-id="${esc(t.id)}"><td style="padding-left:${10 + depth * 18}px">${mark}${esc(t.id)}</td>` +
      `<td>${esc(t.short)}${n.length ? ` <small>（拆出 ${n.length} 个切片）</small>` : ''}</td>` +
      `<td>${b ? `<span class="${kind}">${b}</span>` : ''}</td>` +
      `<td class="n">${t.est ? t.est + ' h' : ''}</td>` +
      `<td class="n">${n.length ? sum.toFixed(1) + ' h' : ''}</td>` +
      `<td>${esc(t.deps.join(' '))}</td></tr>`;
    if (shut) return out;
    for (const [k, name] of Object.entries(STEPS)) {
      const st = g[k] || 'open', [m, c] = MARKS[st] || MARKS.open, back = r[k] || 0;
      const text = st === 'passed' ? '已完成' : st === 'submitted' ? '等审查' : st === 'returned' ? '退回修改' : '待办';
      out += `<tr class="sub" data-id="${esc(t.id)}"><td style="padding-left:${10 + (depth + 1) * 18}px">└ ${name}</td>` +
        `<td>工序子任务（${k}）</td><td class="${c}">${m} ${text}${back ? `，退回 ${back} 次` : ''}</td><td></td><td></td><td></td></tr>`;
      for (const ch of n.filter(x => (x.split_at || 'design') === k)) out += row(ch, depth + 2);
    }
    return out;
  };
  const head = '<thead><tr><th>编号</th><th>内容</th><th>流程状态</th><th class="n">估算</th><th class="n">子项合计</th><th>依赖</th></tr></thead>';
  return `<p class="note">任务拆分树：每个任务的子节点是它的四道工序子任务（调查/设计/实装/测试）；在某道工序里拆出来的切片（任务文件的 parent: 与 split_at:，默认 design）挂在那道工序下面，不与四道工序并列。可逐级折叠。共 ${T.length} 个打开任务。</p>` +
    `<div class="chart" style="padding:0"><table>${head}<tbody>${roots.map(t => row(t, 0)).join('')}</tbody></table></div>`;
}
const MAKE = {kanban, wbs, gantt, burn, table, batches, done, aoe: () => network('aoe'), aov: () => network('aov')};

function figures(S) {
  const w = S.tasks.filter(t => !closed(t)), wait = w.filter(t => inWork(t) && t.gates?.[t.loop] === 'submitted').length, back = w.filter(t => inWork(t) && t.gates?.[t.loop] === 'returned').length;
  const day = S.burn.filter(b => S.now - b[0] < 86400), n = S.burn[S.burn.length - 1], add = n[1] - (day[0]?.[1] ?? n[1]), fin = n[2] - (day[0]?.[2] ?? n[2]);
  const F = [[`${S.closed} / ${S.total}`, '已完成 / 全部任务'], [S.work, '在做（上限 40）'], [wait, '等审查'], [back, '退回修改中'], [`+${add} / −${fin}`, '24 小时新增 / 完成'],
    [S.agents.length, '活动的代理（5 分钟内）'], [S.pool ? S.pool.count : '…', '在跑的机器'], [S.pool?.usd != null ? `${S.pool.usd.toFixed(1)} 美元` : '…', '今天的费用']];
  return F.map(([v, l]) => `<div class="fig"${l.startsWith('活动') ? ` data-tip="${esc(S.agents.map(a => a.what).join('\n') || '没有')}"` : ''}><b>${v}</b><span>${l}</span></div>`).join('');
}
function detail(t) {
  return `<button class="close" data-close>关闭</button><h2>${esc(t.short)}</h2><p>${esc(t.id)}：${esc(t.title)}</p><p class="note">${PRIO[t.priority] || ''}优先级${t.points != null ? `，${t.points} 分` : ''}${t.batch ? `，第 ${esc(t.batch)} 批` : ''}，估计 ${t.est} 小时，进度 ${t.progress} %，负责 ${esc(t.owner)}${t.deps.length ? `，依赖 ${t.deps.map(esc).join(' ')}` : ''}</p>` +
    (t.events.length ? `<ol>${t.events.map(e => `<li>${clock(e.at)} ${LOOPS[e.gate]?.[0] || esc(e.gate)} <b class="${e.verb === 'return' ? 'bad' : e.verb === 'pass' ? 'good' : ''}">${VERB[e.verb] || esc(e.verb)}</b><br><span class="note">${esc(e.what)}</span></li>`).join('')}</ol>` : '<p class="note">还没有分环节的记录。</p>');
}
if (typeof module !== 'undefined') module.exports = {MAKE, figures, detail, parts, columnOf, badge, esc};
else start();

function start() {
  const $ = id => document.getElementById(id), ui = {view: 'kanban', all: {}, hours: 24}; let S = null, tag = '', shown = '', ok = 0;
  try { Object.assign(ui, JSON.parse(localStorage.getItem('board') || '{}')); } catch {}
  if (!MAKE[ui.view]) ui.view = 'kanban';
  if (location.hash.slice(1) in MAKE) ui.view = location.hash.slice(1);
  $('tabs').innerHTML = VIEWS.map(([k, n]) => `<button role="tab" data-view="${k}">${n}</button>`).join('');
  $('prio').value = ui.prio || ''; $('find').value = ui.find || ''; $('range').value = String(ui.hours);
  const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches, sig = t => [t.state, t.loop, t.progress, t.events.length, JSON.stringify(t.gates || {}), JSON.stringify(t.returns || {})].join('|');
  let prevSig = new Map(), lastView = '', changedIds = new Set();
  const draw = () => {
    if (!S) return;
    S.now = Date.now() / 1000; S.open = new Set(S.tasks.filter(t => !closed(t)).map(t => t.id)); ui.width = $('view').clientWidth - 40;
    changedIds = new Set(); for (const t of S.tasks) { const k = sig(t), was = prevSig.get(t.id); if (was != null && was !== k) changedIds.add(t.id); prevSig.set(t.id, k); }
    const before = new Map(), widths = new Map();
    for (const el of $('view').querySelectorAll('.card[data-id], g[data-id]')) before.set(el.dataset.id + el.tagName, el.getBoundingClientRect());
    for (const b of $('view').querySelectorAll('.prog')) widths.set(b.closest('[data-id]').dataset.id, b.dataset.p);
    const beforeFigs = [...$('figures').querySelectorAll('.fig b')].map(b => b.textContent), same = ui.view === lastView;
    const old = ['done', 'batches', 'kanban'].includes(ui.view), All = old ? [...S.tasks, ...S.archive] : S.tasks, nums = [...new Set(All.filter(t => old || !closed(t)).map(t => t.batch).filter(Boolean))].sort((a, b) => b - a), opts = '<option value="">全部</option>' + nums.map(b => `<option value="${esc(b)}">第 ${esc(b)} 批</option>`).join('');
    if ($('batch').dataset.made !== opts) { $('batch').innerHTML = opts; $('batch').dataset.made = opts; }
    const batch = nums.includes(ui.batch) ? ui.batch : ''; $('batch').value = batch;
    document.querySelectorAll('#tabs button').forEach(b => b.setAttribute('aria-selected', String(b.dataset.view === ui.view)));
    $('rangebox').hidden = !['gantt', 'burn'].includes(ui.view); $('filters').hidden = ['aoe', 'aov'].includes(ui.view);
    const q = (ui.find || '').toLowerCase(), T = All.filter(t => (!batch || t.batch === batch) && (!ui.prio || t.priority === ui.prio) && (!q || `${t.id} ${t.short} ${t.title}`.toLowerCase().includes(q)));
    $('figures').innerHTML = figures(S);
    if (!reduce) $('figures').querySelectorAll('.fig b').forEach((b, i) => { if (beforeFigs[i] !== undefined && beforeFigs[i] !== b.textContent) b.animate([{opacity: .25, transform: 'translateY(-5px)'}, {opacity: 1, transform: 'none'}], {duration: 380, easing: 'cubic-bezier(.2,.8,.2,1)'}); });
    const html = MAKE[ui.view](T, S, ui);
    if (html !== shown) {
      const keep = [...document.querySelectorAll('.columns,.chart')].map(e => [e.scrollLeft, e.scrollTop]), focus = document.activeElement?.dataset?.id;
      $('view').innerHTML = shown = html;
      document.querySelectorAll('.columns,.chart').forEach((e, i) => { if (keep[i]) [e.scrollLeft, e.scrollTop] = keep[i]; });
      if (focus) $('view').querySelector(`button[data-id="${CSS.escape(focus)}"]`)?.focus({preventScroll: true});
      if (!reduce) {
        // FLIP: a card which moved slides from where it was; a new one fades in; a task whose state changed glows once.
        for (const el of $('view').querySelectorAll('.card[data-id], g[data-id]')) {
          const a = same && before.get(el.dataset.id + el.tagName);
          if (a) {
            const r = el.getBoundingClientRect(), dx = a.left - r.left, dy = a.top - r.top;
            if (Math.abs(dx) > .5 || Math.abs(dy) > .5) el.animate([{transform: `translate(${dx}px, ${dy}px)`}, {transform: 'none'}], {duration: 380, easing: 'cubic-bezier(.2,.8,.2,1)'});
            if (el.classList.contains('card') && changedIds.has(el.dataset.id)) el.animate([{boxShadow: '0 0 0 2px var(--s1)'}, {boxShadow: '0 0 0 2px transparent'}], {duration: 1400, easing: 'ease-out'});
          } else el.animate([{opacity: 0, transform: 'scale(.97)'}, {opacity: 1, transform: 'none'}], {duration: 260, easing: 'ease-out'});
        }
        if (same) for (const b of $('view').querySelectorAll('.prog')) {
          const was = widths.get(b.closest('[data-id]').dataset.id);
          if (was != null && was !== b.dataset.p) b.querySelector('i').animate([{width: was + '%'}, {width: b.dataset.p + '%'}], {duration: 450, easing: 'ease-out'});
        }
      }
    }
    lastView = ui.view;
  };
  const save = () => { try { localStorage.setItem('board', JSON.stringify({view: ui.view, batch: ui.batch, prio: ui.prio, find: ui.find, hours: ui.hours, sort: ui.sort, collapsed: ui.collapsed, opened: ui.opened})); } catch {} draw(); };
  const setLive = (cls, text) => { $('live').className = cls; $('live').textContent = text; };
  const accept = next => { if (!next || !next.tasks) return; S = next; ok = Date.now(); setLive('', `● 实时，${new Date().toLocaleTimeString('zh-CN')} 已更新`); draw(); };
  const load = async () => {
    try {
      const r = await fetch('/api/state', {headers: tag ? {'If-None-Match': tag} : {}, cache: 'no-store'});
      if (r.status === 200) { tag = r.headers.get('ETag') || ''; accept(await r.json()); } else if (r.status !== 304) throw new Error(r.status);
    } catch { setLive('off', ok ? `连不上服务，显示的是 ${new Date(ok).toLocaleTimeString('zh-CN')} 的内容` : '连不上服务'); }
  };
  $('tabs').onclick = e => { const v = e.target.dataset.view; if (v) { ui.view = v; history.replaceState(null, '', '#' + v); save(); } };
  $('batch').onchange = e => { ui.batch = e.target.value; save(); }; $('prio').onchange = e => { ui.prio = e.target.value; save(); };
  $('range').onchange = e => { ui.hours = +e.target.value; save(); }; $('find').oninput = e => { ui.find = e.target.value; save(); };
  $('view').onclick = e => {
    const o = e.target.closest('[data-sort]'); if (o) { ui.sort = o.dataset.sort; return save(); }
    const tg = e.target.closest('[data-toggle]'); if (tg) { const id = tg.dataset.toggle; ui.collapsed = ui.collapsed || []; ui.opened = ui.opened || []; const i = ui.collapsed.indexOf(id), j = ui.opened.indexOf(id); if (id.startsWith('batch:') || id === 'backlog') { if (i >= 0) { ui.collapsed.splice(i, 1); if (j < 0) ui.opened.push(id); } else if (j >= 0) { ui.opened.splice(j, 1); if (i < 0) ui.collapsed.push(id); } else { if (i < 0) ui.collapsed.push(id); } return save(); } if (i < 0) ui.collapsed.push(id); else ui.collapsed.splice(i, 1); return save(); }
    const b = e.target.closest('[data-batch]'); if (b) { ui.batch = b.dataset.batch; ui.view = S.tasks.some(t => t.batch === ui.batch && !closed(t)) ? 'table' : 'done'; history.replaceState(null, '', '#' + ui.view); return save(); }
    const v = e.target.closest('[data-view]'); if (v) { ui.view = v.dataset.view; history.replaceState(null, '', '#' + ui.view); return save(); }
    const m = e.target.closest('[data-more]'); if (m) { ui.all[m.dataset.more] = !ui.all[m.dataset.more]; return draw(); }
    const c = e.target.closest('[data-id]'), t = c && [...S.tasks, ...S.archive].find(t => t.id === c.dataset.id); if (t) { $('detail').innerHTML = detail(t); $('detail').showModal(); }
  };
  $('detail').onclick = e => { if (e.target === $('detail') || e.target.closest('[data-close]')) $('detail').close(); };
  document.onpointermove = e => { const t = e.target.closest?.('[data-tip]'), b = $('tip'); b.hidden = !t; if (!t) return; b.textContent = t.dataset.tip; b.style.left = Math.max(8, Math.min(e.clientX + 14, innerWidth - b.offsetWidth - 8)) + 'px'; b.style.top = Math.max(8, Math.min(e.clientY + 14, innerHeight - b.offsetHeight - 8)) + 'px'; };
  addEventListener('resize', draw);
  // The server pushes the whole state over a WebSocket after each change; the time line moves on by itself.
  let ws = null, retry = 0, again = null;
  const schedule = () => { clearTimeout(again); again = setTimeout(connect, Math.min(10000, 1000 * 2 ** Math.min(retry++, 4))); };
  const connect = () => {
    if (typeof WebSocket === 'undefined') { load(); setInterval(load, 5000); return; }
    setLive('', '连接中…');
    try { ws = new WebSocket((location.protocol === 'https:' ? 'wss://' : 'ws://') + location.host + '/api/ws'); } catch { ws = null; return schedule(); }
    ws.onopen = () => { retry = 0; };
    ws.onmessage = ev => { try { accept(JSON.parse(ev.data)); } catch {} };
    ws.onclose = () => { ws = null; setLive('off', ok ? `连接断开，正在重连…（显示的是 ${new Date(ok).toLocaleTimeString('zh-CN')} 的内容）` : '连不上服务，正在重连…'); schedule(); };
    ws.onerror = () => { try { ws && ws.close(); } catch {} };
  };
  connect();
  setInterval(draw, 60000);
}
