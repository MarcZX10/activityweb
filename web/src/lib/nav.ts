import { goto } from '$app/navigation';

/** Navigate to an app path. The static preview build routes on the hash (#/path). */
export function navigate(path: string, opts: { reset?: boolean } = {}) {
	if (__PREVIEW__) {
		location.hash = '#' + path;
		return Promise.resolve();
	}
	return goto(path, opts);
}
