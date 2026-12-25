#!/usr/bin/env bash
# Corre dentro del contenedor de probar.sh, con una persona que nunca abrió radar.
set -euo pipefail

cd
xvfb-run -a radar-app >registro.txt 2>&1 &
fallar() {
	echo "$1"
	cat registro.txt
	exit 1
}

curl -fsS --retry 30 --retry-delay 1 --retry-all-errors http://127.0.0.1:8787/api/salud 2>/dev/null ||
	fallar 'el servidor no respondió'
echo
[[ $(curl -fsS http://127.0.0.1:8787/) == *'<html'* ]] || fallar 'no llegó la interfaz'

# La ventana la dibuja un proceso aparte: sin él, la app responde pero no muestra nada.
for _ in $(seq 20); do
	grep -qs WebKitWebProces /proc/[0-9]*/comm && echo 'ventana abierta' && exit
	sleep 1
done
fallar 'la ventana no abrió'
