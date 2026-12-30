# bash cfg.sh sem 'json1' 'json2' ... : tabla compacta de la curva escrita con cada ajuste
cd "$(dirname "$0")"; s=$1; shift; k=0; for p in "$@"; do k=$((k+1)); (PRUEBA="$p" node desliza.cjs l10 $s > "$S/d$k"; PRUEBA="$p" node frases.cjs l10 $s > "$S/g$k")& done; wait 2>/dev/null
cd "$S"; for t in d g; do c=$([ $t = d ] && echo 51-66 || echo 32-47); L=""; for i in $(seq 1 $k); do cut -c$c $t$i > $t$i.c; L="$L $t$i.c"; done; paste -d'|' <(cut -c1-32 ${t}1) $L; done
