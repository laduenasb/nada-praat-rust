# lanza.sh crate n...: sesiones de Astra a la vez y cupo gastado
c=$1; shift; for n in "$@"; do bash "$S/astra-f.sh" $n $c > "$S/fin$n.txt" 2>&1 & done; wait
for n in "$@"; do echo "== $n"; tail -c 1500 "$S/fin$n.txt"; done
grep -h token_count "$(ls -t ~/.codex/sessions/2026/12/*/*.jsonl | head -1)" | grep -oE '"(primary|secondary)":\{"used_percent":[0-9.]+' | sort | uniq | sort -t: -k3 -n | awk -F: '{m[$1]=$3} END{for(k in m) print k, m[k]}'
