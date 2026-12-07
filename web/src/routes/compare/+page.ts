import { api, type BuildDetail } from '#lib/api.js';
import type { PageLoad } from './$types';

export const load: PageLoad = async ({ fetch, url, parent }) => {
	const { overview } = await parent();
	const list = overview?.builds ?? [];
	const a = url.searchParams.get('a') ?? list[0]?.id ?? null;
	const b = url.searchParams.get('b') ?? list.find((x) => x.id !== a)?.id ?? null;
	const get = (id: string | null) => (id ? api<BuildDetail>(fetch, `/builds/${encodeURIComponent(id)}`).catch(() => null) : Promise.resolve(null));
	const [left, right] = await Promise.all([get(a), get(b)]);
	return { a, b, left, right };
};
