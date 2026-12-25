import type { AgenteTexto } from './agentes.ts';
import { bytes } from './asistenteApi.ts';
import {
	fetchCarta,
	guardarCarta,
	MAX_CARTA_BYTES,
	proponerCarta,
	type EstadoCarta,
	type OfertaCarta
} from './cartaApi.ts';
import { textos } from './i18n/idioma.svelte.ts';

const mensaje = (err: unknown, porDefecto: string): string =>
	err instanceof Error ? err.message : porDefecto;

interface Redaccion {
	cuerpo: string;
	/** Lo que la persona debe revisar. */
	avisos: string[];
	/** El proveedor por API que la redactó. */
	ia: string | null;
}

/**
 * Con getters y no `$derived`: vive más que el componente que la crea, y Svelte deja quietos los
 * derivados de un componente destruido.
 */
export class Carta {
	readonly oferta: OfertaCarta;
	cuerpo = $state('');
	conRut = $state(false);
	ocupada = $state<'redactar' | 'guardar' | null>(null);
	avisos = $state<string[]>([]);
	ia = $state<string | null>(null);
	error = $state<string | null>(null);
	/** Lo guardado; `null` hasta la primera lectura. */
	#estado = $state.raw<EstadoCarta | null>(null);
	/** La carta completa que se leyó trae el RUT. */
	#leidaConRut = $state(false);
	/** Lo que reemplazó cada redacción desde el último guardado. */
	#previas = $state.raw<Redaccion[]>([]);
	#lectura = 0;

	constructor(oferta: OfertaCarta) {
		this.oferta = oferta;
	}

	get cargada(): boolean {
		return this.#estado !== null;
	}

	get hayGuardada(): boolean {
		return Boolean(this.#estado?.cuerpo);
	}

	get hayCambios(): boolean {
		return this.#estado !== null && this.cuerpo.trim() !== this.#estado.cuerpo;
	}

	/** La carta con los datos reales, solo si corresponde al texto que se ve. */
	get completa(): string | null {
		return this.hayCambios ? null : (this.#estado?.completa ?? null);
	}

	/** `completa` ya refleja la casilla del RUT. */
	get alDia(): boolean {
		return this.conRut === this.#leidaConRut;
	}

	get faltantes(): string[] {
		return this.#estado?.faltantes ?? [];
	}

	get sinNombre(): boolean {
		return this.faltantes.includes('nombre');
	}

	get hayRut(): boolean {
		return this.#estado?.rut ?? false;
	}

	get larga(): boolean {
		return bytes(this.cuerpo.trim()) > MAX_CARTA_BYTES;
	}

	get puedeDeshacer(): boolean {
		return this.#previas.length > 0;
	}

	leer = async (): Promise<void> => {
		const lectura = ++this.#lectura;
		const { conRut } = this;
		// Un error de redactar o guardar sigue a la vista: esta lectura pudo empezar por su causa.
		if (!this.ocupada) this.error = null;
		try {
			const estado = await fetchCarta(this.oferta, conRut);
			if (lectura !== this.#lectura) return;
			// Lo escrito sin guardar se conserva: la carta pudo cambiar en otro equipo.
			if (!this.hayCambios) this.cuerpo = estado.cuerpo;
			this.#estado = estado;
			this.#leidaConRut = conRut;
		} catch (err: unknown) {
			if (lectura !== this.#lectura) return;
			// Con la casilla apagada no puede quedar a la vista una carta que trae el RUT.
			if (this.#leidaConRut && this.#estado) this.#estado = { ...this.#estado, completa: null };
			this.conRut = false;
			this.#leidaConRut = false;
			this.error = mensaje(err, textos().postular.carta.sinCargar);
		}
	};

	/** `antes`: guarda los datos del panel, porque el servidor oculta con lo guardado. */
	redactar = async (agente: AgenteTexto, antes?: () => Promise<void>): Promise<void> => {
		if (this.ocupada) return;
		this.ocupada = 'redactar';
		this.error = null;
		try {
			await antes?.();
			const propuesta = await proponerCarta(this.oferta, agente);
			const { cuerpo, avisos, ia } = this;
			if (cuerpo.trim()) this.#previas = [...this.#previas, { cuerpo, avisos, ia }];
			this.#mostrar(propuesta);
		} catch (err: unknown) {
			this.error = mensaje(err, textos().postular.carta.sinRedactar);
		} finally {
			this.ocupada = null;
		}
	};

	deshacer = (): void => {
		const previa = this.#previas.at(-1);
		if (!previa || this.ocupada) return;
		this.#previas = this.#previas.slice(0, -1);
		this.#mostrar(previa);
	};

	guardar = async (): Promise<void> => {
		if (this.ocupada || !this.hayCambios || this.larga) return;
		this.ocupada = 'guardar';
		this.error = null;
		try {
			const estado = await guardarCarta(this.oferta, this.cuerpo.trim());
			this.#lectura += 1;
			this.#estado = estado;
			this.#leidaConRut = false;
			this.#previas = [];
			this.#mostrar({ cuerpo: estado.cuerpo, avisos: [], ia: null });
		} catch (err: unknown) {
			this.error = mensaje(err, textos().postular.carta.sinGuardar);
			return;
		} finally {
			this.ocupada = null;
		}
		if (this.conRut) await this.leer();
	};

	#mostrar({ cuerpo, avisos, ia }: Redaccion): void {
		this.cuerpo = cuerpo;
		this.avisos = avisos;
		this.ia = ia;
	}
}

/** Por oferta, mientras la página viva: cerrar el detalle no pierde un borrador sin guardar. */
const cartas = new Map<OfertaCarta, Carta>();

/** Ofertas con una carta escrita y sin guardar; `null` es la carta base. */
export function cartasSinGuardar(): OfertaCarta[] {
	return [...cartas].filter(([, carta]) => carta.hayCambios).map(([oferta]) => oferta);
}

export function cartaDe(oferta: OfertaCarta): Carta {
	let carta = cartas.get(oferta);
	if (!carta) {
		carta = new Carta(oferta);
		cartas.set(oferta, carta);
	}
	return carta;
}
