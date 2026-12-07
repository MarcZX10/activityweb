import { api, type Overview } from '#lib/api.js';
import type { LayoutLoad } from './$types';

// Static SPA: the Rust server serves the build and the API from one origin.
export const ssr = false;
export const prerender = false;

export const load: LayoutLoad = async ({ fetch, depends }) => {
	depends('app:overview');
	try {
		return { overview: await api<Overview>(fetch, '/overview'), overviewError: null };
	} catch (e) {
		return { overview: null, overviewError: (e as Error).message };
	}
};
