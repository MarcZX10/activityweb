import { api } from '#lib/api.js';
import type { Model } from '#lib/estimator.js';
import type { PageLoad } from './$types';

export const load: PageLoad = async ({ fetch }) => {
	try {
		return { model: await api<Model>(fetch, '/estimator'), error: null };
	} catch (e) {
		return { model: null, error: (e as Error).message };
	}
};
