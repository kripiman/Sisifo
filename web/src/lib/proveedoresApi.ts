import { request } from './api.ts';

/** `ilegible`: hay una clave guardada, pero falta la llave que la cifró. */
export type EstadoProveedor =
	'ilegible' | 'sin_probar' | 'funciona' | 'clave' | 'cupo' | 'modelo' | 'conexion' | 'error';

export interface ProveedorCatalogo {
	sugerido: string;
	/** Página donde se obtiene la clave. */
	obtener: string;
	/** Qué hace el proveedor con lo que recibe. */
	datos: string;
	de_pago: boolean;
}

export interface Proveedor {
	id: string;
	nombre: string;
	/** `null` en el servicio de `IA_API_URL`, que se configura en `.env`. */
	catalogo: ProveedorCatalogo | null;
	/** Lugar en el orden de uso, desde 0. `null`: sin clave. */
	puesto: number | null;
	de_env: boolean;
	modelo: string | null;
	modelos: string[];
	estado: EstadoProveedor;
	detalle: string | null;
	probada: string | null;
}

export async function fetchProveedores(): Promise<Proveedor[]> {
	return (await request<{ proveedores: Proveedor[] }>('/api/ia/proveedores')).proveedores;
}

/** Hace una consulta mínima real: gasta unos pocos tokens. */
export function probarProveedor(id: string): Promise<Proveedor> {
	return request<Proveedor>(`/api/ia/proveedores/${encodeURIComponent(id)}/probar`, {
		method: 'POST'
	});
}
