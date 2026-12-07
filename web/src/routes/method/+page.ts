import { api, type Method } from '#lib/api.js';
import type { PageLoad } from './$types';

export const load: PageLoad = async ({ fetch }) => {
	try {
		return { method: await api<Method>(fetch, '/method'), error: null };
	} catch (e) {
		return { method: null, error: (e as Error).message };
	}
};
