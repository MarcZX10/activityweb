import { api, type Overview } from '#lib/api.js';
import type { LayoutLoad } from './$types';

export * from '#lib/page-options.js';

export const load: LayoutLoad = async ({ fetch, depends }) => {
	depends('app:overview');
	try {
		return { overview: await api<Overview>(fetch, '/overview'), overviewError: null };
	} catch (e) {
		return { overview: null, overviewError: (e as Error).message };
	}
};
