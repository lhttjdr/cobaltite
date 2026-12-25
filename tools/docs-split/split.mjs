#!/usr/bin/env node
// Splits the big docs by heading and moves the docs into chapter folders, in English, Chinese and
// Japanese alike, and rewrites every link and path which cites them. The plan is map.json; the
// design and the use are in README.md. Node 18 or later, no packages, no network.
//
//   node tools/docs-split/split.mjs [--root DIR]            plan and report, write nothing
//   node tools/docs-split/split.mjs [--root DIR] --write    do it
//   node tools/docs-split/split.mjs [--root DIR] --check    only check the links and anchors
//
// Options: --map FILE (default: map.json next to this script), --report FILE (the full report as
// JSON), --quiet. Exit status: 0 done (or nothing to do), 1 refused (nothing written), 2 the check
// found links which the run broke.

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const args = process.argv.slice(2);
const opt = (name, dflt) => {
  const i = args.indexOf(name);
  return i >= 0 ? args[i + 1] : dflt;
};
const flag = (name) => args.includes(name);
const ROOT = path.resolve(opt('--root', path.join(here, '..', '..')));
const MAP = JSON.parse(fs.readFileSync(opt('--map', path.join(here, 'map.json')), 'utf8'));
const WRITE = flag('--write');
const CHECK_ONLY = flag('--check');
const QUIET = flag('--quiet');
const LANGS = Object.keys(MAP.languages);

const posix = path.posix;
const log = (...a) => { if (!QUIET) console.log(...a); };

class Refused extends Error {}
const refuse = (msg) => { throw new Refused(msg); };

// ---------------------------------------------------------------- files

/** A text file as lines, with its line ending, BOM and final newline kept. */
function readText(rel) {
  const abs = path.join(ROOT, rel);
  const buf = fs.readFileSync(abs);
  if (buf.subarray(0, 8000).includes(0)) return null;
  let text;
  try {
    text = new TextDecoder('utf-8', { fatal: true }).decode(buf);
  } catch {
    return null;
  }
  const bom = text.startsWith('\uFEFF');
  if (bom) text = text.slice(1);
  const eol = text.includes('\r\n') ? '\r\n' : '\n';
  const lines = text.split(/\r?\n/);
  const finalNewline = lines.length > 1 && lines[lines.length - 1] === '';
  if (finalNewline) lines.pop();
  return { bom, eol, lines, finalNewline };
}

function joinText(f) {
  return (f.bom ? '\uFEFF' : '') + f.lines.join(f.eol) + (f.finalNewline ? f.eol : '');
}

const exists = (rel) => fs.existsSync(path.join(ROOT, rel));

/** Every file of the repository but the skipped folders, as repository paths with `/`. */
function allFiles() {
  // This tool's own folder is never rewritten or checked: its plan and lock name the old paths.
  const skip = new Set([...MAP.skipDirs, posix.dirname(MAP.lockFile)]);
  const out = [];
  const walk = (rel) => {
    for (const e of fs.readdirSync(path.join(ROOT, rel), { withFileTypes: true })) {
      const r = rel ? `${rel}/${e.name}` : e.name;
      if (e.isDirectory()) {
        if (!skip.has(r) && !skip.has(e.name)) walk(r);
      } else if (e.isFile()) out.push(r);
    }
  };
  walk('');
  return out.sort();
}

// ---------------------------------------------------------------- Markdown

const FENCE = /^ {0,3}(```|~~~)/;
const HEADING = /^(#{1,6})[ \t]+(.*?)[ \t#]*$/;
const ANCHOR_LINE = /^\s*<a\s+(?:id|name)="[^"]+"\s*>\s*<\/a>\s*$/;
const EXPLICIT_ID = /<a\s+(?:[^>]*\s)?(?:id|name)="([^"]+)"/g;

/** The headings outside fenced code: { line, level, text }. */
function headingsOf(lines) {
  const out = [];
  let fence = null;
  lines.forEach((l, i) => {
    const f = FENCE.exec(l);
    if (f) {
      if (!fence) fence = f[1];
      else if (f[1] === fence) fence = null;
      return;
    }
    if (fence) return;
    const m = HEADING.exec(l);
    if (m) out.push({ line: i, level: m[1].length, text: m[2] });
  });
  return out;
}

/** The anchor GitHub gives a heading (github-slugger, before the numbering of repeats). */
function slugify(text) {
  let t = text
    .replace(/!?\[([^\]]*)\]\([^)]*\)/g, '$1')
    .replace(/<[^>]+>/g, '')
    .replace(/\\(.)/g, '$1')
    .replace(/`/g, '');
  t = t.toLowerCase().replace(/[^\p{L}\p{M}\p{N}\p{Pc} -]/gu, '');
  return t.replace(/ /g, '-');
}

class Slugger {
  constructor() { this.seen = new Map(); }
  slug(text) {
    const base = slugify(text);
    let s = base;
    while (this.seen.has(s)) {
      const n = this.seen.get(base) + 1;
      this.seen.set(base, n);
      s = `${base}-${n}`;
    }
    this.seen.set(s, 0);
    return s;
  }
}

/** The anchors of a Markdown text: heading slugs and explicit ids. */
function anchorsOf(lines) {
  const set = new Set();
  const sl = new Slugger();
  for (const h of headingsOf(lines)) set.add(sl.slug(h.text));
  for (const l of lines) for (const m of l.matchAll(EXPLICIT_ID)) set.add(m[1]);
  return set;
}

const plain = (t) => t.replace(/\\(.)/g, '$1').trim();

// ---------------------------------------------------------------- the plan

const langRoot = (lang) => MAP.languages[lang];
/** A path of the plan (relative to the root of a language) as a repository path. */
const inLang = (lang, p) => langRoot(lang) + p;

/**
 * Splits one document. `claims` maps heading index to part (an object of `parts`). Returns
 * { outputs: Map<newPath, {lines, origins}>, anchorMap: Map<oldAnchor, [newPath, newAnchor]>,
 *   unclaimed: [heading texts left in the index below level 1] }.
 */
function splitDoc({ oldPath, doc, heads, claimOf, indexPath, parts, lang, titleOf, headerFor }) {
  if (!heads.length || heads[0].level !== 1) refuse(`${oldPath}: the first heading is not of level 1`);
  if (heads.slice(1).some((h) => h.level === 1)) refuse(`${oldPath}: more than one heading of level 1`);
  const n = heads.length;
  // Own lines of each heading: from it to the next heading; anchor lines which end a section
  // belong to the heading after them.
  const start = heads.map((h) => h.line);
  for (let i = 1; i < n; i++) {
    let s = start[i];
    let j = s - 1;
    let moved = s;
    while (j > start[i - 1] && (doc.lines[j].trim() === '' || ANCHOR_LINE.test(doc.lines[j]))) {
      if (ANCHOR_LINE.test(doc.lines[j])) moved = j;
      j--;
    }
    start[i] = moved;
  }
  const end = (i) => (i + 1 < n ? start[i + 1] : doc.lines.length);
  const parent = heads.map((h, i) => {
    for (let j = i - 1; j >= 0; j--) if (heads[j].level < h.level) return j;
    return -1;
  });
  const owner = new Array(n);
  owner[0] = indexPath;
  for (let i = 1; i < n; i++) owner[i] = claimOf.has(i) ? claimOf.get(i).to : owner[parent[i]];
  const partOf = new Map(parts.map((p) => [p.to, p]));
  // Top claims of each part, and the level shift of each heading.
  const tops = new Map();
  for (let i = 1; i < n; i++) {
    if (owner[i] === owner[parent[i]]) continue;
    if (!tops.has(owner[i])) tops.set(owner[i], []);
    tops.get(owner[i]).push(i);
  }
  const single = (p) => !partOf.get(p).title && tops.get(p).length === 1;
  const delta = new Array(n).fill(0);
  for (let i = 1; i < n; i++) {
    if (owner[i] === indexPath) continue;
    if (owner[i] !== owner[parent[i]]) delta[i] = heads[i].level - (single(owner[i]) ? 1 : 2);
    else delta[i] = delta[parent[i]];
  }
  const outputs = new Map();
  const out = (p) => {
    if (!outputs.has(p)) outputs.set(p, { lines: [], origins: [] });
    return outputs.get(p);
  };
  const push = (p, line, origin) => { const o = out(p); o.lines.push(line); o.origins.push(origin); };
  // Index: what is before the first heading, then the title.
  out(indexPath);
  for (const p of parts) if (tops.has(p.to)) out(p.to);
  for (let l = 0; l < start[0]; l++) push(indexPath, doc.lines[l], l);
  const stubbed = new Set();
  for (let i = 0; i < n; i++) {
    const o = owner[i];
    if (i > 0 && o !== owner[parent[i]]) {
      const part = partOf.get(o);
      const host = owner[parent[i]];
      if (part.stub !== 'part' || !stubbed.has(o)) {
        stubbed.add(o);
        const text = part.stub === 'part' ? titleOf(part) : heads[i].text;
        const anchor = part.stub === 'part' || single(o) ? '' : `#{{slug:${o}:${i}}}`;
        push(host, `- [${text}](${relLink(host, o)}${anchor})`, 'stub');
      }
    }
    const firstOfPart = i > 0 && o !== indexPath && tops.get(o)[0] === i;
    if (firstOfPart && !single(o)) {
      push(o, `# ${titleOf(partOf.get(o))}`, 'gen');
      for (const h of headerFor(o)) push(o, h, 'gen');
    }
    for (let l = start[i]; l < end(i); l++) {
      let line = doc.lines[l];
      if (l === heads[i].line && delta[i]) line = '#'.repeat(heads[i].level - delta[i]) + line.slice(heads[i].level);
      push(o, line, l);
      if (firstOfPart && single(o) && l === heads[i].line) for (const h of headerFor(o)) push(o, h, 'gen');
    }
  }
  // Blank lines around runs of stubs, and no doubled blank lines where sections left.
  for (const [p, o] of outputs) tidy(o);
  // Anchors: old ones from the old document, new ones from the outputs.
  const anchorMap = new Map();
  const oldSl = new Slugger();
  const newSl = new Map();
  const newSlugOfLine = new Map();
  for (const [p, o] of outputs) {
    const sl = new Slugger();
    newSl.set(p, sl);
    for (const h of headingsOf(o.lines)) newSlugOfLine.set(`${p}:${o.origins[h.line]}`, sl.slug(h.text));
  }
  heads.forEach((h, i) => {
    const old = oldSl.slug(h.text);
    const ns = newSlugOfLine.get(`${owner[i]}:${h.line}`);
    if (!anchorMap.has(old)) anchorMap.set(old, [owner[i], ns]);
  });
  for (let i = 0; i < n; i++) {
    for (let l = start[i]; l < end(i); l++) for (const m of doc.lines[l].matchAll(EXPLICIT_ID)) anchorMap.set(m[1], [owner[i], m[1]]);
  }
  for (let l = 0; l < start[0]; l++) for (const m of doc.lines[l].matchAll(EXPLICIT_ID)) anchorMap.set(m[1], [indexPath, m[1]]);
  // Stub anchors of parts with more than one top claim.
  for (const [p, o] of outputs) {
    o.lines = o.lines.map((line) => line.replace(/\{\{slug:([^:]+):(\d+)\}\}/g, (_, q, i) => newSlugOfLine.get(`${q}:${heads[+i].line}`)));
  }
  const unclaimed = heads.filter((h, i) => i > 0 && owner[i] === indexPath && owner[parent[i]] === indexPath && h.level === 2).map((h) => h.text);
  return { outputs, anchorMap, unclaimed, lang };
}

function tidy(o) {
  const lines = [];
  const origins = [];
  for (let k = 0; k < o.lines.length; k++) {
    const isStub = o.origins[k] === 'stub';
    const prevStub = origins.length && origins[origins.length - 1] === 'stub';
    if (isStub && !prevStub && lines.length && lines[lines.length - 1].trim() !== '') { lines.push(''); origins.push('gen'); }
    if (!isStub && prevStub && o.lines[k].trim() !== '') { lines.push(''); origins.push('gen'); }
    const prev = origins[origins.length - 1];
    const cur = o.origins[k];
    const junction = typeof prev !== 'number' || typeof cur !== 'number' || cur !== prev + 1;
    if (o.lines[k].trim() === '' && lines.length && lines[lines.length - 1].trim() === '' && junction) continue;
    lines.push(o.lines[k]);
    origins.push(o.origins[k]);
  }
  while (lines.length && lines[lines.length - 1].trim() === '') { lines.pop(); origins.pop(); }
  o.lines = lines;
  o.origins = origins;
}

/** A relative link from one repository file to another. */
function relLink(fromFile, toFile) {
  const r = posix.relative(posix.dirname(fromFile), toFile);
  return r === '' ? posix.basename(toFile) : r;
}

/** The header of a part, in its language: language line, translation notice, related line. */
function partHeader(lang, partPath, indexPath, indexTitle, others) {
  const names = { en: 'English', zh: '简体中文', ja: '日本語' };
  const langLine = LANGS.map((l) => (l === lang ? names[l] : `[${names[l]}](${relLink(partPath, others[l])})`)).join(' · ');
  const toc = (l) => inLang(l, 'README.md');
  const lines = ['', langLine, ''];
  if (lang === 'zh') lines.push(`本文是英文版 [\`${others.en}\`](${relLink(partPath, others.en)}) 的翻译，以英文版为准。`, '');
  if (lang === 'ja') lines.push(`この文書は英語版 [\`${others.en}\`](${relLink(partPath, others.en)}) の翻訳です。正式なのは英語版です。`, '');
  const idx = `[${indexTitle}](${relLink(partPath, indexPath)})`;
  if (lang === 'en') lines.push(`Part of ${idx}. Related: [all docs](${relLink(partPath, toc('en'))})`);
  if (lang === 'zh') lines.push(`属于 ${idx}。相关：[文档目录](${relLink(partPath, toc('zh'))}#文档目录)`);
  if (lang === 'ja') lines.push(`${idx} の一部です。関連：[文書の目次](${relLink(partPath, toc('ja'))}#文書の目次)`);
  lines.push('');
  return lines;
}

/** The explicit id written just above each heading (`<a id="…"></a>`), or null. */
function idsAbove(doc, heads) {
  return heads.map((h) => {
    for (let j = h.line - 1; j >= 0 && j >= h.line - 4; j--) {
      const m = /<a\s+(?:id|name)="([^"]+)"/.exec(doc.lines[j]);
      if (m) return m[1];
      if (doc.lines[j].trim() !== '') return null;
    }
    return null;
  });
}

/**
 * Pairs the headings of a translation with the English ones: first by the explicit id above them,
 * which is the same in every language; then the rest in order, between the same paired headings.
 * Refuses if the two do not have the same headings, or the pairs do not nest alike. Returns, for
 * each English heading, the index of its partner.
 */
function alignHeads(enDoc, en, xDoc, x, enPath, xPath) {
  const enId = idsAbove(enDoc, en);
  const xId = idsAbove(xDoc, x);
  const count = (ids) => ids.reduce((m, id) => (id ? m.set(id, (m.get(id) ?? 0) + 1) : m), new Map());
  const ce = count(enId);
  const cx = count(xId);
  const shared = (id) => id && ce.get(id) === 1 && cx.get(id) === 1;
  const pair = new Array(en.length).fill(-1);
  const taken = new Array(x.length).fill(false);
  pair[0] = 0;
  taken[0] = true;
  const xById = new Map(xId.map((id, j) => [id, j]));
  enId.forEach((id, i) => {
    if (i > 0 && shared(id)) { pair[i] = xById.get(id); taken[pair[i]] = true; }
  });
  // The rest, grouped by the last paired heading before them.
  const back = new Map(pair.map((j, i) => [j, i]));
  const groups = new Map();
  const add = (key, side, k) => {
    if (!groups.has(key)) groups.set(key, { en: [], x: [] });
    groups.get(key)[side].push(k);
  };
  let key = 0;
  en.forEach((_, i) => { if (pair[i] >= 0) key = i; else add(key, 'en', i); });
  key = 0;
  x.forEach((_, j) => { if (taken[j]) key = back.get(j); else add(key, 'x', j); });
  const show = (h) => `"${h.text}" (level ${h.level}, line ${h.line + 1})`;
  for (const [k, g] of groups) {
    const ok = g.en.length === g.x.length && g.en.every((i, n) => en[i].level === x[g.x[n]].level);
    if (!ok) {
      refuse(`${xPath} does not have the headings of ${enPath} after ${show(en[k])}: ${g.en.length} there in English (${g.en.map((i) => show(en[i])).join(', ') || 'none'}), ${g.x.length} in the translation (${g.x.map((j) => show(x[j])).join(', ') || 'none'}). Make the translation follow the English, or give both the same <a id> above the heading.`);
    }
    g.en.forEach((i, n) => { pair[i] = g.x[n]; });
  }
  // The pairs nest alike.
  const parentOf = (hs, i) => { for (let j = i - 1; j >= 0; j--) if (hs[j].level < hs[i].level) return j; return -1; };
  for (let i = 1; i < en.length; i++) {
    const pe = parentOf(en, i);
    const px = parentOf(x, pair[i]);
    if (en[i].level !== x[pair[i]].level || pair[pe] !== px) {
      refuse(`${xPath}: ${show(x[pair[i]])} stands for ${show(en[i])} of ${enPath}, but they are not under the same heading or not of the same level`);
    }
  }
  return pair;
}

/** Resolves a claim to heading indexes of the English (or the single-language) document. */
function resolveClaim(claim, heads, where) {
  if (typeof claim === 'object') {
    const re = new RegExp(claim.match);
    return heads.map((h, i) => i).filter((i) => i > 0 && (!claim.level || heads[i].level === claim.level) && re.test(heads[i].text));
  }
  const segs = claim.split(' > ').map(plain);
  const hits = heads.map((h, i) => i).filter((i) => {
    if (plain(heads[i].text) !== segs[segs.length - 1]) return false;
    let j = i;
    for (let s = segs.length - 2; s >= 0; s--) {
      let p = j;
      do p--; while (p >= 0 && heads[p].level >= heads[j].level);
      while (p >= 0 && plain(heads[p].text) !== segs[s]) {
        const lvl = heads[p].level;
        do p--; while (p >= 0 && heads[p].level >= lvl);
      }
      if (p < 0) return false;
      j = p;
    }
    return true;
  });
  if (hits.length === 0) refuse(`${where}: no heading "${claim}" (renamed? change map.json)`);
  if (hits.length > 1) refuse(`${where}: "${claim}" names ${hits.length} headings; write it as "Parent > ${claim}"`);
  return hits;
}

/** Builds the whole plan, or finds it done. */
function buildPlan(files) {
  const plan = {
    writes: new Map(), // newPath -> {lines, origins, eol, bom, finalNewline, oldPath}
    deletes: new Set(),
    fileMap: new Map(), // old repository path -> new (moves; split docs -> index)
    folderMap: [], // [oldPrefix/, newPrefix/]
    anchorMaps: new Map(), // old split path -> Map(anchor -> [newPath, newAnchor])
    splitLang: new Map(), // old split path -> language
    sizes: [],
    unclaimed: [],
    done: [],
    todo: [],
  };
  const state = (from, tos) => {
    const src = exists(from);
    const dst = tos.filter(exists);
    if (src && dst.length && !(tos.length === 1 && tos[0] === from)) {
      // A part may share the old path (the table of contents of a README): that one is fine.
      const others = dst.filter((t) => t !== from);
      if (others.length) refuse(`${from} and ${others.join(', ')} are both there: the split was done and the old file came back (a merge?). Port its changes by hand, then delete it.`);
    }
    return src ? 'todo' : 'done';
  };
  // Moves.
  for (const m of MAP.moves) {
    for (const lang of LANGS) {
      const from = inLang(lang, m.from);
      const to = inLang(lang, m.to);
      if (m.from.endsWith('/')) {
        plan.folderMap.push([from, to]);
        const st = exists(from) ? 'todo' : 'done';
        if (st === 'todo' && exists(to)) refuse(`${from} and ${to} are both there`);
        if (st === 'todo') {
          for (const f of files.filter((f) => f.startsWith(from))) {
            plan.fileMap.set(f, to + f.slice(from.length));
            queueMove(plan, f, to + f.slice(from.length));
          }
        }
        (st === 'todo' ? plan.todo : plan.done).push(from);
        continue;
      }
      plan.fileMap.set(from, to);
      const st = state(from, [to]);
      (st === 'todo' ? plan.todo : plan.done).push(from);
      if (st === 'todo') queueMove(plan, from, to);
    }
  }
  for (const a of MAP.assets) {
    if (a.from.endsWith('/')) plan.folderMap.push([a.from, a.to]);
    else plan.fileMap.set(a.from, a.to);
    const st = state(a.from, [a.to]);
    (st === 'todo' ? plan.todo : plan.done).push(a.from);
    if (st === 'todo') queueMove(plan, a.from, a.to, true);
  }
  // Splits: English drives; Chinese and Japanese follow heading by heading.
  for (const s of MAP.splits) {
    const paths = Object.fromEntries(LANGS.map((l) => [l, inLang(l, s.from)]));
    const sts = LANGS.map((l) => state(paths[l], [inLang(l, s.index), ...s.parts.map((p) => inLang(l, p.to))]));
    if (new Set(sts).size > 1) refuse(`${s.from}: split in some languages and not in others (${sts.join(', ')})`);
    for (const l of LANGS) plan.fileMap.set(paths[l], inLang(l, s.index));
    if (sts[0] === 'done') { plan.done.push(s.from); continue; }
    plan.todo.push(s.from);
    const docs = Object.fromEntries(LANGS.map((l) => [l, readText(paths[l])]));
    const heads = Object.fromEntries(LANGS.map((l) => [l, headingsOf(docs[l].lines)]));
    // For each language, the heading which stands for each English one.
    const partner = Object.fromEntries(LANGS.map((l) => [l, l === 'en' ? heads.en.map((_, i) => i) : alignHeads(docs.en, heads.en, docs[l], heads[l], paths.en, paths[l])]));
    const claimIdx = new Map();
    const patternClaimed = new Set();
    for (const p of s.parts) {
      for (const c of p.claims) {
        const hits = resolveClaim(c, heads.en, `${paths.en}, part ${p.to}`);
        if (typeof c === 'object' && hits.length === 0) log(`note: ${p.to}: the pattern ${c.match} matches no heading`);
        // A heading named by its text is claimed once; a pattern takes only what no part took before
        // it (the parts are tried in their order in map.json), and gives way to a heading named by text.
        const byPattern = typeof c === 'object';
        for (const i of hits) {
          const had = claimIdx.get(i);
          if (had && had !== p) {
            if (byPattern) continue;
            if (!patternClaimed.has(i)) refuse(`${paths.en}: "${heads.en[i].text}" is claimed by ${had.to} and ${p.to}`);
          }
          claimIdx.set(i, p);
          if (byPattern) patternClaimed.add(i);
          else patternClaimed.delete(i);
        }
      }
    }
    for (const l of LANGS) {
      const indexPath = inLang(l, s.index);
      const lparts = s.parts.map((p) => ({ ...p, to: inLang(l, p.to) }));
      const byOrig = new Map(s.parts.map((p, k) => [p, lparts[k]]));
      const claimOf = new Map([...claimIdx].map(([i, p]) => [partner[l][i], byOrig.get(p)]));
      const indexTitle = heads[l][0].text;
      const r = splitDoc({
        oldPath: paths[l],
        doc: docs[l],
        heads: heads[l],
        claimOf,
        indexPath,
        parts: lparts,
        lang: l,
        titleOf: (p) => p.title?.[l],
        headerFor: (partPath) => {
          const rel = partPath.slice(langRoot(l).length);
          const others = Object.fromEntries(LANGS.map((x) => [x, inLang(x, rel)]));
          return partHeader(l, partPath, indexPath, indexTitle, others);
        },
      });
      registerSplit(plan, paths[l], docs[l], r, l);
    }
  }
  // The README translations: the table of contents stays, the translation moves to the root.
  for (const r of MAP.readmes ?? []) {
    const st = exists(r.index) ? 'done' : 'todo';
    if (st === 'done') { plan.done.push(r.from); continue; }
    plan.fileMap.set(r.from, r.index);
    plan.todo.push(r.from);
    const doc = readText(r.from);
    const heads = headingsOf(doc.lines);
    const hit = resolveClaim(r.tocHeading, heads, r.from);
    const part = { to: r.toc, claims: [r.tocHeading] };
    const others = Object.fromEntries(LANGS.map((x) => [x, r.toc.replace(langRoot(r.lang), langRoot(x))]));
    const res = splitDoc({
      oldPath: r.from,
      doc,
      heads,
      claimOf: new Map(hit.map((i) => [i, part])),
      indexPath: r.index,
      parts: [part],
      lang: r.lang,
      titleOf: () => undefined,
      headerFor: (p) => {
        const names = { en: 'English', zh: '简体中文', ja: '日本語' };
        return ['', LANGS.map((l) => (l === r.lang ? names[l] : `[${names[l]}](${relLink(p, others[l])})`)).join(' · '), ''];
      },
    });
    registerSplit(plan, r.from, doc, res, r.lang);
  }
  return plan;
}

function queueMove(plan, from, to, binary = false) {
  plan.deletes.add(from);
  const t = binary ? null : readText(from);
  if (!t) {
    plan.writes.set(to, { copyFrom: from });
    return;
  }
  plan.writes.set(to, { ...t, origins: t.lines.map((_, i) => i), oldPath: from });
}

function registerSplit(plan, oldPath, doc, r, lang) {
  plan.deletes.add(oldPath);
  plan.anchorMaps.set(oldPath, r.anchorMap);
  plan.splitLang.set(oldPath, lang);
  for (const [p, o] of r.outputs) {
    plan.writes.set(p, { lines: o.lines, origins: o.origins, eol: doc.eol, bom: doc.bom, finalNewline: true, oldPath });
    plan.sizes.push([p, o.lines.length]);
  }
  if (lang === 'en') for (const u of r.unclaimed) plan.unclaimed.push(`${oldPath}: ${u}`);
}

// ---------------------------------------------------------------- the lock: the maps of a done split

const LOCK = path.join(ROOT, MAP.lockFile);

function saveLock(plan, old) {
  const lock = old ?? { fileMap: {}, folderMap: [], anchorMaps: {}, splitLang: {} };
  for (const [a, b] of plan.fileMap) lock.fileMap[a] = b;
  for (const f of plan.folderMap) if (!lock.folderMap.some((g) => g[0] === f[0])) lock.folderMap.push(f);
  for (const [p, m] of plan.anchorMaps) lock.anchorMaps[p] = Object.fromEntries(m);
  for (const [p, l] of plan.splitLang) lock.splitLang[p] = l;
  return lock;
}

function loadLock() {
  if (!fs.existsSync(LOCK)) return null;
  return JSON.parse(fs.readFileSync(LOCK, 'utf8'));
}

/** Adds the maps of an earlier run to the plan, so that a later run rewrites what still cites old paths. */
function mergeLock(plan, lock) {
  if (!lock) return;
  // A path which is there again is a live file (the table of contents which kept the path of a README), not an old one.
  const live = (p) => exists(p);
  for (const [a, b] of Object.entries(lock.fileMap)) if (!plan.fileMap.has(a) && !live(a)) plan.fileMap.set(a, b);
  for (const f of lock.folderMap) if (!plan.folderMap.some((g) => g[0] === f[0])) plan.folderMap.push(f);
  for (const [p, m] of Object.entries(lock.anchorMaps)) if (!plan.anchorMaps.has(p) && !live(p)) plan.anchorMaps.set(p, new Map(Object.entries(m)));
  for (const [p, l] of Object.entries(lock.splitLang)) if (!plan.splitLang.has(p) && !live(p)) plan.splitLang.set(p, l);
}

// ---------------------------------------------------------------- rewriting

const stats = { links: 0, mentions: 0, unresolved: [], bare: [], bareToIndex: [], cobolKept: [], patched: [] };
const COBOL = /\.(cbl|cob|cpy|pco|pcob|ccp|sqb)$/i;

/** Where an old repository path (and anchor) is now: [path, anchor] or null if it did not move. */
function mapTarget(plan, oldTarget, anchor, where) {
  const trail = oldTarget.endsWith('/');
  const t = oldTarget;
  if (plan.anchorMaps.has(t)) {
    const idx = plan.fileMap.get(t);
    if (!anchor) return [idx, anchor];
    const am = plan.anchorMaps.get(t);
    let dec = anchor;
    try { dec = decodeURIComponent(anchor); } catch { /* keep */ }
    const hit = am instanceof Map ? (am.get(dec) ?? am.get(dec.toLowerCase())) : null;
    if (hit) return [hit[0], hit[1]];
    stats.unresolved.push(`${where}: ${t}#${anchor} (no such anchor; pointed at ${idx})`);
    return [idx, anchor];
  }
  if (plan.fileMap.has(t)) return [plan.fileMap.get(t), anchor];
  for (const [a, b] of plan.folderMap) {
    if (t === a || t + '/' === a) return [trail ? b : b.slice(0, -1), anchor];
    if (t.startsWith(a)) return [b + t.slice(a.length), anchor];
  }
  return null;
}

/** Rewrites the URL of a Markdown link written in `oldBase`, now in `newBase`. */
function rewriteUrl(plan, url, oldBase, newBase, where) {
  if (/^[a-zA-Z][a-zA-Z0-9+.-]*:/.test(url) || url.startsWith('/') || url.startsWith('<')) return url;
  const hashAt = url.indexOf('#');
  const p = hashAt >= 0 ? url.slice(0, hashAt) : url;
  const anchor = hashAt >= 0 ? url.slice(hashAt + 1) : '';
  if (p.includes('?')) return url;
  let decoded = p;
  try { decoded = decodeURIComponent(p); } catch { /* keep */ }
  const oldTarget = p === '' ? oldBase : posix.normalize(posix.join(posix.dirname(oldBase), decoded));
  if (oldTarget.startsWith('..')) return url;
  const mapped = mapTarget(plan, oldTarget, anchor, where);
  const [newTarget, newAnchor] = mapped ?? [oldTarget, anchor];
  if (!mapped && oldBase === newBase) return url;
  if (p === '' && newTarget === newBase) return url === `#${newAnchor}` ? url : `#${newAnchor}`;
  let rel = posix.relative(posix.dirname(newBase), newTarget.replace(/\/$/, ''));
  if (rel === '') rel = '.';
  if (newTarget.endsWith('/') && rel !== '.') rel += '/';
  if (newTarget === newBase && p !== '') rel = posix.basename(newBase);
  const out = rel + (hashAt >= 0 || newAnchor ? `#${newAnchor}` : '');
  if (out !== url) stats.links++;
  return out;
}

// Mentions in text: docs/<path>[#anchor], maybe after ../; and a bare name of a split document with a
// locator (#anchor, ", anchor", ", "Heading"", ", Note N", or "Heading" in NAME.md).
const PATH_MENTION = /(?<![\w./-])((?:\.\.\/)*)(docs\/[A-Za-z0-9_./-]*[A-Za-z0-9_/-])(?:#([^\s)\]`"'<>,;|]*[^\s)\]`"'<>,;|.:]))?/g;

function splitNames(plan) {
  const names = new Map(); // bare name -> old English path
  for (const [p, l] of plan.splitLang) if (l === 'en' && p.startsWith(langRoot('en')) && !LANGS.some((x) => x !== 'en' && p.startsWith(langRoot(x)))) names.set(posix.basename(p), p);
  const esc = (n) => n.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  names.re = new RegExp(`(?<![\\w./-])(${[...names.keys()].map(esc).join('|')})(?:#([A-Za-z0-9_-]+))?(?![\\w/-])`, 'g');
  return names;
}

/**
 * A mention of a split document without a section, in a file which map.json's `hints` name: the
 * part which such files mean (the PL/SQL crate means the PL/SQL records of evidence.md).
 */
function hinted(plan, oldDoc, where) {
  if (!plan.anchorMaps.has(oldDoc)) return null;
  const file = where.replace(/:\d+$/, '');
  for (const h of MAP.hints ?? []) {
    if (!new RegExp(h.files).test(file)) continue;
    for (const l of LANGS) {
      if (oldDoc === inLang(l, h.doc)) return [inLang(l, h.part), ''];
    }
  }
  return null;
}

/** The text after a mention, with the next line if the line ends inside the locator. */
function afterOf(whole, at, cont) {
  const rest = whole.slice(at);
  return /^,?\s*$|^,? \(?["“][^"”]*$|^, [^);"“]*$/.test(rest) ? rest.replace(/\s+$/, '') + cont : rest;
}

function locate(plan, oldDoc, after, before) {
  const am = plan.anchorMaps.get(oldDoc);
  if (!am) return null;
  let m;
  if ((m = /^, ([A-Za-z0-9_-]+)/.exec(after)) && am.has(m[1])) return m[1];
  if ((m = /^,? \(?["“]([^"”]+)["”]/.exec(after))) {
    const s = slugify(m[1]);
    if (am.has(s)) return s;
  }
  if ((m = /^,? [Nn]ote (\d+)/.exec(after)) && am.has(`note-${m[1]}`)) return `note-${m[1]}`;
  // A heading without quotes: ", The encoding of the source)".
  if ((m = /^, ([^);"“”]+?)\s*(?:[);"”]|$)/.exec(after))) {
    const s = slugify(m[1].trim());
    if (am.has(s)) return s;
  }
  if ((m = /["“]([^"”]+)["”] (?:in|of) (?:the )?$/.exec(before))) {
    const s = slugify(m[1]);
    if (am.has(s)) return s;
  }
  return null;
}

/** Rewrites the mentions of moved paths in plain text (code, comments, data, Markdown outside link URLs). */
function rewriteMentions(plan, text, where, names, next = '', follow = '', bareToIndex = false) {
  // A locator may go on in the next line of a comment or string: "(evidence.md,\n///   some-id)".
  const cont = next ? ' ' + next.replace(/^\s*(?:\/\/[\/!]?|#|\*|--|;|")?\s*/, '') : '';
  let out = text.replace(PATH_MENTION, (all, up, p, anchor, offset, whole) => {
    let a = anchor ?? '';
    if (!a && plan.anchorMaps.has(p)) a = locate(plan, p, afterOf(whole, offset + all.length, cont), whole.slice(0, offset)) ?? '';
    const m = (!a && hinted(plan, p, where)) || mapTarget(plan, p, a, where);
    if (!m) return all;
    const keepAnchor = anchor !== undefined ? `#${m[1]}` : '';
    const res = up + m[0].replace(/\/$/, p.endsWith('/') ? '/' : '') + keepAnchor;
    if (res !== all) stats.mentions++;
    return res;
  });
  if (names.size) {
    out = out.replace(names.re, (all, name, anchor, offset, whole) => {
      const oldDoc = names.get(name);
      const a = anchor ?? locate(plan, oldDoc, afterOf(whole, offset + all.length, cont), whole.slice(0, offset));
      if (!a) {
        // Link text ("[evidence.md](…)") is the name of the file: not reported.
        if ((whole.slice(offset + all.length) + follow).startsWith(']')) return all;
        if (bareToIndex) {
          // Outside Markdown a bare name cites the document as a whole: now its index.
          stats.bareToIndex.push(`${where}: ${name}`);
          stats.mentions++;
          return (hinted(plan, oldDoc, where) || mapTarget(plan, oldDoc, '', where))[0];
        }
        stats.bare.push(`${where}: ${name}`);
        return all;
      }
      const m = mapTarget(plan, oldDoc, a, where);
      stats.mentions++;
      return m[0] + (anchor ? `#${m[1]}` : '');
    });
  }
  return out;
}

const LINK = /(\]\()([^)\s]+)((?:\s+"[^"]*")?\))|((?:href|src)=")([^"]+)(")|(^\s*\[[^\]]+\]:\s*)(\S+)/g;

/** Rewrites one Markdown line: link URLs by resolution, the rest as text. */
function rewriteMdLine(plan, line, oldBase, newBase, where, names, inFence) {
  if (inFence) return rewriteMentions(plan, line, where, names);
  let out = '';
  let last = 0;
  for (const m of line.matchAll(LINK)) {
    const [pre, url, post] = m[2] !== undefined ? [m[1], m[2], m[3]] : m[5] !== undefined ? [m[4], m[5], m[6]] : [m[7], m[8], ''];
    out += rewriteMentions(plan, line.slice(last, m.index), where, names, '', line.slice(m.index));
    out += pre + rewriteUrl(plan, url, oldBase, newBase, where) + post;
    last = m.index + m[0].length;
  }
  out += rewriteMentions(plan, line.slice(last), where, names);
  return out;
}

function rewriteMd(plan, f, oldBaseOf, newBase, rel, names) {
  let fence = null;
  f.lines = f.lines.map((line, i) => {
    const fm = FENCE.exec(line);
    const inFence = !!fence;
    if (fm) {
      if (!fence) fence = fm[1];
      else if (fm[1] === fence) fence = null;
    }
    const oldBase = oldBaseOf(i);
    if (oldBase === null) return line; // made by this script, already final
    return rewriteMdLine(plan, line, oldBase, newBase, `${rel}:${i + 1}`, names, inFence || !!fm);
  });
}

// ---------------------------------------------------------------- code which reads docs

/** Code which reads docs paths in ways the text rules cannot follow. Exact replacements. */
function codePatches(plan) {
  const np = (p) => mapTarget(plan, p, '', 'patch')?.[0] ?? p;
  const rel = (p) => np(p).slice('docs/'.length);
  const patches = [];
  // manual_pages: reads docs/*.md, docs/zh/*.md and docs/ja/*.md; now the chapter folders too.
  const compat = rel('docs/compatibility.md');
  const input = rel('docs/input.md');
  const evidenceDir = posix.dirname(rel('docs/evidence.md'));
  const syntaxDir = posix.basename(np('docs/syntax-diagrams/').replace(/\/$/, ''));
  const readmes = (MAP.readmes ?? []).map((r) => r.index);
  patches.push({
    file: 'crates/cobaltite-rules/tests/manual_pages.rs',
    noText: true,
    edits: [
      [
        "//! The pages of the manuals which the docs cite (docs/*.md in English, Chinese and Japanese, but\n//! the search record evidence.md, the open items of todo.md and the generated syntax-diagrams.md)",
        `//! The pages of the manuals which the docs cite (the Markdown files under docs/ in English, Chinese and\n//! Japanese, and the translations of the README, but the search records in docs/${evidenceDir}/, the open items of\n//! todo.md and the generated syntax-diagrams.md with its pages)`,
      ],
      [
        '/// The docs which are not checked: a search record, open items, and pages made from the specs.\nconst NOT_CITING: [&str; 3] = ["evidence.md", "todo.md", "syntax-diagrams.md"];',
        `/// The docs which are not checked: open items, and pages made from the specs.\nconst NOT_CITING: [&str; 2] = ["todo.md", "syntax-diagrams.md"];\n\n/// The folders under docs/ which are not checked: the search records, and the pages made from the specs.\nconst NOT_CITING_FOLDERS: [&str; 2] = ["${evidenceDir}", "${syntaxDir}"];\n\n/// The translations of the README, at the root of the repository.\nconst README_TRANSLATIONS: [&str; ${readmes.length}] = [${readmes.map((r) => `"${r}"`).join(', ')}];`,
      ],
      [
        '/// The docs which cite pages: the Markdown files of docs/, docs/zh and docs/ja, but [`NOT_CITING`].\nfn citing_docs() -> Vec<PathBuf> {\n    let mut out = Vec::new();\n    for folder in ["docs", "docs/zh", "docs/ja"] {\n        for entry in fs::read_dir(root().join(folder)).unwrap().flatten() {\n            let name = entry.file_name().to_string_lossy().into_owned();\n            if name.ends_with(".md") && !NOT_CITING.contains(&name.as_str()) {\n                out.push(entry.path());\n            }\n        }\n    }\n    out.sort();\n    out\n}',
        '/// The docs which cite pages: the Markdown files under docs/ (the chapter folders, docs/zh and docs/ja), but\n/// [`NOT_CITING`] and [`NOT_CITING_FOLDERS`], and [`README_TRANSLATIONS`].\nfn citing_docs() -> Vec<PathBuf> {\n    fn below(folder: &Path, out: &mut Vec<PathBuf>) {\n        for entry in fs::read_dir(folder).unwrap().flatten() {\n            let path = entry.path();\n            let name = entry.file_name().to_string_lossy().into_owned();\n            if path.is_dir() {\n                if !NOT_CITING_FOLDERS.contains(&name.as_str()) {\n                    below(&path, out);\n                }\n            } else if name.ends_with(".md") && !NOT_CITING.contains(&name.as_str()) {\n                out.push(path);\n            }\n        }\n    }\n    let mut out = Vec::new();\n    below(&root().join("docs"), &mut out);\n    out.extend(README_TRANSLATIONS.iter().map(|r| root().join(r)));\n    out.sort();\n    out\n}',
      ],
      [
        'assert!(docs.iter().any(|d| d.ends_with("compatibility.md")) && docs.iter().any(|d| d.ends_with("input.md")), "{docs:?}");',
        `assert!(docs.iter().any(|d| d.ends_with("${compat}")) && docs.iter().any(|d| d.ends_with("${input}")), "{docs:?}");`,
      ],
    ],
  });
  // lint: the tables of lint.md in each language.
  const lint = rel('docs/lint.md');
  patches.push({
    file: 'crates/cobaltite-lint/tests/lint.rs',
    edits: [['for doc in ["lint.md", "zh/lint.md", "ja/lint.md"] {', `for doc in ["${lint}", "zh/${lint}", "ja/${lint}"] {`]],
  });
  // diagrams: the overview generator; its paths are text, its links are Markdown inside Rust.
  const depth = (d) => d.replace(/\/$/, '').split('/').length;
  const up = (l) => '../'.repeat(depth(np(inLang(l, 'syntax-diagrams/'))));
  patches.push({
    file: 'crates/cobaltite-parser/tests/diagrams.rs',
    edits: [['if self == Lang::En { "../../" } else { "../../../" }', `if self == Lang::En { "${up('en')}" } else { "${up('zh')}" }`]],
    embeddedMd: {
      line: /^\s*Lang::(En|Zh|Ja) => "/,
      base: (m) => inLang(m[1].toLowerCase(), 'syntax-diagrams.md'),
    },
  });
  return patches;
}

function applyPatch(text, patch, rel) {
  let t = text;
  for (const [a, b] of patch.edits) {
    const A = a;
    if (t.includes(b) && !t.includes(A)) continue;
    const n = t.split(A).length - 1;
    if (n !== 1) refuse(`${rel}: the code to patch was not found once (found ${n} times); was it changed? Update codePatches in split.mjs.\n  wanted: ${A.split('\n')[0]}`);
    t = t.replace(A, b);
    stats.patched.push(`${rel}: ${A.split('\n')[0].slice(0, 70)}`);
  }
  return t;
}

// ---------------------------------------------------------------- the check

/** Checks every relative link and anchor of the Markdown files, and the docs/ paths in other files. */
function check(view) {
  const broken = [];
  const anchorCache = new Map();
  const anchors = (p) => {
    if (!anchorCache.has(p)) anchorCache.set(p, view.read(p) ? anchorsOf(view.read(p).lines) : new Set());
    return anchorCache.get(p);
  };
  const dirs = new Set();
  for (const f of view.files) {
    const parts = f.split('/');
    for (let i = 1; i < parts.length; i++) dirs.add(parts.slice(0, i).join('/'));
  }
  const skipped = (p) => MAP.skipDirs.some((d) => p === d || p.startsWith(d + '/'));
  const there = (p) => view.has(p) || dirs.has(p.replace(/\/$/, '')) || (skipped(p) && exists(p));
  for (const f of view.files) {
    const isMd = f.endsWith('.md');
    const t = view.read(f);
    if (!t) continue;
    let fence = null;
    t.lines.forEach((line, i) => {
      const fm = FENCE.exec(line);
      if (fm) {
        if (!fence) fence = fm[1];
        else if (fm[1] === fence) fence = null;
        return;
      }
      if (isMd && !fence) {
        for (const m of line.matchAll(LINK)) {
          const url = m[2] ?? m[5] ?? m[8];
          if (/^[a-zA-Z][a-zA-Z0-9+.-]*:/.test(url) || url.startsWith('/') || url.startsWith('<')) continue;
          const h = url.indexOf('#');
          let p = h >= 0 ? url.slice(0, h) : url;
          const a = h >= 0 ? url.slice(h + 1) : '';
          if (p.includes('?') || p.includes('{')) continue;
          try { p = decodeURIComponent(p); } catch { /* keep */ }
          const target = p === '' ? f : posix.normalize(posix.join(posix.dirname(f), p));
          if (target.startsWith('..')) continue;
          if (!there(target)) { broken.push(`${f}:${i + 1}: ${url} (no file)`); continue; }
          if (a && target.endsWith('.md') && view.has(target)) {
            let d = a;
            try { d = decodeURIComponent(a); } catch { /* keep */ }
            if (!anchors(target).has(d) && !anchors(target).has(d.toLowerCase())) broken.push(`${f}:${i + 1}: ${url} (no anchor)`);
          }
        }
      }
      if (!isMd || fence) {
        for (const m of line.matchAll(PATH_MENTION)) {
          const p = m[2];
          if (!/\.(md|svg|tsv)$/.test(p) && !p.endsWith('/')) continue;
          if (!there(p)) { broken.push(`${f}:${i + 1}: ${p} (no file)`); continue; }
          if (m[3] && p.endsWith('.md') && !anchors(p).has(m[3])) broken.push(`${f}:${i + 1}: ${p}#${m[3]} (no anchor)`);
        }
      }
    });
  }
  return broken;
}

/** The repository as it is on disk. */
function diskView(files) {
  const cache = new Map();
  const set = new Set(files);
  return {
    files,
    has: (p) => set.has(p),
    read: (p) => {
      if (!cache.has(p)) cache.set(p, set.has(p) ? readText(p) : null);
      return cache.get(p);
    },
  };
}

// ---------------------------------------------------------------- main

function main() {
  const files = allFiles();
  if (CHECK_ONLY) {
    const broken = check(diskView(files));
    console.log(`check: ${broken.length} broken links or anchors`);
    for (const b of broken) console.log(`  ${b}`);
    finishReport({ broken });
    return broken.length ? 2 : 0;
  }
  const before = check(diskView(files));
  const plan = buildPlan(files);
  const lock = loadLock();
  mergeLock(plan, lock);
  const names = splitNames(plan);
  const patches = codePatches(plan);
  const patchOf = new Map(patches.map((p) => [p.file, p]));
  const result = new Map(); // newPath -> text file object or {copyFrom}
  // The files which move or are made.
  for (const [p, w] of plan.writes) {
    if (w.copyFrom) { result.set(p, w); continue; }
    const f = { bom: w.bom, eol: w.eol, finalNewline: w.finalNewline, lines: [...w.lines] };
    if (p.endsWith('.md')) rewriteMd(plan, f, (i) => (typeof w.origins[i] === 'number' ? w.oldPath : null), p, p, names);
    else f.lines = f.lines.map((l, i, all) => rewriteMentions(plan, l, `${p}:${i + 1}`, names, all[i + 1] ?? ''));
    result.set(p, f);
  }
  // Every other text file, where it is.
  for (const rel of files) {
    if (plan.deletes.has(rel) || plan.writes.has(rel)) continue;
    const t = readText(rel);
    if (!t) continue;
    const before = joinText(t);
    const patch = patchOf.get(rel);
    if (rel.endsWith('.md')) rewriteMd(plan, t, () => rel, rel, rel, names);
    else if (!patch?.noText) {
      t.lines = t.lines.map((l, i) => {
        if (patch?.embeddedMd) {
          const m = patch.embeddedMd.line.exec(l);
          if (m && l.includes('](')) {
            // Written for the old place of the page, or, once it moved, for the new one.
            const base = patch.embeddedMd.base(m);
            const nb = mapTarget(plan, base, '', 'patch')?.[0] ?? base;
            return rewriteMdLine(plan, l, exists(base) ? base : nb, nb, `${rel}:${i + 1}`, names, false);
          }
        }
        const nl = rewriteMentions(plan, l, `${rel}:${i + 1}`, names, t.lines[i + 1] ?? '', '', true);
        // A COBOL line does not grow past column 72 (fixed format; Pro*COBOL counts columns too).
        // The folder of an index (docs/evidence/) is shorter than its README.md; else the line stays.
        const fits = (x) => x.length <= 72 || x.length <= l.length;
        if (COBOL.test(rel) && nl !== l && !fits(nl)) {
          const short = nl.replace(/(docs\/[\w/-]+)\/README\.md/g, '$1/');
          if (fits(short)) return short;
          stats.cobolKept.push(`${rel}:${i + 1}`);
          return l;
        }
        return nl;
      });
    }
    let text = joinText(t);
    if (patch) {
      const lf = applyPatch(text.replace(/\r\n/g, '\n'), patch, rel);
      text = t.eol === '\r\n' ? lf.replace(/\n/g, '\r\n') : lf;
    }
    if (text !== before) result.set(rel, { text });
  }
  for (const p of patches) if (!files.includes(p.file)) refuse(`${p.file} is not there; update codePatches in split.mjs`);
  // The repository as it would be.
  const deleted = new Set([...plan.deletes].filter((d) => !result.has(d)));
  const newFiles = [...new Set([...files.filter((f) => !deleted.has(f)), ...result.keys()])].sort();
  const disk = diskView(files);
  const textOf = (p) => {
    const r = result.get(p);
    if (!r) return disk.read(p);
    if (r.copyFrom) return disk.read(r.copyFrom);
    if (r.text !== undefined) {
      const eol = r.text.includes('\r\n') ? '\r\n' : '\n';
      const lines = r.text.replace(/^\uFEFF/, '').split(/\r?\n/);
      if (lines[lines.length - 1] === '') lines.pop();
      return { lines, eol };
    }
    return r;
  };
  const set = new Set(newFiles);
  const after = check({ files: newFiles, has: (p) => set.has(p), read: (p) => (set.has(p) ? textOf(p) : null) });
  // A link broken before stays broken where it moved: compare by the old file, the last part of the
  // target and the reason.
  const oldOf = (f) => plan.writes.get(f)?.oldPath ?? plan.writes.get(f)?.copyFrom ?? f;
  const key = (b, map) => {
    const m = /^(.*?):\d+: (\S+) \((.*)\)$/.exec(b);
    return m ? `${map(m[1])}|${m[2].split('/').pop()}|${m[3]}` : b;
  };
  const beforeKeys = new Set(before.map((b) => key(b, (f) => f)));
  const newlyBroken = after.filter((b) => !beforeKeys.has(key(b, oldOf)));
  // Report.
  log(`plan: ${plan.todo.length} to do, ${plan.done.length} already done`);
  log(`files: ${[...result.keys()].length} written or changed, ${deleted.size} deleted`);
  log(`rewritten: ${stats.links} link URLs, ${stats.mentions} path mentions; code patches: ${stats.patched.length}`);
  log(`sizes (lines) of the split documents:`);
  for (const [p, n] of plan.sizes.sort((a, b) => a[0].localeCompare(b[0]))) log(`  ${String(n).padStart(5)}  ${p}`);
  if (plan.unclaimed.length) log(`level-2 sections left in an index (${plan.unclaimed.length}):`), plan.unclaimed.forEach((u) => log(`  ${u}`));
  if (stats.unresolved.length) log(`anchors not found in the old document (${stats.unresolved.length}; pointed at its index):`), stats.unresolved.forEach((u) => log(`  ${u}`));
  log(`bare mentions of a split document without a section (${stats.bare.length}; left as they are):`);
  const bareBy = new Map();
  for (const b of stats.bare) { const f = b.split(':')[0]; bareBy.set(f, (bareBy.get(f) ?? 0) + 1); }
  for (const [f, n] of [...bareBy].sort()) log(`  ${n}\t${f}`);
  log(`bare names outside Markdown, now the path of the index: ${stats.bareToIndex.length}`);
  if (stats.cobolKept.length) log(`COBOL lines left as they were, as the new path would pass column 72 (${stats.cobolKept.length}):`), stats.cobolKept.forEach((c) => log(`  ${c}`));
  log(`check: ${before.length} broken before, ${after.length} after, ${newlyBroken.length} new`);
  for (const b of newlyBroken) log(`  NEW ${b}`);
  finishReport({ plan: { todo: plan.todo, done: plan.done, sizes: plan.sizes, unclaimed: plan.unclaimed }, stats, before, after, newlyBroken, changed: [...result.keys()], deleted: [...deleted] });
  if (!WRITE) {
    log('dry run: nothing written (add --write)');
    return newlyBroken.length ? 2 : 0;
  }
  // Write: new and changed files first, then delete the old ones, then the lock.
  for (const [p, r] of result) {
    const abs = path.join(ROOT, p);
    fs.mkdirSync(path.dirname(abs), { recursive: true });
    if (r.copyFrom) fs.copyFileSync(path.join(ROOT, r.copyFrom), abs);
    else fs.writeFileSync(abs, r.text !== undefined ? r.text : joinText(r));
  }
  for (const d of deleted) fs.rmSync(path.join(ROOT, d));
  for (const [a] of plan.folderMap) removeEmpty(a);
  const lockText = JSON.stringify(saveLock(plan, lock), null, 1) + '\n';
  if (!fs.existsSync(LOCK) || fs.readFileSync(LOCK, 'utf8') !== lockText) {
    if (plan.todo.length || lock) {
      fs.mkdirSync(path.dirname(LOCK), { recursive: true });
      fs.writeFileSync(LOCK, lockText);
    }
  }
  log('written');
  return newlyBroken.length ? 2 : 0;
}

function removeEmpty(rel) {
  const abs = path.join(ROOT, rel);
  if (!fs.existsSync(abs) || !fs.statSync(abs).isDirectory()) return;
  for (const e of fs.readdirSync(abs)) removeEmpty(posix.join(rel, e));
  if (fs.readdirSync(abs).length === 0) fs.rmdirSync(abs);
}

function finishReport(obj) {
  const r = opt('--report');
  if (r) fs.writeFileSync(r, JSON.stringify(obj, null, 1));
}

try {
  process.exitCode = main();
} catch (e) {
  if (e instanceof Refused) {
    console.error(`refused, nothing written: ${e.message}`);
    process.exitCode = 1;
  } else throw e;
}
