const formato = new Intl.NumberFormat('es-CL', { maximumFractionDigits: 0 });

export const num = (n: number): string => formato.format(n);
