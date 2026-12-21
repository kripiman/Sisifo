<script lang="ts">
	import { untrack } from 'svelte';
	import { updatePostulacion, type Listing } from './api.ts';
	import { isoALocalInput } from './format.ts';

	interface Props {
		oferta: Listing;
		onSaved: (
			id: number,
			datos: Pick<Listing, 'cv_version' | 'carta' | 'contacto' | 'entrevista_at'>
		) => void;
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
	// actualiza cada campo salvo los que tienen cambios sin guardar, y no toca el aviso "Guardado".
	$effect(() => {
		const nextCv = oferta.cv_version ?? '';
		const nextCarta = oferta.carta;
		const nextContacto = oferta.contacto ?? '';
		const nextEntrevista = isoALocalInput(oferta.entrevista_at);
		const id = oferta.id;
		untrack(() => {
			const otraOferta = id !== fichaId;
			if (otraOferta || cv.trim() === savedCv) cv = nextCv;
			if (otraOferta || carta === savedCarta) carta = nextCarta;
			if (otraOferta || contacto.trim() === savedContacto) contacto = nextContacto;
			if (otraOferta || entrevista === savedEntrevista) entrevista = nextEntrevista;
			savedCv = nextCv.trim();
			savedCarta = nextCarta;
			savedContacto = nextContacto.trim();
			savedEntrevista = nextEntrevista;
			if (!otraOferta) return;
			fichaId = id;
			estado = 'idle';
			mensaje = '';
		});
	});

	async function guardar(event: SubmitEvent): Promise<void> {
		event.preventDefault();
		if (!dirty || estado === 'guardando') return;
		estado = 'guardando';
		// `oferta` cambia si se abre otra durante la espera.
		const { id, title } = oferta;
		const cvLimpio = cv.trim();
		const contactoLimpio = contacto.trim();
		const datos = {
			cv_version: cvLimpio || null,
			carta,
			contacto: contactoLimpio || null,
			entrevista_at: entrevista || null
		};
		try {
			await updatePostulacion(id, datos);
			if (fichaId === id) {
				if (cv.trim() === cvLimpio) cv = cvLimpio;
				if (contacto.trim() === contactoLimpio) contacto = contactoLimpio;
				savedCv = cvLimpio;
				savedCarta = datos.carta;
				savedContacto = contactoLimpio;
				savedEntrevista = datos.entrevista_at ?? '';
				estado = 'guardado';
			}
			onSaved(id, datos);
		} catch (err: unknown) {
			estado = 'error';
			const texto = err instanceof Error ? err.message : 'No se pudo guardar la postulación';
			mensaje = fichaId === id ? texto : `${title}: ${texto}`;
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
			{estado === 'guardando' ? 'Guardando…' : 'Guardar postulación'}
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
