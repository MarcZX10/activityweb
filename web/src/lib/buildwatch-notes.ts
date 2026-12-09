// Texts behind the two BuildWatch buttons in the home hero (routes/+page.svelte).
// Write each body as plain lines: "# " starts a heading, "• " a bullet, anything else is a
// paragraph. Blank lines are ignored. Links (https://...) become clickable.

export type NoteKey = 'happened' | 'access';

export type NoteBlock =
	| { kind: 'heading'; text: string }
	| { kind: 'paragraph'; text: string }
	| { kind: 'list'; items: string[] };

export type TextPart = { text: string; href?: string };

const happened = `
# I'm leaving BuildwatchVI
Over the past 4 days, I've been constantly arguing with Traizer, as he refuses to take my benchmarking tests (the same tests that the scores were originally based on) into consideration. I worked hard developing most of the website but it is what it is.
In my opinion, Traizer has taken Buildwatch in a direction opposite to what we originally intended: honesty towards users, fair rankings, and objective benchmarking rather than showing favoritism towards particular builds.
CNF is not transparent about its actual rendering resolution. Despite being advertised as "1080p", it actually renders at 540p and uses FSR to upscale the image to 1080p.
This is different from the older Victory builds, which rendered at the Series S's native 720p before being upscaled to 1080p. Some of you might have already noticed the blurrier image quality in CNF builds.
Me and three other moderators/developers brought these findings to Traizer's attention, but he refused to adjust the scores accordingly. He also prevented me from adding several other builds to the rankings, despite my testing showing that they had considerable potential.
Instead, CNF and its forks continue to hold the highest positions in the rankings.
I cannot support a benchmarking platform that disregards its own testing methodology whenever the results don't align with certain preferences.

# Regarding Buildwatch and Portwatch
Another issue I have with the current direction of Buildwatch is the hostility towards Portwatch.
Traizer has also been encouraging the rivalry between Buildwatch and Portwatch. THIS IS NOT A COMPETITION, AND IT NEVER SHOULD BE.
Buildwatch's X account, as well as this Discord server, have been mocking Portwatch for quite some time now. I consider this behaviour childish, unnecessary, and completely opposite to the kind of community I want to be part of.
actiVIty will never engage in this kind of behaviour.
All three projects, actiVIty, Buildwatch, and Portwatch, represent different mindsets and priorities. Naturally, contradictions will exist, opinions will differ, and approaches will vary.
But that doesn't mean one project has to be inherently better than another. They're simply different approaches to the same general subject, each with its own priorities and philosophy.
We should be able to disagree without turning everything into a competition.

# So here's what I'm going to do
Nathan Reed, alongside me and several other moderators from this server, will be moving to a new website that Nathan and I have developed.
Our goal is to preserve the original values of Buildwatch: objective testing, transparent results, fair rankings, and honest communication with users.
I don't want to keep telling users that we're getting close to 90% when the actual results don't support that claim. We are not there yet, and we might not be there anytime soon.
Artificially inflating rankings or relying on undisclosed techniques to make builds appear better than they actually are is not something that deserves recognition.

# I apologize
• To Traizer, for leaving the project, even though I've repeatedly raised my concerns about what I believe to be unfair and biased decisions and I've warned him that I will have to leave if he continues.
• To the developers whose builds I tried adding to the website (Bogdy, Vodka, Luna, OceanPort, and others whose builds I've tested), only for my commits to be reverted by Traizer.
• To the Buildwatch community, for all the confusion and mess surrounding this situation.
• And to me, for trusting Traizer and transferring him the ownership of the server because he was "insecure" (I have too much faith in humanity).

# Our new project actiVIty is now available!
We're moving forward with the same principles Buildwatch was originally built around, without compromising on transparency or fairness.
You can join us if you want to.
Discord: https://discord.gg/V3PH3NQwAy
Website: https://activity.wtf/?v=2
`;

const access = `
We currently have no further information to share regarding Buildwatch's situation. The only thing we can confirm is that, since we were responsible for providing the hosting, we have reclaimed the servers.
Buildwatch will most likely return online once Traizer sets up a new hosting environment.
`;

export const notes: Record<NoteKey, { title: string; body: string }> = {
	happened: { title: 'What happened to BuildWatch?', body: happened },
	access: { title: 'How can I access BuildWatch?', body: access }
};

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
