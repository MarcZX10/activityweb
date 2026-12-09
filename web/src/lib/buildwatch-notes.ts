import { t } from '#lib/i18n/index.svelte.js';

// Texts behind the two BuildWatch buttons in the home hero (routes/+page.svelte). The texts live in
// the locale files (lib/i18n/locales/*.json, keys notes.happened and notes.access). Write each body as
// plain lines: "# " starts a heading, "• " a bullet, anything else is a paragraph. Blank lines are
// ignored. Links (https://...) become clickable.

export type NoteKey = 'happened' | 'access';

export type NoteBlock =
	| { kind: 'heading'; text: string }
	| { kind: 'paragraph'; text: string }
	| { kind: 'list'; items: string[] };

export type TextPart = { text: string; href?: string };

/** A note's title and body in the interface language (i18n keys notes.<key>.title / .body). */
export function note(key: NoteKey): { title: string; body: string } {
	return { title: t(`notes.${key}.title`), body: t(`notes.${key}.body`) };
}

/** Split a note body into headings, paragraphs and bullet lists. */
export function noteBlocks(body: string): NoteBlock[] {
	const blocks: NoteBlock[] = [];
	for (const raw of body.split('\n')) {
		const line = raw.trim();
		if (!line) continue;
		if (line.startsWith('# ')) {
			blocks.push({ kind: 'heading', text: line.slice(2).trim() });
		} else if (line.startsWith('• ')) {
			const last = blocks.at(-1);
			const item = line.slice(2).trim();
			if (last?.kind === 'list') last.items.push(item);
			else blocks.push({ kind: 'list', items: [item] });
		} else {
			blocks.push({ kind: 'paragraph', text: line });
		}
	}
	return blocks;
}

/** Split text so https:// links can be rendered as anchors (never as raw HTML). */
export function linkParts(text: string): TextPart[] {
	const parts: TextPart[] = [];
	let at = 0;
	for (const m of text.matchAll(/https?:\/\/[^\s)]+/g)) {
		if (m.index > at) parts.push({ text: text.slice(at, m.index) });
		parts.push({ text: m[0], href: m[0] });
		at = m.index + m[0].length;
	}
	if (at < text.length) parts.push({ text: text.slice(at) });
	return parts;
}
