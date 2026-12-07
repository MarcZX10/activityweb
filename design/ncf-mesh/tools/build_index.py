#!/usr/bin/env python3
"""Build the ncf-mesh knowledge net: chunks, concept graph and TF-IDF vectors.

Standard library only. Run from anywhere:
    python3 design/ncf-mesh/tools/build_index.py
Writes design/ncf-mesh/index/{chunks.json,graph.json,vectors.json,concepts.json}.
Deterministic: the same inputs give the same bytes.
"""

import json
import math
import re
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "index"

MAX_CHARS = 2600
SIMILAR_K = 6
TOP_TERMS = 80

CONCEPTS = {
    "principles": ["five rules", "mesh & grain", "mesh and grain", "monochrome", "hairlines, not shadows", "colour is light"],
    "colour": ["colour", "color", "palette", "cast", "light cast", "dark cast", "role"],
    "contrast": ["contrast", "wcag", "4.5:1", "3:1", "aa"],
    "accent": ["accent", "signal", "ink", "signal-soft", "signal-hi", "signal-deep"],
    "selection": ["selected", "selection", "nav-on", "seg-on", "hover fill"],
    "danger": ["danger", "destructive", "delete", "danger-soft", "danger-hi"],
    "status": ["ok", "warn", "warning", "status", "info"],
    "mesh": ["mesh", "blob", "radial-gradient", "m0", "m1", "m2", "m3", "m4"],
    "grain": ["grain", "feturbulence", "noise", "overlay"],
    "hero": ["hero", "greeting"],
    "cover": ["cover", "cover_for", "coverfor"],
    "app-mark": ["app mark", "mesh mark", "appmark", "mark", "favicon", "icon tile"],
    "empty-state": ["empty state", "empty-state", "nothing yet", "empty"],
    "progress": ["progress", "gradient_bar", "mesh-bar"],
    "marker": ["marker", "number badge", "selected marker"],
    "typography": ["type", "font", "mona sans", "typography", "tracking", "weight", "display", "heading cut"],
    "case": ["sentence case", "upper case", "uppercase", "capitals", "eyebrow"],
    "spacing": ["spacing", "padding", "gap", "grid", "4/8"],
    "radius": ["radius", "radii", "corner", "rounded", "pill"],
    "shadow": ["shadow", "lift", "float", "elevation", "depth"],
    "blur": ["blur", "glass", "frosted", "backdrop"],
    "focus": ["focus", "focus ring", "focus-visible", "keyboard"],
    "motion": ["motion", "animation", "animate", "transition", "easing", "ease-out", "duration", "ms", "bounce", "reduced-motion", "prefers-reduced-motion"],
    "button": ["button", "btn", "primary", "secondary", "ghost", "icon button", "busy"],
    "segmented": ["segmented", "seg", "tabs", "view switch"],
    "menu": ["menu", "dropdown", "popover", "select"],
    "field": ["field", "input", "label", "hint", "error", "textarea", "search field"],
    "switch": ["switch", "toggle"],
    "chip": ["chip", "pill", "badge"],
    "tag": ["tag", "tags"],
    "row": ["row", "list", "rows"],
    "tile": ["tile", "tiles", "card", "stat"],
    "board": ["lane", "board", "card"],
    "avatar": ["avatar", "initials", "people"],
    "dialog": ["dialog", "modal", "scrim", "confirmation", "confirm"],
    "palette": ["command palette", "palette", "ctrl+k", "cmd+k", "ctrl k"],
    "toast": ["toast", "notice", "notices", "sonner"],
    "tooltip": ["tooltip", "tooltips"],
    "keycap": ["keycap", "kbd", "shortcut"],
    "icons": ["icon", "icons", "svg", "lucide", "stroke"],
    "shell": ["title bar", "titlebar", "sidebar", "toolbar", "inspector", "status bar", "shell", "stage"],
    "home-grid": ["home grid", "home layout", "grid-template-areas", "row 1", "row 2", "row 3"],
    "responsive": ["responsive", "1080", "760", "phone", "breakpoint"],
    "writing": ["writing", "voice", "copy", "verb", "exclamation", "wording"],
    "settings": ["settings", "appearance"],
    "brand": ["brand", "logo", "nativecompute", "maker line"],
    "status-dot": ["status dot", "status-dot", "● live", "● synced", "dot"],
    "honesty": ["made-up", "fake", "honest", "real data", "metrics"],
    "tailwind": ["tailwind", "@theme", "utility", "utilities"],
    "shadcn": ["shadcn", "shadcn-svelte", "bits-ui", "tailwind-variants"],
    "sveltekit": ["sveltekit", "svelte", "mode-watcher"],
    "accessibility": ["accessibility", "a11y", "aria", "screen reader", "hit target"],
    "charts": ["chart", "charts", "layerchart", "heatmap"],
}

TAG_ALIASES = {"button": "button", "buttons": "button"}

STOP = set("""a an the and or of to in on for with is are be by as at it its this that from into than then
not no yes if else when while each every any all only use used uses using do does don't can can't must
should may might one two three our your you we they their there here what which who how so but also more
most less very per via just like same other others never always e g i etc s t""".split())

TOKEN_RE = re.compile(r"--[a-z0-9-]+")
RULE_RE = re.compile(r"\bR-\d{3}\b")
WORD_RE = re.compile(r"[a-z0-9][a-z0-9\-_.#%]*[a-z0-9%]|[a-z0-9]")


def slug(text):
    s = re.sub(r"[^a-z0-9]+", "-", text.lower()).strip("-")
    return s or "section"


def frontmatter(text):
    if not text.startswith("---\n"):
        return {}, text
    end = text.find("\n---\n", 4)
    meta = {}
    for line in text[4:end].splitlines():
        if ":" not in line:
            continue
        k, v = line.split(":", 1)
        v = v.strip()
        if v.startswith("[") and v.endswith("]"):
            v = [x.strip() for x in v[1:-1].split(",") if x.strip()]
        meta[k.strip()] = v
    return meta, text[end + 5:]


def split_long(body, limit=MAX_CHARS):
    if len(body) <= limit:
        return [body]
    parts, cur = [], ""
    for para in re.split(r"\n(?=\n)", body):
        if len(cur) + len(para) > limit and cur.strip():
            parts.append(cur)
            cur = ""
        cur += para
    if cur.strip():
        parts.append(cur)
    out = []
    for p in parts:
        while len(p) > limit * 1.6:
            cut = p.rfind("\n", 0, limit)
            cut = cut if cut > limit // 3 else limit
            out.append(p[:cut])
            p = p[cut:]
        out.append(p)
    return out


def md_sections(text):
    lines = text.splitlines()
    title = ""
    sections = []
    cur_head, cur_lines, h2 = None, [], None
    in_code = False
    for line in lines:
        if line.startswith("```"):
            in_code = not in_code
        if not in_code and line.startswith("# ") and not title:
            title = line[2:].strip()
            continue
        if not in_code and re.match(r"^#{2,3} ", line):
            if cur_lines and "".join(cur_lines).strip():
                sections.append((cur_head, "\n".join(cur_lines).strip()))
            level = len(line) - len(line.lstrip("#"))
            head = line.lstrip("#").strip()
            if level == 2:
                h2 = head
                cur_head = [head]
            else:
                cur_head = [h2, head] if h2 else [head]
            cur_lines = []
            continue
        cur_lines.append(line)
    if cur_lines and "".join(cur_lines).strip():
        sections.append((cur_head, "\n".join(cur_lines).strip()))
    return title, sections


def merge_small(sections, floor=280):
    merged = []
    for head, body in sections:
        if merged and len(body) < floor and head and merged[-1][0] and head[0] == merged[-1][0][0]:
            ph, pb = merged[-1]
            merged[-1] = (ph, pb + "\n\n### " + head[-1] + "\n" + body)
        else:
            merged.append((head, body))
    return merged


def concepts_in(text):
    low = text.lower()
    found = []
    for cid, keys in CONCEPTS.items():
        score = 0
        for k in keys:
            if len(k) <= 3:
                score += len(re.findall(r"(?<![a-z0-9-])" + re.escape(k) + r"(?![a-z0-9-])", low))
            else:
                score += low.count(k)
        if score >= 2 or (score >= 1 and len(text) < 900):
            found.append((cid, score))
    found.sort(key=lambda x: (-x[1], x[0]))
    return [c for c, _ in found[:10]]


def words(text):
    out = []
    for w in WORD_RE.findall(text.lower()):
        w = w.strip(".")
        if not w or w in STOP or (len(w) < 2 and not w.isdigit()):
            continue
        out.append(w)
        if "-" in w:
            out.extend(p for p in w.split("-") if p and p not in STOP and len(p) > 1)
    return out


def add_chunk(chunks, *, doc, kind, path, title, heading, body, tags, related, sources):
    hid = "/".join(slug(h) for h in heading if h) if heading else "intro"
    pieces = split_long(body)
    for i, piece in enumerate(pieces):
        cid = f"{doc}#{hid}" + (f"~{i + 1}" if len(pieces) > 1 else "")
        while cid in {c["id"] for c in chunks}:
            cid += "+"
        heading_text = " › ".join(h for h in (heading or []) if h)
        full = f"{title}\n{heading_text}\n{piece}"
        chunks.append({
            "id": cid,
            "doc": doc,
            "kind": kind,
            "path": path,
            "title": title,
            "heading": heading_text,
            "anchor": slug(heading[-1]) if heading else "",
            "text": piece.strip(),
            "tags": sorted(set(tags)),
            "concepts": concepts_in(full),
            "rules": sorted(set(RULE_RE.findall(piece))),
            "tokens": sorted(set(TOKEN_RE.findall(piece)))[:60],
            "related_docs": related,
            "sources": sources,
        })


def ingest_markdown(chunks, path, kind, doc=None, extra_tags=()):
    raw = path.read_text(encoding="utf-8")
    meta, body = frontmatter(raw)
    title, sections = md_sections(body)
    rel = str(path.relative_to(ROOT))
    doc = meta.get("id") or doc or slug(path.stem)
    tags = list(meta.get("tags", [])) + list(extra_tags) + [kind]
    related = meta.get("related", [])
    sources = meta.get("sources", [rel])
    for head, text in merge_small(sections):
        add_chunk(chunks, doc=doc, kind=kind, path=rel, title=meta.get("title", title or path.stem),
                  heading=head, body=text, tags=tags, related=related, sources=sources)


def ingest_rules(chunks):
    path = ROOT / "RULES.md"
    rel = "RULES.md"
    title, sections = md_sections(path.read_text(encoding="utf-8"))
    for head, text in sections:
        for item in re.split(r"\n(?=- \*\*R-\d{3})", "\n" + text):
            item = item.strip()
            m = RULE_RE.search(item[:20])
            if not m:
                if item:
                    add_chunk(chunks, doc="rules", kind="rule", path=rel, title=title, heading=head,
                              body=item, tags=["rules", "contract"], related=["principles"], sources=["source/AGENTS.md"])
                continue
            rid = m.group(0)
            add_chunk(chunks, doc="rules", kind="rule", path=rel, title=title, heading=(head or []) + [rid],
                      body=item, tags=["rules", "contract", slug(head[0]) if head else "rules"],
                      related=["principles"], sources=["source/AGENTS.md", "source/docs/reference/MESH-DESIGN-BRIEF.md"])


def ingest_toml(chunks):
    path = ROOT / "source" / "ncf.toml"
    rel = str(path.relative_to(ROOT))
    blocks = re.split(r"\n(?=\[)", path.read_text(encoding="utf-8"))
    groups = defaultdict(list)
    for b in blocks:
        name = b.strip().splitlines()[0].strip("[]")
        key = name.split(".")[0] if name.startswith("type.") else name
        groups[key].append(b.strip())
    for key, items in groups.items():
        add_chunk(chunks, doc="tokens-toml", kind="source", path=rel, title="NCF tokens (ncf.toml)",
                  heading=[key], body="```toml\n" + "\n\n".join(items) + "\n```",
                  tags=["tokens", "source", key.split(".")[0]], related=["colour", "typography", "depth", "motion"],
                  sources=[rel])


def ingest_css(chunks, path, doc, title, tags):
    rel = str(path.relative_to(ROOT))
    text = path.read_text(encoding="utf-8")
    parts = re.split(r"\n(?=/\* )", text)
    for part in parts:
        m = re.match(r"/\*\s*(.+?)(?:-{3,}|\*/|\n)", part.strip())
        head = m.group(1).strip(" -") if m else "header"
        add_chunk(chunks, doc=doc, kind="web", path=rel, title=title, heading=[head[:60]],
                  body="```css\n" + part.strip() + "\n```", tags=tags, related=["web-kit", "mesh"], sources=[rel])


def ingest_concept_css(chunks):
    path = ROOT / "source" / "docs" / "reference" / "mesh-concept.html"
    rel = str(path.relative_to(ROOT))
    html = path.read_text(encoding="utf-8")
    styles = re.findall(r"<style>(.*?)</style>", html, re.S)
    css = styles[-1] if styles else ""
    rules = [r.strip() for r in re.split(r"\n", css) if r.strip()]
    groups = defaultdict(list)
    order = []
    for r in rules:
        sel = r.split("{", 1)[0]
        m = re.match(r"[:.@]?([a-zA-Z][a-zA-Z0-9-]*)", sel.strip())
        key = m.group(1) if m else "misc"
        key = {"root": "tokens", "media": "media"}.get(key, key)
        key = re.sub(r"-(sm|lg|primary|secondary|ghost|danger|icon|block|busy|full|k|btn|right|sep|wrap|search|err|inline|in|list|item|none|foot|head|body|nav|main|row|left|crumb|app|trigger|new|label|link|dot|n|accent|tokens|sec|ic)$", "", key)
        if key not in groups:
            order.append(key)
        groups[key].append(r)
    for key in order:
        body = "\n".join(groups[key])
        add_chunk(chunks, doc="concept-css", kind="source", path=rel, title="Mesh concept CSS (mesh-concept.html)",
                  heading=[key], body="```css\n" + body + "\n```", tags=["concept", "css", "source", key],
                  related=["web-kit", "components-actions", "components-display"], sources=[rel])


def build():
    chunks = []
    ingest_rules(chunks)
    for p in sorted((ROOT / "knowledge").glob("*.md")):
        ingest_markdown(chunks, p, "knowledge")
    src = ROOT / "source"
    for p in [src / "AGENTS.md", src / "docs" / "reference" / "MESH-DESIGN-BRIEF.md"] + sorted((src / "docs").glob("*.md")) + [src / "CHANGELOG.md"]:
        doc = "src-" + slug(p.stem)
        ingest_markdown(chunks, p, "source", doc=doc, extra_tags=["upstream"])
    ingest_toml(chunks)
    ingest_concept_css(chunks)
    ingest_css(chunks, ROOT / "web" / "mesh.css", "web-mesh-css", "web/mesh.css", ["web", "css", "mesh"])
    ingest_css(chunks, ROOT / "web" / "tailwind.css", "web-tailwind-css", "web/tailwind.css", ["web", "css", "tailwind", "shadcn"])

    docs_tf = []
    df = Counter()
    for c in chunks:
        terms = words(c["title"] + " " + c["heading"] + " " + c["heading"] + " " + " ".join(c["tags"]) + " " + c["text"])
        tf = Counter(terms)
        c["length"] = sum(tf.values())
        docs_tf.append(tf)
        df.update(tf.keys())
    n = len(chunks)
    idf = {t: math.log((n + 1) / (d + 1)) + 1.0 for t, d in df.items()}
    vectors = []
    for tf in docs_tf:
        w = {t: (1 + math.log(f)) * idf[t] for t, f in tf.items()}
        top = sorted(w.items(), key=lambda kv: (-kv[1], kv[0]))[:TOP_TERMS]
        norm = math.sqrt(sum(v * v for _, v in top)) or 1.0
        vectors.append({t: round(v / norm, 5) for t, v in top})

    postings = defaultdict(list)
    for i, v in enumerate(vectors):
        for t, x in v.items():
            postings[t].append((i, x))
    for i, c in enumerate(chunks):
        scores = defaultdict(float)
        for t, x in vectors[i].items():
            for j, y in postings[t]:
                if j != i:
                    scores[j] += x * y
        best = sorted(scores.items(), key=lambda kv: (-kv[1], chunks[kv[0]]["id"]))[:SIMILAR_K]
        c["similar"] = [{"id": chunks[j]["id"], "score": round(s, 4)} for j, s in best if s > 0.05]

    nodes, edges = [], []
    seen_nodes = set()

    def node(nid, ntype, label, **extra):
        if nid not in seen_nodes:
            seen_nodes.add(nid)
            nodes.append({"id": nid, "type": ntype, "label": label, **extra})

    for cid, keys in CONCEPTS.items():
        node("concept:" + cid, "concept", cid, keywords=keys)
    docs = {}
    for c in chunks:
        docs.setdefault(c["doc"], c)
    for d, c in docs.items():
        node("doc:" + d, "doc", c["title"], path=c["path"], kind=c["kind"])
        for r in c["related_docs"]:
            edges.append({"from": "doc:" + d, "to": "doc:" + r, "type": "related"})
    for c in chunks:
        cid = "chunk:" + c["id"]
        node(cid, "chunk", c["heading"] or c["title"], doc=c["doc"], kind=c["kind"])
        edges.append({"from": cid, "to": "doc:" + c["doc"], "type": "part_of"})
        for k in c["concepts"]:
            edges.append({"from": cid, "to": "concept:" + k, "type": "about"})
        for r in c["rules"]:
            node("rule:" + r, "rule", r)
            edges.append({"from": cid, "to": "rule:" + r, "type": "cites" if c["doc"] != "rules" else "defines"})
        for t in c["tokens"]:
            node("token:" + t, "token", t)
            edges.append({"from": cid, "to": "token:" + t, "type": "uses_token"})
        for s in c["similar"]:
            edges.append({"from": cid, "to": "chunk:" + s["id"], "type": "similar", "weight": s["score"]})
    concept_pairs = Counter()
    for c in chunks:
        ks = c["concepts"][:6]
        for a in range(len(ks)):
            for b in range(a + 1, len(ks)):
                concept_pairs[tuple(sorted((ks[a], ks[b])))] += 1
    for (a, b), w in sorted(concept_pairs.items()):
        if w >= 3:
            edges.append({"from": "concept:" + a, "to": "concept:" + b, "type": "co_occurs", "weight": w})
    edges = [e for e in edges if e["to"] in seen_nodes or e["type"] == "related"]

    concept_index = {}
    for cid in CONCEPTS:
        members = [c["id"] for c in chunks if cid in c["concepts"]]
        concept_index[cid] = {"keywords": CONCEPTS[cid], "chunks": members}

    OUT.mkdir(exist_ok=True)
    meta = {
        "source": "NativeCompute/NCF@ncf-mesh 262e7cc546a0d0aee1f6730bae763bbec56bff21",
        "chunks": len(chunks),
        "avg_length": round(sum(c["length"] for c in chunks) / max(n, 1), 3),
    }
    dump(OUT / "chunks.json", {"meta": meta, "chunks": chunks})
    dump(OUT / "vectors.json", {"meta": {**meta, "model": "tfidf-sublinear-l2", "top_terms": TOP_TERMS},
                                "idf": {t: round(v, 5) for t, v in sorted(idf.items())},
                                "vectors": {c["id"]: vectors[i] for i, c in enumerate(chunks)}})
    dump(OUT / "graph.json", {"meta": meta, "nodes": nodes, "edges": edges})
    dump(OUT / "concepts.json", concept_index)
    print(f"{len(chunks)} chunks, {len(nodes)} nodes, {len(edges)} edges, {len(idf)} terms")


def dump(path, data):
    path.write_text(json.dumps(data, ensure_ascii=False, indent=1, sort_keys=False) + "\n", encoding="utf-8")


if __name__ == "__main__":
    build()
