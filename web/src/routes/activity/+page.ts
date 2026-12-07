import { api, type ActivityPage } from '#lib/api.js';
import type { PageLoad } from './$types';

export const load: PageLoad = async ({ fetch, url }) => {
	const params = new URLSearchParams();
	for (const k of ['build', 'kind']) {
		const v = url.searchParams.get(k);
		if (v) params.set(k, v);
	}
	params.set('limit', '50');
	try {
		return { page: await api<ActivityPage>(fetch, `/activity?${params}`), error: null };
	} catch (e) {
		return { page: null, error: (e as Error).message };
	}
};
