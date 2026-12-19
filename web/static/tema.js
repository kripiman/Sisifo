try {
	const guardado = localStorage.getItem('color-scheme');
	if (guardado === 'light' || guardado === 'dark')
		document.querySelector('meta[name="color-scheme"]').content = guardado;
} catch {}
