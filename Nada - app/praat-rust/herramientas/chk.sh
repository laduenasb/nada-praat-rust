# compila ordenes con la copia de audio que lleva sustitutos; uso: chk.sh check|build
. "$S/rs.sh"; export CARGO_TARGET_DIR='D:\Rust\obra\nada-trazos' CARGO_BUILD_JOBS=4
C="/c/Users/Usuario/Documents/Codex/Indian Classic Music/Nada - app/praat-rust/crates"
D="$S/audiochk"
( cd "$C/audio/src"; find . -name '*.rs' | grep -v 'psymodel\|/quantize.rs\|vbrquantize' | while read f; do mkdir -p "$D/src/$(dirname $f)"; cmp -s "$f" "$D/src/$f" || cp "$f" "$D/src/$f"; done )
cd "$C/ordenes"; cargo $1 --release --offline --config "paths=['$(cygpath -m "$D")']" 2>&1 | grep -E "^error|Finished|could not" -A9 | head -${2:-90}
