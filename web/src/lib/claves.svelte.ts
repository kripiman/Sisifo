import { fetchAjustes, guardarAjustes, probarTelegram, type Ajuste, type Ajustes } from './api.ts';
import {
	errorDeClave,
	ordenAlFinal,
	ordenPrimero,
	valorAlQuitar,
	variableClave,
	variableModelo
} from './claves.ts';
import { textos } from './i18n/idioma.svelte.ts';
import { fetchProveedores, probarProveedor, type Proveedor } from './proveedoresApi.ts';

/** Sube con cada clave guardada: quien muestra las IA disponibles las vuelve a leer. */
export const clavesGuardadas = $state({ veces: 0 });

const mensajeDe = (err: unknown, porDefecto: string): string =>
	err instanceof Error ? errorDeClave(err.message) : porDefecto;

/** Estado de «Claves», en Ajustes. Cada clave se guarda al momento y nunca vuelve del servidor. */
export class Claves {
	proveedores = $state<Proveedor[]>([]);
	campos = $state<Ajustes['campos']>({});
	cargando = $state(false);
	cargado = $state(false);
	error = $state<string | null>(null);
	/** Ids con una prueba en curso. */
	probando = $state<string[]>([]);
	probandoTelegram = $state(false);
	telegram = $state<{ ok: boolean; texto: string } | null>(null);

	conClave = $derived(this.proveedores.filter((p) => p.puesto !== null));
	ilegibles = $derived(this.proveedores.filter((p) => p.estado === 'ilegible'));
	sinClave = $derived(this.proveedores.filter((p) => p.puesto === null && p.estado !== 'ilegible'));
	telegramListo = $derived(
		['TELEGRAM_BOT_TOKEN', 'TELEGRAM_CHAT_ID'].every((c) => this.campo(c)?.configurado)
	);

	campo(variable: string): Ajuste | undefined {
		return this.campos[variable];
	}

	get #orden(): string {
		return this.campo('IA_ORDEN')?.valor ?? '';
	}

	/** Prueba solo las que no tienen resultado: cada prueba gasta tokens. */
	abrir = async (): Promise<void> => {
		if (this.cargando) return;
		this.cargando = true;
		this.error = null;
		this.telegram = null;
		try {
			const [proveedores, ajustes] = await Promise.all([fetchProveedores(), fetchAjustes()]);
			this.proveedores = proveedores;
			this.campos = ajustes.campos;
			this.cargado = true;
			for (const p of this.conClave) if (p.estado === 'sin_probar') void this.probar(p.id);
		} catch (err: unknown) {
			this.error = mensajeDe(err, textos().claves.errores.cargar);
		} finally {
			this.cargando = false;
		}
	};

	probar = async (id: string): Promise<void> => {
		if (this.probando.includes(id)) return;
		this.probando = [...this.probando, id];
		this.error = null;
		try {
			const probado = await probarProveedor(id);
			this.proveedores = this.proveedores.map((p) => (p.id === id ? probado : p));
		} catch (err: unknown) {
			this.error = mensajeDe(err, textos().claves.errores.probar);
		} finally {
			this.probando = this.probando.filter((p) => p !== id);
		}
	};

	probarTodas = async (): Promise<void> => {
		await Promise.all(this.conClave.map((p) => this.probar(p.id)));
	};

	guardarClave = async (p: Proveedor, clave: string): Promise<void> => {
		const cambios: Record<string, string> = { [variableClave(p.id)]: clave };
		// La ilegible conserva su lugar en el orden guardado.
		if (p.puesto === null && p.estado !== 'ilegible')
			cambios.IA_ORDEN = ordenAlFinal(this.proveedores, p.id, this.#orden);
		await this.#guardar(cambios);
		void this.probar(p.id);
	};

	elegirModelo = async (p: Proveedor, modelo: string): Promise<void> => {
		await this.#guardar({ [variableModelo(p.id)]: modelo.trim() || null });
		await this.probar(p.id);
	};

	usarPrimero = (p: Proveedor): Promise<void> =>
		this.#guardar({ IA_ORDEN: ordenPrimero(this.proveedores, p.id, this.#orden) });

	quitarClave = (p: Proveedor): Promise<void> =>
		this.#guardar({ [variableClave(p.id)]: valorAlQuitar(p.de_env) });

	guardarOtra = (variable: string, valor: string): Promise<void> =>
		this.#guardar({ [variable]: valor });

	quitarOtra = (variable: string): Promise<void> =>
		this.#guardar({ [variable]: valorAlQuitar(this.campo(variable)?.origen === 'env') });

	probarTelegram = async (): Promise<void> => {
		if (this.probandoTelegram) return;
		this.probandoTelegram = true;
		this.telegram = null;
		try {
			await probarTelegram();
			this.telegram = { ok: true, texto: textos().claves.telegram.enviado };
		} catch (err: unknown) {
			this.telegram = { ok: false, texto: mensajeDe(err, textos().claves.telegram.sinEnviar) };
		} finally {
			this.probandoTelegram = false;
		}
	};

	async #guardar(cambios: Record<string, string | null>): Promise<void> {
		this.telegram = null;
		try {
			this.campos = (await guardarAjustes(cambios)).campos;
			clavesGuardadas.veces += 1;
			this.proveedores = await fetchProveedores();
		} catch (err: unknown) {
			throw new Error(mensajeDe(err, textos().claves.errores.guardar), { cause: err });
		}
	}
}
