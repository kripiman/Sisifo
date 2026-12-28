# Tareas del proyecto. `make ci` corre lo mismo que la integración continua.
# El binario `radar` embebe web/build, así que la web se compila antes que Rust.

CARGO_SCOPE ?= --workspace
IMAGEN ?= radar-empleo-cl
TEST_SCOPE ?= --workspace --exclude radar-app

.PHONY: help deps web build install fmt fmt-check lint check test ci hooks docker docker-prueba e2e landing landing-ver

help:
	@echo "deps       instala las dependencias de la web (pnpm ci)"
	@echo "web        compila la SPA en web/build"
	@echo "build      web + binario radar en modo release"
	@echo "install    web + cargo install del binario radar"
	@echo "fmt        formatea Rust y la web"
	@echo "fmt-check  revisa el formato sin escribir"
	@echo "lint       clippy sin avisos y ESLint"
	@echo "check      tipos de la web (svelte-check)"
	@echo "test       tests de Rust y de la web"
	@echo "ci         fmt-check, lint, check y test"
	@echo "docker     construye la imagen radar-empleo-cl"
	@echo "docker-prueba  arranca la imagen y revisa que responda"
	@echo "e2e        pruebas con navegador contra la imagen, con una base temporal"
	@echo "landing    arma la página de presentación en landing/dist"
	@echo "landing-ver  la arma y la muestra en http://127.0.0.1:4173"
	@echo "hooks      activa el pre-commit de .githooks"

web/node_modules: web/pnpm-lock.yaml
	cd web && pnpm ci
	@touch $@

deps: web/node_modules

web: deps
	cd web && pnpm run build

build: web
	cargo build --release -p radar

install: web
	cargo install --path crates/radar

fmt: deps
	cargo fmt --all
	cd web && pnpm run format

fmt-check: deps
	cargo fmt --all --check
	cd web && pnpm run format:check

lint: web
	cargo clippy $(CARGO_SCOPE) --all-targets -- -D warnings
	cd web && pnpm run lint

check: deps
	cd web && pnpm run check

test: web
	cargo test $(TEST_SCOPE)
	cd web && pnpm test

ci: fmt-check lint check test

hooks:
	git config core.hooksPath .githooks

docker:
	docker build -t $(IMAGEN) .

# Sin -p: revisa desde dentro del contenedor, así no choca con un radar serve del equipo.
docker-prueba:
	@id=$$(docker run -d --rm $(IMAGEN)) && \
	trap 'docker stop "$$id" >/dev/null' EXIT && \
	for i in 1 2 3 4 5 6 7 8 9 10; do \
		docker exec "$$id" curl -fsS http://127.0.0.1:8787/api/salud 2>/dev/null && break; sleep 1; \
	done && echo && \
	docker exec "$$id" curl -fsS -o /dev/null http://127.0.0.1:8787/ && \
	docker exec "$$id" curl -fsS -o /dev/null http://127.0.0.1:8787/api/stats && \
	codigo=$$(docker exec "$$id" curl -s -o /dev/null -w '%{http_code}' -H 'Host: ajeno.example' http://127.0.0.1:8787/api/stats) && \
	test "$$codigo" = 421 && \
	test "$$(docker exec "$$id" id -u)" = 1000 && \
	docker exec "$$id" obscura --version && \
	echo "imagen OK"

# La primera vez: cd web && pnpm exec playwright install chromium
e2e: deps
	web/e2e/correr.sh $(IMAGEN)

# Copia la marca de la web, para no tenerla dos veces en el repositorio.
landing:
	rm -rf landing/dist
	mkdir -p landing/dist/marca
	cp landing/*.html landing/dist/
	cp -r landing/arte landing/css landing/js landing/letras landing/dist/
	cp web/src/tokens.css web/src/lib/assets/sisifo* web/src/lib/assets/logotipo-*.svg web/src/lib/assets/favicon.svg landing/dist/marca/
	cp crates/radar-app/shell/fonts/*.woff2 landing/dist/letras/
	@! grep -n PENDIENTE landing/*.html || echo "AVISO: falta completar lo de arriba antes de publicar"

landing-ver: landing
	python3 -m http.server 4173 --bind 127.0.0.1 --directory landing/dist
