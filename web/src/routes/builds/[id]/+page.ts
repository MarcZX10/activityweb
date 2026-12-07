import { error } from '@sveltejs/kit';
import { api, ApiError, type BuildDetail } from '#lib/api.js';
import type { PageLoad } from './$types';

export const load: PageLoad = async ({ fetch, params }) => {
	try {
		return { build: await api<BuildDetail>(fetch, `/builds/${encodeURIComponent(params.id)}`) };
	} catch (e) {
		error(e instanceof ApiError && e.status ? e.status : 500, (e as Error).message);
	}
};
