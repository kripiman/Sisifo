<script lang="ts">
	import { untrack } from 'svelte';
	import { updatePostulacion, type Listing } from './api.ts';
	import { isoALocalInput } from './format.ts';

	interface Props {
		oferta: Listing;
		onSaved: (datos: Pick<Listing, 'cv_version' | 'carta' | 'contacto' | 'entrevista_at'>) => void;
	}

	let { oferta, onSaved }: Props = $props();

	let cv = $state('');
	let carta = $state(false);
	let contacto = $state('');
	let entrevista = $state('');
	let estado = $state<'idle' | 'guardando' | 'guardado' | 'error'>('idle');
	let mensaje = $state('');

	// Solo al cambiar de oferta: guardar actualiza `oferta` y no debe pisar el estado "Guardado".
	$effect(() => {
		void oferta.id;
		untrack(() => {
			cv = oferta.cv_version ?? '';
			carta = oferta.carta;
			contacto = oferta.contacto ?? '';
			entrevista = isoALocalInput(oferta.entrevista_at);
			estado = 'idle';
			mensaje = '';
		});
	});

	async function guardar(event: SubmitEvent): Promise<void> {
		event.preventDefault();
		estado = 'guardando';
		const datos = {
			cv_version: cv.trim() || null,
			carta,
			contacto: contacto.trim() || null,
			entrevista_at: entrevista || null
		};
		try {
			await updatePostulacion(oferta.id, datos);
			estado = 'guardado';
			onSaved(datos);
		} catch (err: unknown) {
			estado = 'error';
			mensaje = err instanceof Error ? err.message : 'No se pudo guardar la postulación';
		}
	}
</script>

<form class="ficha" onsubmit={guardar} oninput={() => (estado = 'idle')}>
	<div class="campo">
		<label for="post-cv">Versión de CV</label>
		<input id="post-cv" type="text" maxlength="200" bind:value={cv} />
	</div>
	<div class="campo">
		<label for="post-contacto">Contacto</label>
		<input id="post-contacto" type="text" maxlength="200" bind:value={contacto} />
	</div>
	<div class="campo">
		<label for="post-entrevista">Entrevista</label>
		<input id="post-entrevista" type="datetime-local" bind:value={entrevista} />
	</div>
	<div class="campo campo-check">
		<input id="post-carta" type="checkbox" bind:checked={carta} />
		<label for="post-carta">Envié carta de presentación</label>
	</div>
	<div class="acciones">
		<button type="submit" class="guardar" disabled={estado === 'guardando'}>
			{estado === 'guardando' ? 'Guardando...' : 'Guardar postulación'}
		</button>
		{#if estado === 'guardado'}
			<span class="ok" role="status">Guardado</span>
		{:else if estado === 'error'}
			<span class="fallo" role="alert">{mensaje}</span>
		{/if}
	</div>
</form>

<style>
	.ficha {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 0.85rem 1.25rem;
		padding: 1rem 1.1rem;
		background: var(--bg);
		border: 1px solid var(--border);
		border-radius: var(--radius);
	}

	.campo {
		display: flex;
		flex-direction: column;
		gap: 0.3rem;
		min-width: 0;
	}

	.campo label {
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--text-muted);
	}

	.campo input[type='text'],
	.campo input[type='datetime-local'] {
		inline-size: 100%;
		padding: 0.5rem 0.7rem;
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius-sm);
		font: inherit;
		font-size: var(--text-sm);
		color: var(--text);
		transition: border-color var(--dur-1) ease;
	}

	.campo input:hover {
		border-color: var(--border-strong);
	}

	.campo-check {
		flex-direction: row;
		align-items: center;
		gap: 0.55rem;
		align-self: end;
		min-block-size: 2.4rem;
	}

	.campo-check input {
		inline-size: 1.1rem;
		block-size: 1.1rem;
		flex: none;
	}

	.campo-check label {
		font-size: var(--text-sm);
		font-weight: 500;
		color: var(--text);
	}

	.acciones {
		grid-column: 1 / -1;
		display: flex;
		align-items: center;
		flex-wrap: wrap;
		gap: 0.75rem;
	}

	.guardar {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		padding: 0.45rem 0.95rem;
		border-radius: var(--radius-pill);
		background: var(--action-bg);
		border: 1px solid transparent;
		color: var(--action-fg);
		font-size: var(--text-sm);
		font-weight: 700;
		line-height: 1.2;
		cursor: pointer;
		transition:
			background-color var(--dur-1) ease,
			opacity var(--dur-1) ease;
	}

	.guardar:hover:not(:disabled) {
		background: color-mix(in oklch, var(--action-bg) 88%, var(--surface));
	}

	.guardar:disabled {
		opacity: 0.55;
		cursor: wait;
	}

	.ok {
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--postulada-fg);
	}

	.fallo {
		padding: 0.3rem 0.65rem;
		background: var(--risk-bg);
		border: 1px solid var(--risk-border);
		border-radius: var(--radius-sm);
		font-size: var(--text-xs);
		color: var(--risk-fg);
		overflow-wrap: anywhere;
	}

	@media (prefers-reduced-motion: no-preference) {
		.guardar:active:not(:disabled) {
			scale: 0.97;
		}
	}

	@media (max-width: 480px) {
		.ficha {
			grid-template-columns: 1fr;
			padding: 0.85rem 0.95rem;
		}
	}

	@media (pointer: coarse) {
		.guardar {
			min-block-size: 2.75rem;
		}

		.campo input[type='text'],
		.campo input[type='datetime-local'] {
			min-block-size: 2.75rem;
		}
	}
</style>
