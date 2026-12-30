# bash barre.sh nombre '{"brillo":..}' semilla ragas... : rinde con esos tamaños
n=$1; j=$2; sem=$3; shift 3; for r in "$@"; do node -e "globalThis.VIDA_PRUEBA=JSON.parse(process.argv[1]);process.argv=['','','$(pwd -W)/vida','$sem',process.argv[2],'$r'];require('./veena.cjs')" "$j" "$(cygpath -m "$S/ts/$n")" & done; wait
