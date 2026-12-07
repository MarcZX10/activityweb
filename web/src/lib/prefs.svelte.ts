// Visitor preferences, remembered in this browser.
export type RaceLayout = 'expanded' | 'compact';

const KEY = 'activity:race-layout';

function load(): RaceLayout {
	try {
		const v = globalThis.localStorage?.getItem(KEY);
		return v === 'compact' ? 'compact' : 'expanded';
	} catch {
		return 'expanded';
	}
}

class Prefs {
	#race = $state<RaceLayout>('expanded');
	constructor() {
		if (typeof window !== 'undefined') this.#race = load();
	}
	get raceLayout() {
		return this.#race;
	}
	set raceLayout(v: RaceLayout) {
		this.#race = v;
		try {
			globalThis.localStorage?.setItem(KEY, v);
		} catch {
			/* storage blocked: keep it for this visit only */
		}
	}
}

export const prefs = new Prefs();
