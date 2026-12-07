const nf = new Intl.NumberFormat('en-US');

export function num(n: number | null | undefined, digits = 0): string {
	if (n === null || n === undefined || Number.isNaN(n)) return '–';
	return digits ? n.toFixed(digits) : nf.format(Math.round(n));
}

export function fps(n: number | null | undefined): string {
	if (n === null || n === undefined) return 'Not measured';
	return `${Number.isInteger(n) ? n : n.toFixed(1)} FPS`;
}

export function pct(n: number | null | undefined): string {
	if (n === null || n === undefined) return 'Not measured';
	return `${Math.round(n)}%`;
}

const units: [Intl.RelativeTimeFormatUnit, number][] = [
	['year', 31536000],
	['month', 2592000],
	['week', 604800],
	['day', 86400],
	['hour', 3600],
	['minute', 60]
];
const rtf = new Intl.RelativeTimeFormat('en', { numeric: 'auto' });

export function ago(iso: string | null | undefined, now = Date.now()): string {
	if (!iso) return 'never';
	const secs = Math.round((new Date(iso).getTime() - now) / 1000);
	for (const [unit, s] of units) {
		if (Math.abs(secs) >= s) return rtf.format(Math.round(secs / s), unit);
	}
	return 'just now';
}

export function date(iso: string | null | undefined, withTime = false): string {
	if (!iso) return '–';
	return new Date(iso).toLocaleString('en-GB', {
		day: 'numeric',
		month: 'short',
		year: 'numeric',
		...(withTime ? { hour: '2-digit', minute: '2-digit' } : {})
	});
}

export function vendorLabel(v: string[]): string {
	return v.map((x) => (x === 'nvidia' ? 'NVIDIA' : x === 'amd' ? 'AMD' : x)).join(' + ');
}

export function osLabel(os: string): string {
	return os === 'windows' ? 'Windows' : os === 'linux' ? 'Linux' : os;
}

export function confidenceLabel(c: string | undefined): string {
	return c === 'high' ? 'High confidence' : c === 'medium' ? 'Medium confidence' : 'Low confidence';
}

export function basisLabel(b: string | null): string {
	return b === 'measured' ? 'Measured' : b === 'rated' ? 'Tester rating' : b === 'reported' ? 'Reported' : 'Not measured';
}

export function initials(name: string): string {
	return name.replace(/[^A-Za-z0-9 ]/g, ' ').trim().charAt(0).toUpperCase() || '?';
}

/** Candidate icon URLs for a build, best first: its own repository icon, then the repo owner's GitHub avatar. */
export function buildIcons(b: { avatarUrl?: string | null; repoUrl?: string | null }): string[] {
	const out: string[] = [];
	if (b.avatarUrl && /^(https?:|\.\/|\/)/.test(b.avatarUrl)) out.push(b.avatarUrl);
	const gh = b.repoUrl?.match(/^https:\/\/github\.com\/([^/]+)/);
	if (gh) {
		const owner = `https://avatars.githubusercontent.com/${gh[1]}?s=96`;
		if (!out.includes(owner)) out.push(owner);
	}
	return out;
}
