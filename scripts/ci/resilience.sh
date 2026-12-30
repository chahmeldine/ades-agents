#!/usr/bin/env bash
# Résilience réseau avec Toxiproxy : l'API doit survivre à une latence, une coupure et un flux tronqué,
# puis répondre de nouveau normalement. Vérifie aussi que le client ne reste pas bloqué (délai maximal).
set -euo pipefail
root="$(git rev-parse --show-toplevel)"
# shellcheck source=/dev/null
. "$root/scripts/ci/api-lib.sh"
api_up
P=3001; T=8474; H=(-H "x-acrom-gate: ci-gate" -H "origin: http://127.0.0.1:$P")
cid="$(docker run -d --rm --network host ghcr.io/shopify/toxiproxy:2.9.0)"
trap 'docker stop "$cid" >/dev/null 2>&1 || true; api_down' EXIT
for _ in $(seq 1 30); do curl -fs "http://127.0.0.1:$T/version" >/dev/null && break; sleep 1; done
tox() { curl -fsS -X POST "http://127.0.0.1:$T/$1" -H 'content-type: application/json' -d "$2" >/dev/null; }
tox proxies "{\"name\":\"api\",\"listen\":\"127.0.0.1:$P\",\"upstream\":\"127.0.0.1:$API_PORT\"}"
alive() { kill -0 "$API_PID" 2>/dev/null || { echo "l'API s'est arrêtée"; exit 1; }; }
ok() { curl -fs --max-time 5 "${H[@]}" "http://127.0.0.1:$P/api/health" >/dev/null; }
direct() { curl -fs --max-time 2 -H "x-acrom-gate: ci-gate" -H "origin: http://127.0.0.1:$API_PORT" "http://127.0.0.1:$API_PORT/api/health" >/dev/null; }

# Toxiproxy ouvre son port un instant après avoir accepté la demande.
for _ in $(seq 1 10); do ok && break; sleep 1; done
ok || { echo "échec : le proxy sain ne répond pas"; exit 1; }

echo "== latence 3 s : le client à délai court échoue proprement, l'API directe reste rapide"
tox proxies/api/toxics '{"name":"lat","type":"latency","attributes":{"latency":3000}}'
if curl -fs --max-time 1 "${H[@]}" "http://127.0.0.1:$P/api/health" >/dev/null; then echo "échec : la latence n'a pas joué"; exit 1; fi
direct; alive
curl -fsS -X DELETE "http://127.0.0.1:$T/proxies/api/toxics/lat" >/dev/null
ok

echo "== coupure de connexion (reset) : l'API survit et répond ensuite"
tox proxies/api/toxics '{"name":"rst","type":"reset_peer","attributes":{"timeout":0}}'
for _ in 1 2 3 4 5; do curl -s --max-time 2 "${H[@]}" "http://127.0.0.1:$P/api/models" >/dev/null || true; done
alive; direct
curl -fsS -X DELETE "http://127.0.0.1:$T/proxies/api/toxics/rst" >/dev/null
ok

echo "== réponse tronquée après 100 octets : l'API survit et répond ensuite"
tox proxies/api/toxics '{"name":"cut","type":"limit_data","attributes":{"bytes":100}}'
for _ in 1 2 3 4 5; do curl -s --max-time 2 "${H[@]}" "http://127.0.0.1:$P/api/models" >/dev/null || true; done
alive; direct
curl -fsS -X DELETE "http://127.0.0.1:$T/proxies/api/toxics/cut" >/dev/null
ok
echo "résilience : OK"
