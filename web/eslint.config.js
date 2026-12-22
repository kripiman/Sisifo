import js from '@eslint/js';
import prettier from 'eslint-config-prettier';
import svelte from 'eslint-plugin-svelte';
import globals from 'globals';
import ts from 'typescript-eslint';

export default ts.config(
	{ ignores: ['build/', '.svelte-kit/', 'node_modules/', 'playwright-report/', 'test-results/'] },
	js.configs.recommended,
	...ts.configs.recommended,
	...svelte.configs.recommended,
	prettier,
	...svelte.configs.prettier,
	{
		languageOptions: { globals: { ...globals.browser, ...globals.node } },
		rules: {
			// TypeScript ya detecta identificadores no definidos, incluidos los tipos globales.
			'no-undef': 'off',
			// localStorage puede estar bloqueado; en ese caso se usa el tema del sistema.
			'no-empty': ['error', { allowEmptyCatch: true }],
			'@typescript-eslint/no-unused-vars': ['error', { argsIgnorePattern: '^_' }],
			// Los Map y Set se arman locales y se asignan enteros a $state.raw; no se mutan.
			'svelte/prefer-svelte-reactivity': 'off',
			// Sin paths.base: los href son externos o de la API, y goto recibe rutas ya armadas.
			'svelte/no-navigation-without-resolve': 'off'
		}
	},
	{
		// La fusión de declaraciones exige repetir los parámetros de tipo.
		files: ['**/*.d.ts'],
		rules: { '@typescript-eslint/no-unused-vars': 'off' }
	},
	{
		files: ['**/*.svelte', '**/*.svelte.ts', '**/*.svelte.js'],
		languageOptions: {
			parserOptions: {
				projectService: true,
				extraFileExtensions: ['.svelte'],
				parser: ts.parser
			}
		}
	}
);
