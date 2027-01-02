#!/bin/bash
# Lleva a la rama pública los commits de main que se nombren, solo con los cambios de praat-rust.
#   bash herramientas/publica.sh prepara <commit>…   crea los commits públicos, sin subir nada
#   bash herramientas/publica.sh sube                 los envía, sin forzar, y comprueba el resultado
# main no se sube nunca. Si algo no encaja, para.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
REMOTO=git@github.com:laduenasb/nada-praat-rust.git RAMA=refs/heads/publicacion-nada RUTA='Nada - app/praat-rust'
remoto() { git ls-remote "$REMOTO" refs/heads/main | cut -f1; }
case "${1:-}" in
prepara) shift
  export GIT_INDEX_FILE="$(mktemp -u)"; trap 'rm -f "$GIT_INDEX_FILE"' EXIT
  for c in "$@"; do
    c=$(git rev-parse --verify "$c^{commit}"); padre=$(git rev-parse $RAMA)
    git merge-base --is-ancestor "$c" main || { echo "$c no está en main"; exit 1; }
    if git log $RAMA --format=%B | grep -q "^Origen local: $c"; then echo "ya estaba: $c"; continue; fi
    git read-tree "$padre"
    git diff --binary "$c^" "$c" -- "$RUTA" | git apply --cached --whitespace=nowarn
    arbol=$(git write-tree)
    [ "$arbol" != "$(git rev-parse "$padre^{tree}")" ] || { echo "sin cambios públicos: $c"; continue; }
    if git diff "$padre" "$arbol" | grep -aE '^\+' | grep -aiE 'Users[\\/]+[A-Za-z]|@(gmail|hotmail|outlook)\.|BEGIN [A-Z ]*PRIVATE KEY|gh[pousr]_[A-Za-z0-9]{20}|sk-[A-Za-z0-9-]{20}'; then echo "dato privado en $c"; exit 1; fi
    if git diff --name-only --diff-filter=A "$padre" "$arbol" | grep -iE '\.(mp3|wav|flac|ogg|opus|aiff?|mp4|mkv|mid|pem|key|env|exe)"?$|CONTINUAR'; then echo "archivo no publicable en $c"; exit 1; fi
    export GIT_AUTHOR_NAME=laduenasb GIT_COMMITTER_NAME=laduenasb GIT_AUTHOR_EMAIL=111815124+laduenasb@users.noreply.github.com GIT_COMMITTER_EMAIL=111815124+laduenasb@users.noreply.github.com
    nuevo=$( { git log -1 --format=%B "$c" | sed -e :a -e '/^\n*$/{$d;N;ba' -e '}' | awk '/^Co-Authored-By:/&&!h{print "Origen local: '"$c"'\n";h=1}{print}END{if(!h)print "\nOrigen local: '"$c"'"}'; } | git commit-tree "$arbol" -p "$padre")
    git update-ref $RAMA "$nuevo" "$padre"; git show --stat --format='%h %an %s' "$nuevo" | tail -8
  done ;;
sube)
  git merge-base --is-ancestor "$(remoto)" $RAMA || { echo 'el remoto tiene algo distinto: no se sube'; exit 1; }
  git push "$REMOTO" $RAMA:refs/heads/main
  [ "$(remoto)" = "$(git rev-parse $RAMA)" ] && echo "publicado y comprobado: $(git rev-parse --short $RAMA)" ;;
*) sed -n 2,5p "$0"; exit 1 ;;
esac
