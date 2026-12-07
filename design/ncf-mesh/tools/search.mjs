#!/usr/bin/env node
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const load = (f) => JSON.parse(readFileSync(join(root, "index", f), "utf8"));

const STOP = new Set(
  "a an the and or of to in on for with is are be by as at it its this that from into than then not no yes if else when while each every any all only use used uses using do does don't can can't must should may might one two three our your you we they their there here what which who how so but also more most less very per via just like same other others never always e g i etc s t".split(" "),
);
const WORD = /[a-z0-9][a-z0-9\-_.#%]*[a-z0-9%]|[a-z0-9]/g;

function words(text) {
  const out = [];
  for (let w of text.toLowerCase().match(WORD) ?? []) {
    w = w.replace(/^\.+|\.+$/g, "");
    if (!w || STOP.has(w) || (w.length < 2 && !/^\d$/.test(w))) continue;
    out.push(w);
    if (w.includes("-")) for (const p of w.split("-")) if (p.length > 1 && !STOP.has(p)) out.push(p);
  }
  return out;
}

function parseArgs(argv) {
  const opts = { k: 6, tags: [], kinds: [], json: false, full: false };
  const rest = [];
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === "--k") opts.k = Number(argv[++i]);
    else if (a === "--tag") opts.tags.push(argv[++i]);
    else if (a === "--kind") opts.kinds.push(argv[++i]);
    else if (a === "--chunk") opts.chunk = argv[++i];
    else if (a === "--concept") opts.concept = argv[++i];
    else if (a === "--rule") opts.rule = argv[++i];
    else if (a === "--token") opts.token = argv[++i];
    else if (a === "--json") opts.json = true;
    else if (a === "--full") opts.full = true;
    else if (a === "--help" || a === "-h") opts.help = true;
    else rest.push(a);
  }
  opts.query = rest.join(" ");
  return opts;
}

const HELP = `ncf-mesh knowledge search

  node design/ncf-mesh/tools/search.mjs "primary button hover"     hybrid BM25 + vector search
  node design/ncf-mesh/tools/search.mjs "dialog" --kind knowledge   only our notes (knowledge|rule|source|web)
  node design/ncf-mesh/tools/search.mjs "radius" --tag tokens --k 10
  node design/ncf-mesh/tools/search.mjs --chunk "mesh#hero-mesh"    one chunk, with its neighbours in the net
  node design/ncf-mesh/tools/search.mjs --concept toast             every chunk about a concept
  node design/ncf-mesh/tools/search.mjs --rule R-070                the rule and every chunk citing it
  node design/ncf-mesh/tools/search.mjs --token --signal-soft       every chunk using a CSS token
  add --full to print whole chunk text, --json for machine output`;

const opts = parseArgs(process.argv.slice(2));
if (opts.help || (!opts.query && !opts.chunk && !opts.concept && !opts.rule && !opts.token)) {
  console.log(HELP);
  process.exit(0);
}

const { chunks, meta } = load("chunks.json");
const byId = new Map(chunks.map((c) => [c.id, c]));

function show(list, title) {
  if (opts.json) {
    console.log(JSON.stringify(list, null, 1));
    return;
  }
  console.log(title);
  for (const r of list) {
    const c = r.chunk ?? r;
    const score = r.score !== undefined ? ` (${r.score.toFixed(3)})` : "";
    console.log(`\n■ ${c.id}${score}  [${c.kind}]  ${c.path}${c.anchor ? "#" + c.anchor : ""}`);
    console.log(`  ${c.title}${c.heading ? " › " + c.heading : ""}`);
    if (c.concepts.length) console.log(`  concepts: ${c.concepts.join(", ")}${c.rules.length ? "  rules: " + c.rules.join(", ") : ""}`);
    const text = opts.full ? c.text : c.text.replace(/\s+/g, " ").slice(0, 320) + (c.text.length > 320 ? "…" : "");
    console.log((opts.full ? "\n" : "  ") + text);
  }
}

if (opts.chunk) {
  const c = byId.get(opts.chunk);
  if (!c) {
    const near = chunks.filter((x) => x.id.includes(opts.chunk)).slice(0, 10).map((x) => x.id);
    console.error(`No chunk ${opts.chunk}.${near.length ? " Did you mean: " + near.join(", ") : ""}`);
    process.exit(1);
  }
  opts.full = true;
  show([c], "chunk");
  if (!opts.json) {
    console.log(`\nsimilar: ${c.similar.map((s) => `${s.id} (${s.score})`).join(", ")}`);
    console.log(`related docs: ${c.related_docs.join(", ")}`);
    console.log(`sources: ${c.sources.join(", ")}`);
    if (c.tokens.length) console.log(`tokens: ${c.tokens.join(" ")}`);
  }
  process.exit(0);
}

if (opts.concept) {
  const concepts = load("concepts.json");
  const entry = concepts[opts.concept];
  if (!entry) {
    console.error(`No concept ${opts.concept}. Concepts: ${Object.keys(concepts).join(", ")}`);
    process.exit(1);
  }
  show(entry.chunks.map((id) => byId.get(id)).filter(filterOk).slice(0, opts.k * 3), `concept ${opts.concept}`);
  process.exit(0);
}

if (opts.rule) {
  const list = chunks.filter((c) => c.rules.includes(opts.rule)).sort((a, b) => (a.doc === "rules" ? -1 : b.doc === "rules" ? 1 : 0));
  show(list.filter(filterOk), `rule ${opts.rule}`);
  process.exit(0);
}

if (opts.token) {
  show(chunks.filter((c) => c.tokens.includes(opts.token)).filter(filterOk), `token ${opts.token}`);
  process.exit(0);
}

function filterOk(c) {
  if (opts.kinds.length && !opts.kinds.includes(c.kind)) return false;
  if (opts.tags.length && !opts.tags.every((t) => c.tags.includes(t) || c.concepts.includes(t))) return false;
  return true;
}

const { idf, vectors } = load("vectors.json");
const q = words(opts.query);
const qtf = new Map();
for (const t of q) qtf.set(t, (qtf.get(t) ?? 0) + 1);
const qvec = new Map();
let qn = 0;
for (const [t, f] of qtf) {
  const w = (1 + Math.log(f)) * (idf[t] ?? 0);
  if (w > 0) {
    qvec.set(t, w);
    qn += w * w;
  }
}
qn = Math.sqrt(qn) || 1;

const k1 = 1.2;
const b = 0.75;
const avg = meta.avg_length;
const tokenized = new Map();
const results = [];
for (const c of chunks) {
  if (!filterOk(c)) continue;
  let terms = tokenized.get(c.id);
  if (!terms) {
    terms = new Map();
    for (const t of words(`${c.title} ${c.heading} ${c.heading} ${c.tags.join(" ")} ${c.text}`)) terms.set(t, (terms.get(t) ?? 0) + 1);
    tokenized.set(c.id, terms);
  }
  let bm25 = 0;
  for (const t of qtf.keys()) {
    const f = terms.get(t);
    if (!f) continue;
    const i = idf[t] ?? 0;
    bm25 += i * ((f * (k1 + 1)) / (f + k1 * (1 - b + (b * c.length) / avg)));
  }
  const v = vectors[c.id];
  let cos = 0;
  for (const [t, w] of qvec) if (v[t]) cos += (w / qn) * v[t];
  const lowQ = opts.query.toLowerCase();
  let boost = 0;
  if (c.heading.toLowerCase().includes(lowQ) || c.title.toLowerCase().includes(lowQ)) boost += 0.15;
  for (const t of qtf.keys()) if (c.concepts.includes(t) || c.tags.includes(t)) boost += 0.05;
  if (c.kind === "rule" || c.kind === "knowledge") boost += 0.04;
  results.push({ chunk: c, bm25, cos, boost });
}
const maxBm = Math.max(1e-9, ...results.map((r) => r.bm25));
for (const r of results) r.score = 0.55 * (r.bm25 / maxBm) + 0.45 * r.cos + r.boost;
results.sort((a, z) => z.score - a.score);
show(results.slice(0, opts.k).filter((r) => r.score > 0), `query "${opts.query}" · ${chunks.length} chunks`);
