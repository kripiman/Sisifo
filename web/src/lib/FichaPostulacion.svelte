<script lang="ts">
	import { untrack } from 'svelte';
	import { updatePostulacion, type Listing } from './api.ts';
	import { fichas, olvidarGuardado, type Ficha } from './borradores.ts';
	import { espera } from './espera.svelte.ts';
	import { isoALocalInput } from './format.ts';
	import { textos } from './i18n/idioma.svelte.ts';

	interface Props {
		oferta: Listing;
		onSaved: (
			id: number,
			datos: Pick<Listing, 'cv_version' | 'carta' | 'contacto' | 'entrevista_at'>
		) => void;
	}

	let { oferta, onSaved }: Props = $props();

	const { detalle, comun } = $derived(textos());
	const t = $derived(detalle.ficha);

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

	function cambios(): Partial<Ficha> {
		const c: Partial<Ficha> = {};
		if (cv.trim() !== savedCv) c.cv = cv;
		if (carta !== savedCarta) c.carta = carta;
		if (contacto.trim() !== savedContacto) c.contacto = contacto;
		if (entrevista !== savedEntrevista) c.entrevista = entrevista;
		return c;
	}
	const dirty = $derived(Object.keys(cambios()).length > 0);

	let fichaId: number | null = null;

	// Otra oferta: reinicia todo y repone su borrador. Misma oferta (llega el detalle completo o se
	// acaba de guardar): actualiza cada campo salvo los que tienen cambios sin guardar, y no toca el
	// aviso "Guardado".
	$effect(() => {
		const nextCv = oferta.cv_version ?? '';
		const nextCarta = oferta.carta;
		const nextContacto = oferta.contacto ?? '';
		const nextEntrevista = isoALocalInput(oferta.entrevista_at);
		const id = oferta.id;
		untrack(() => {
			const otraOferta = id !== fichaId;
			const borrador = otraOferta ? fichas.get(id) : undefined;
			if (otraOferta || cv.trim() === savedCv) cv = borrador?.cv ?? nextCv;
			if (otraOferta || carta === savedCarta) carta = borrador?.carta ?? nextCarta;
			if (otraOferta || contacto.trim() === savedContacto)
				contacto = borrador?.contacto ?? nextContacto;
			if (otraOferta || entrevista === savedEntrevista)
				entrevista = borrador?.entrevista ?? nextEntrevista;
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

	function anotar(id: number): void {
		const c = cambios();
		if (Object.keys(c).length > 0) fichas.set(id, c);
		else fichas.delete(id);
	}

	function alEscribir(): void {
		// Dos guardados a la vez pueden llegar en desorden y dejar el más viejo.
		if (estado !== 'guardando') {
			estado = 'idle';
			anotar(oferta.id);
		} else {
			// Aún no se sabe contra qué comparar: volver al valor anterior también es un cambio.
			fichas.set(oferta.id, { cv, carta, contacto, entrevista });
		}
	}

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
			await espera.seguir(updatePostulacion(id, datos));
			if (fichaId === id) {
				if (cv.trim() === cvLimpio) cv = cvLimpio;
				if (contacto.trim() === contactoLimpio) contacto = contactoLimpio;
				savedCv = cvLimpio;
				savedCarta = datos.carta;
				savedContacto = contactoLimpio;
				savedEntrevista = datos.entrevista_at ?? '';
				estado = 'guardado';
				// Lo escrito durante la espera es otro borrador.
				anotar(id);
			} else {
				const entrevistaGuardada = datos.entrevista_at ?? '';
				olvidarGuardado(id, {
					cv: cvLimpio,
					carta: datos.carta,
					contacto: contactoLimpio,
					entrevista: entrevistaGuardada
				});
			}
			onSaved(id, datos);
		} catch (err: unknown) {
			estado = 'error';
			const texto = err instanceof Error ? err.message : t.sinGuardar;
			mensaje = fichaId === id ? texto : `${title}: ${texto}`;
			if (fichaId === id) anotar(id);
		}
	}
</script>

<form class="ficha" onsubmit={guardar} oninput={alEscribir} onchange={alEscribir}>
	<div class="campo">
		<label for="post-cv">{t.cv}</label>
		<input id="post-cv" class="input" type="text" maxlength="200" bind:value={cv} />
	</div>
	<div class="campo">
		<label for="post-contacto">{t.contacto}</label>
		<input id="post-contacto" class="input" type="text" maxlength="200" bind:value={contacto} />
	</div>
	<div class="campo">
		<label for="post-entrevista">{t.entrevista}</label>
		<input id="post-entrevista" class="input" type="datetime-local" bind:value={entrevista} />
	</div>
	<div class="campo campo-check">
		<input id="post-carta" type="checkbox" bind:checked={carta} />
		<label for="post-carta">{t.envieCarta}</label>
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
			{estado === 'guardando' ? comun.guardando : t.guardar}
		</button>
		{#if estado === 'guardado'}
			<span class="ok" role="status">{detalle.guardado}</span>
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
