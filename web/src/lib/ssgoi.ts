import type { SsgoiConfig } from '@ssgoi/svelte';
import { axis } from '@ssgoi/svelte/view-transitions';

const TRUNK_ROUTES = ['/nuevas', '/en-viaje', '/cerradas', '/todas', '/filtradas'] as const;

export const SSGOI_CONFIG: SsgoiConfig = {
	scrollLock: false,
	transitions: [
		{
			ordered: TRUNK_ROUTES,
			transition: axis({ type: 'x' }),
			preserveScroll: 'shared'
		}
	]
};
