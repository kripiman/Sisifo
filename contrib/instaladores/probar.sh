#!/usr/bin/env bash
# Instala cada paquete en un sistema recién creado y abre la app sin configurar nada.
# Uso: probar.sh <carpeta con .deb, .rpm y .pkg.tar.zst>
set -euo pipefail

paquetes=$(realpath "$1")
carpeta=$(cd "$(dirname "$0")" && pwd)
fallas=0

probar() {
	local imagen=$1 instalar=$2
	echo "== $imagen"
	if ! docker run --rm --init -v "$paquetes:/paquetes:ro" -v "$carpeta/abrir.sh:/abrir.sh:ro" \
		"$imagen" bash -euc "$instalar; useradd --create-home persona; runuser -u persona -- bash /abrir.sh"; then
		echo "FALLA: $imagen"
		fallas=$((fallas + 1))
	fi
}

apt='export DEBIAN_FRONTEND=noninteractive; apt-get update -q >/dev/null
	apt-get install -yq --no-install-recommends /paquetes/*.deb xvfb xauth curl >/dev/null'
probar debian:stable-slim "$apt"
probar ubuntu:24.04 "$apt"
probar fedora:latest 'dnf install -yq /paquetes/*.rpm xorg-x11-server-Xvfb xauth curl >/dev/null'
probar archlinux:latest 'pacman -Syu --noconfirm --noprogressbar xorg-server-xvfb xorg-xauth curl >/dev/null
	pacman -U --noconfirm --noprogressbar /paquetes/*.pkg.tar.zst >/dev/null'

exit "$((fallas > 0))"
