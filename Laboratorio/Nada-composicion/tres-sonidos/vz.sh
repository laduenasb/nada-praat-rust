# bash vz.sh <src> <nombre> <semilla>: nueve ragas de voz en 5 procesos, audio medido
for r in Bhairav,Deshkar Todi,Bhimpalasi Marwa,Yaman Bhoopali,Kamod Malkauns; do node suena.cjs "$1" voz $3 60 300 "$(cygpath -m "$S/ts/$2")" $r 2>&1 | grep -v ok & done; wait 2>/dev/null
