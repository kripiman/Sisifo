import type { MultiAnimation, SsgoiConfig } from '@ssgoi/svelte';
import { axis, fade, spring } from '@ssgoi/svelte/view-transitions';

export const TRUNK_ROUTES = [
	'/nuevas',
	'/en-viaje',
	'/cerradas',
	'/todas',
	'/filtradas'
] as const;

// Críticamente amortiguado (~190ms) para mantener el cambio de vista en escritorio <=220ms.
const DESKTOP_FADE_SPRING = spring({
	stiffness: 1200,
	damping: 70,
	restDelta: 0.01,
	restSpeed: 0.1
});

function applyDesktopFade({ animation }: { animation: MultiAnimation<'out' | 'in'> }): void {
	animation.startAt = [0, 0];
	animation.set({ integrator: DESKTOP_FADE_SPRING });
	for (const track of animation.select('out').getMotionTracks()) {
		track.element.style.pointerEvents = 'none';
	}
}

export const SSGOI_REDUCED_CONFIG: SsgoiConfig = {
	scrollLock: false,
	transitions: []
};

const SSGOI_MOBILE_CONFIG: SsgoiConfig = {
	scrollLock: false,
	transitions: [
		{
			ordered: TRUNK_ROUTES,
			transition: axis({ type: 'x', variant: 'snappy' }),
			preserveScroll: 'shared'
		}
	]
};

const SSGOI_DESKTOP_CONFIG: SsgoiConfig = {
	scrollLock: false,
	transitions: [
		{
			ordered: TRUNK_ROUTES,
			transition: fade({}, { override: { forward: applyDesktopFade, backward: applyDesktopFade } }),
			preserveScroll: 'shared'
		}
	]
};

export function resolveSsgoiConfig(): SsgoiConfig {
	if (typeof window === 'undefined' || typeof window.matchMedia !== 'function') {
		return SSGOI_REDUCED_CONFIG;
	}
	if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
		return SSGOI_REDUCED_CONFIG;
	}
	const isCoarseOrNarrow = window.matchMedia('(pointer: coarse), (max-width: 600px)').matches;
	return isCoarseOrNarrow ? SSGOI_MOBILE_CONFIG : SSGOI_DESKTOP_CONFIG;
}
