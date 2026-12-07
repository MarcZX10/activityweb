// Motion helpers that obey ncf-mesh motion rules (knowledge/06-motion.md):
// only opacity/transform, ease-out, one page-load reveal up to 600 ms, nothing loops,
// and prefers-reduced-motion turns all of it off.
import { animate, stagger } from 'motion';
import { gsap } from 'gsap';
import { MOTION, reducedMotion } from '#lib/ncf-mesh/mesh.js';

/** Page-load reveal: children with [data-reveal] rise 8px and fade in, staggered, 600 ms max in total. */
export function reveal(node: HTMLElement) {
	if (reducedMotion()) return;
	const items = node.querySelectorAll<HTMLElement>('[data-reveal]');
	if (!items.length) return;
	const n = Math.min(items.length, 8);
	const each = Math.min(0.04, 0.3 / n);
	animate(
		items,
		{ opacity: [0, 1], transform: ['translateY(8px)', 'translateY(0)'] },
		{ duration: MOTION.slow / 1000, ease: [...MOTION.easeOut], delay: stagger(each) }
	);
}

/**
 * One-time number reveal (GSAP) for big stat figures. The real value is in the DOM from the
 * start for screen readers (aria-label); the visible text counts up once, at most 600 ms.
 */
export function countUp(node: HTMLElement, value: number | null) {
	if (value === null || reducedMotion()) return;
	node.setAttribute('aria-label', String(value));
	const obj = { v: 0 };
	const tween = gsap.to(obj, {
		v: value,
		duration: 0.6,
		ease: 'power3.out',
		onUpdate: () => {
			node.textContent = String(Math.round(obj.v));
		}
	});
	return { destroy: () => tween.kill() };
}
