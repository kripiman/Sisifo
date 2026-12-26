#!/bin/sh
# Pruebas de extremo a extremo contra la imagen Docker, con una base temporal. Se corre con `make e2e`.
set -eu

imagen=${1:-radar-empleo-cl}
# El puerto va también en HTTP_BIND: la API rechaza un Host con otro puerto.
puerto=${E2E_PUERTO:-8791}
datos=$(mktemp -d)
id=
limpiar() {
	[ -z "$id" ] || docker stop "$id" >/dev/null
	rm -rf "$datos"
}
trap limpiar EXIT
trap 'exit 1' INT TERM

cd "$(dirname "$0")/.."
usuario=$(id -u):$(id -g)

# Cualquier comando que abra la base la crea con el esquema vigente.
docker run --rm --user "$usuario" -v "$datos:/data" "$imagen" exportar - >/dev/null
node e2e/sembrar.mjs "$datos/radar.db"

# Lo que nombran las ofertas de sembrar.mjs: sin esto, guardar ajustes las filtra. Con un cargo, la
# portada muestra la lista y no las primeras preguntas.
id=$(docker run -d --rm --user "$usuario" -v "$datos:/data" \
	-e BUSCAR_AL_ABRIR=false \
	-e INCLUDE_KEYWORDS="soporte,Técnico de prueba" \
	-e PROFILES=busqueda -e PROFILE_BUSQUEDA_QUERIES="Técnico de prueba" \
	-e HTTP_BIND="0.0.0.0:$puerto" -p "127.0.0.1:$puerto:$puerto" "$imagen")
export E2E_URL="http://127.0.0.1:$puerto"
curl -fsS --retry 20 --retry-delay 1 --retry-all-errors "$E2E_URL/api/salud" >/dev/null

pnpm exec playwright test
