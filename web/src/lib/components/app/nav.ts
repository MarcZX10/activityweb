import HomeIcon from '@lucide/svelte/icons/house';
import ListIcon from '@lucide/svelte/icons/list-ordered';
import ActivityIcon from '@lucide/svelte/icons/activity';
import ColumnsIcon from '@lucide/svelte/icons/columns-2';
import GaugeIcon from '@lucide/svelte/icons/gauge';
import ScaleIcon from '@lucide/svelte/icons/scale';
import SettingsIcon from '@lucide/svelte/icons/settings';

export const home = { href: '/', label: 'Overview', icon: HomeIcon };

/** Top navigation, in reading order. */
export const nav = [
	{ href: '/builds', label: 'Builds', icon: ListIcon },
	{ href: '/activity', label: 'Activity', icon: ActivityIcon },
	{ href: '/compare', label: 'Compare', icon: ColumnsIcon },
	{ href: '/estimate', label: 'Estimate', icon: GaugeIcon },
	{ href: '/method', label: 'Method', icon: ScaleIcon }
];

export const settingsNav = { href: '/settings', label: 'Settings', icon: SettingsIcon };

export const allPages = [home, ...nav.map((n) => (n.href === '/method' ? { ...n, label: 'How scoring works' } : n)), settingsNav];

export function isActive(path: string, href: string) {
	return href === '/' ? path === '/' : path === href || path.startsWith(href + '/');
}
