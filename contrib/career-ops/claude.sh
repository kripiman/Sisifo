#!/usr/bin/env bash
# Abre Claude en career-ops sin acceso al resto del equipo. Los argumentos pasan a claude.
set -euo pipefail

aqui=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
career_ops=$(realpath "${CAREER_OPS_DIR:-$aqui/../../../career-ops}")
casa_claude=${RADAR_CLAUDE_HOME:-$HOME/.config/radar-empleo/claude-home}
claude_bin=$(realpath "$(command -v "${CLAUDE_BIN:-claude}")")
node_dir=$(dirname "$(dirname "$(realpath "$(command -v node)")")")
playwright=${PLAYWRIGHT_BROWSERS_PATH:-$HOME/.cache/ms-playwright}
export CAREER_OPS_DIR=$career_ops

case "$(realpath "$HOME")/.local/" in
	"${node_dir%/}"/*)
		echo "node está en $node_dir, que incluye tus datos: usa un node instalado en su propia carpeta (nvm)" >&2
		exit 2
		;;
esac

# Tailscale publica radar en 100.64.0.0/10 y fd7a:115c:a1e0::/48.
if [[ ${RADAR_RED_AISLADA:-} != 1 ]]; then
	node "$aqui/cv.mjs" revisar
	dns=$(awk '/^nameserver/{print $2; exit}' /etc/resolv.conf)
	codigo=0
	RADAR_RED_AISLADA=1 pasta --quiet --config-net --no-map-gw -t none -u none -T none -U none \
		--dns-forward 169.254.1.53 --dns-host "${dns:?sin servidor DNS}" -- "$BASH" "$aqui/claude.sh" "$@" || codigo=$?
	node "$aqui/cv.mjs" revisar || echo "Hay datos reales en career-ops: revisa antes de volver a abrir Claude." >&2
	exit "$codigo"
fi

ip route add blackhole 100.64.0.0/10
ip -6 route add blackhole fd7a:115c:a1e0::/48 2>/dev/null || true
if ip route get 100.64.0.1 &>/dev/null || ip -6 route get fd7a:115c:a1e0::1 &>/dev/null ||
	curl -s -m 2 -o /dev/null "${RADAR_URL:-http://127.0.0.1:8787}/api/salud"; then
	echo "La red no quedó aislada de radar: no se abre Claude." >&2
	exit 2
fi

mkdir -p "$casa_claude/.cache"
chmod 700 "$casa_claude"
casa=/home/anonimo

opciones=(
	--ro-bind /usr /usr --dir /etc
	--symlink usr/bin /bin --symlink usr/bin /sbin
	--symlink usr/lib /lib --symlink usr/lib64 /lib64
	--proc /proc --dev /dev --tmpfs /tmp --tmpfs /run --tmpfs /var
	--bind "$casa_claude" "$casa"
	--ro-bind "$career_ops" "$casa/career-ops"
	--tmpfs "$casa/career-ops/.git"
	--ro-bind "$node_dir" /opt/node
	--ro-bind "$claude_bin" /opt/claude
	--ro-bind "$playwright" "$casa/.cache/ms-playwright"
	--ro-bind-data 10 /etc/passwd --ro-bind-data 11 /etc/group --ro-bind-data 12 /etc/hosts
	--ro-bind-data 13 /etc/resolv.conf --uid 1000 --gid 1000
	--unshare-user --unshare-pid --unshare-ipc --unshare-uts --hostname anonimo
	--die-with-parent --clearenv
	--setenv HOME "$casa" --setenv USER anonimo --setenv LOGNAME anonimo
	--setenv PATH /opt/node/bin:/usr/bin
	--setenv SHELL /bin/bash --setenv TERM "${TERM:-xterm-256color}"
	--setenv LANG "${LANG:-C.UTF-8}" --setenv COLORTERM "${COLORTERM:-}"
	--setenv DISABLE_AUTOUPDATER 1
	--chdir "$casa/career-ops"
)
for f in ssl ca-certificates pki nsswitch.conf gai.conf fonts ld.so.cache ld.so.conf localtime; do
	opciones+=(--ro-bind-try "/etc/$f" "/etc/$f")
done
# El código queda de solo lectura: pasar.mjs lo ejecuta después fuera del aislamiento.
for d in config data interview-prep jds output reports batch/tracker-additions; do
	mkdir -p "$career_ops/$d"
	opciones+=(--bind "$career_ops/$d" "$casa/career-ops/$d")
done
if [[ -d $career_ops/web/.next ]]; then
	opciones+=(--tmpfs "$casa/career-ops/web/.next")
fi

orden=(/opt/claude "$@")
# Para las pruebas de aislamiento.
if [[ -n ${RADAR_AISLADO_CMD:-} ]]; then orden=(bash -c "$RADAR_AISLADO_CMD"); fi

exec bwrap "${opciones[@]}" "${orden[@]}" 10< <(printf 'anonimo:x:1000:1000::%s:/bin/bash\n' "$casa") \
	11< <(printf 'anonimo:x:1000:\n') \
	12< <(printf '127.0.0.1 localhost\n::1 localhost\n') \
	13< <(printf 'nameserver 169.254.1.53\n')
