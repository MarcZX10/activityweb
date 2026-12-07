import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import tailwindcss from '@tailwindcss/vite';
import { defineConfig } from 'vite';
import { fileURLToPath } from 'node:url';

const preview = process.env.PREVIEW === '1';

export default defineConfig({
	plugins: [
		tailwindcss(),
		sveltekit({
			compilerOptions: {
				runes: ({ filename }) =>
					filename.split(/[/\\]/).includes('node_modules') ? undefined : true
			},
			// Static build: the Rust server (server/) serves it and the /api routes from one binary.
			// PREVIEW=1 makes a self-contained copy (hash routing, data snapshot) for static hosting.
			adapter: preview
				? adapter({ pages: 'build-preview', assets: 'build-preview', fallback: undefined })
				: adapter({ fallback: 'index.html' }),
			paths: { relative: true },
			// The preview host reserves names starting with _ ; use a plain folder name there.
			appDir: preview ? 'app' : '_app',
			router: { type: preview ? 'hash' : 'pathname' }
		})
	],
	resolve: preview
		? { alias: [{ find: '#lib/page-options.js', replacement: fileURLToPath(new URL('./src/lib/page-options.preview.ts', import.meta.url)) }] }
		: undefined,
	define: { __PREVIEW__: JSON.stringify(preview) },
	server: {
		proxy: { '/api': 'http://127.0.0.1:8080' }
	}
});
