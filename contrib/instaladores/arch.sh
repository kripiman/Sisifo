#!/usr/bin/env bash
# Tauri deja un PKGBUILD y un .tar.gz; makepkg los convierte en el .pkg.tar.zst que instala pacman.
# Uso: arch.sh <carpeta bundle/pacman> <carpeta de salida>
set -euo pipefail

origen=$(realpath "$1")
salida=$(realpath "$2")
imagen=archlinux:base-devel@sha256:754e5935939a70ad97ee24578ecab61bd0d04575d9d6ad0a4063bda57c825d36

# Sin red: solo empaqueta lo ya compilado. makepkg se niega a correr como root.
docker run --rm --network none -v "$origen:/origen:ro" -v "$salida:/salida" "$imagen" bash -euc '
	useradd --create-home paquete
	cp /origen/PKGBUILD /origen/*.tar.gz /home/paquete/
	chown -R paquete: /home/paquete
	cd /home/paquete
	runuser -u paquete -- makepkg --nodeps
	install -m 644 -o '"$(id -u)"' -g '"$(id -g)"' ./*.pkg.tar.zst /salida/
'
