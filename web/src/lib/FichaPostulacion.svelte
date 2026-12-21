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
	let savedCv = $state('');
	let savedCarta = $state(false);
	let savedContacto = $state('');
	let savedEntrevista = $state('');
	let estado = $state<'idle' | 'guardando' | 'guardado' | 'error'>('idle');
	let mensaje = $state('');

	const dirty = $derived(
		cv.trim() !== savedCv ||
			carta !== savedCarta ||
			contacto.trim() !== savedContacto ||
			entrevista !== savedEntrevista
	);

	let fichaId: number | null = null;

	// Otra oferta: reinicia todo. Misma oferta (llega el detalle completo o se acaba de guardar):
	// copia los datos solo si no hay cambios sin guardar y no toca el aviso "Guardado".
	$effect(() => {
		const nextCv = oferta.cv_version ?? '';
		const nextCarta = oferta.carta;
		const nextContacto = oferta.contacto ?? '';
		const nextEntrevista = isoALocalInput(oferta.entrevista_at);
		const id = oferta.id;
		untrack(() => {
			const otraOferta = id !== fichaId;
			if (!otraOferta && dirty) return;
			fichaId = id;
			cv = nextCv;
			carta = nextCarta;
			contacto = nextContacto;
			entrevista = nextEntrevista;
			savedCv = nextCv.trim();
			savedCarta = nextCarta;
			savedContacto = nextContacto.trim();
			savedEntrevista = nextEntrevista;
			estado = 'idle';
			mensaje = '';
		});
	});

	async function guardar(event: SubmitEvent): Promise<void> {
		event.preventDefault();
		if (!dirty || estado === 'guardando') return;
		estado = 'guardando';
		const cvLimpio = cv.trim();
		const contactoLimpio = contacto.trim();
		const datos = {
			cv_version: cvLimpio || null,
			carta,
			contacto: contactoLimpio || null,
			entrevista_at: entrevista || null
		};
		try {
			await updatePostulacion(oferta.id, datos);
			cv = cvLimpio;
			contacto = contactoLimpio;
			savedCv = cvLimpio;
			savedCarta = carta;
			savedContacto = contactoLimpio;
			savedEntrevista = entrevista;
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
		<input id="post-cv" class="input" type="text" maxlength="200" bind:value={cv} />
	</div>
	<div class="campo">
		<label for="post-contacto">Contacto</label>
		<input id="post-contacto" class="input" type="text" maxlength="200" bind:value={contacto} />
	</div>
	<div class="campo">
		<label for="post-entrevista">Entrevista</label>
		<input id="post-entrevista" class="input" type="datetime-local" bind:value={entrevista} />
	</div>
	<div class="campo campo-check">
		<input id="post-carta" type="checkbox" bind:checked={carta} />
		<label for="post-carta">Envié carta de presentación</label>
	</div>
	<div class="acciones">
		<button
			type="submit"
			class="btn"
			class:btn-primary={dirty}
			class:btn-secondary={!dirty}
			disabled={estado === 'guardando' || !dirty}
			aria-busy={estado === 'guardando'}
		>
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
		gap: 0.75rem 1rem;
		min-width: 0;
	}

	.campo {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		min-width: 0;
	}

	.campo label {
		font-size: var(--text-sm);
		font-weight: 500;
	}

	.campo .input {
		min-width: 0;
		max-inline-size: 100%;
	}

	.campo-check {
		flex-direction: row;
		align-items: center;
		gap: 0.5rem;
		align-self: end;
		min-block-size: var(--control-h);
	}

	.campo-check input {
		inline-size: 1rem;
		block-size: 1rem;
		flex: none;
	}

	.acciones {
		grid-column: 1 / -1;
		display: flex;
		align-items: center;
		flex-wrap: wrap;
		gap: 0.75rem;
	}

	.ok {
		font-size: var(--text-xs);
		color: var(--text-muted);
	}

	.fallo {
		padding: 0.25rem 0.5rem;
		background: var(--risk-bg);
		border: 1px solid var(--risk-border);
		border-radius: var(--radius-sm);
		font-size: var(--text-xs);
		color: var(--risk-fg);
		overflow-wrap: anywhere;
	}

	@media (max-width: 480px) {
		.ficha {
			grid-template-columns: 1fr;
		}
	}
</style>
