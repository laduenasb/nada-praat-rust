# bash pruebas/todo.sh [semillas]: la prueba musical, repartida en cuatro procesos
D=$(mktemp -d); for r in Bhairav,Deshkar Bhimpalasi,Marwa Yaman,Bhoopali Kamod,Malkauns Todi; do node "$(dirname "$0")/musica.cjs" ${1:-4} $r > $D/$r 2>&1 & done; wait
for f in $D/*; do echo "== $(basename $f)"; cut -c1-230 $f | tr -s '\n ' ' ' | sed 's/\] \[/]\n[/g' | head -${2:-14}; echo; done
