const formato = new Intl.NumberFormat('en-US', { maximumFractionDigits: 0 });

export const num = (n: number): string => formato.format(n);
