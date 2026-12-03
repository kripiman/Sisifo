import { isTauri } from '@tauri-apps/api/core';
import { openUrl } from '@tauri-apps/plugin-opener';

export function abrirExterno(e: MouseEvent, url: string): void {
	if (!isTauri()) return;
	e.preventDefault();
	openUrl(url).catch((err: unknown) => console.error('abrirExterno', err));
}
