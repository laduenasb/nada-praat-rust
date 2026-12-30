# astra-t.sh n crate [hilo]: Astra escribe solo en su crate, su target y su carpeta de pruebas
C="$LOCALAPPDATA/OpenAI/Codex/bin/d4f3af0af09861c7/codex.exe"; n=$1; c=$2
R="C:/Users/Usuario/Documents/Codex/Indian Classic Music"; D="$R/Nada - app/praat-rust/crates/$c"
. "$S/rs.sh"; export PYTHONUTF8=1 CARGO_TARGET_DIR="D:\\Rust\\obra\\astra-$c" CARGO_BUILD_JOBS=4
mkdir -p "$D" "/d/Rust/obra/astra-$c" "/d/Nada-pruebas/astra-$c"
L=(--disable apps --disable browser_use --disable computer_use --disable image_generation --disable in_app_browser --disable multi_agent --disable goals -c model_auto_compact_token_limit=70000 -c tool_output_token_limit=2500)
E=(--add-dir "D:/Rust/obra/astra-$c" --add-dir "D:/Nada-pruebas/astra-$c")
cd "$D"
if [ -z "$3" ]; then "$C" --no-daemon exec -C "$D" "${L[@]}" -m gpt-6.3-astra --effort medium -s workspace-write "${E[@]}" --skip-git-repo-check --json -o "$S/a$n.md" - < "$S/r$n.md" > "$S/a$n.jsonl" 2> "$S/a$n.err"
else "$C" --no-daemon exec -C "$D" -s workspace-write "${E[@]}" --skip-git-repo-check resume "$3" -m gpt-6.3-astra --effort medium --json -o "$S/a$n.md" - < "$S/r$n.md" > "$S/a$n.jsonl" 2> "$S/a$n.err"; fi
rc=$?; echo rc=$rc; [ $rc != 0 ] && tail -c 900 "$S/a$n.err"; grep -o '"thread_id":"[^"]*"' "$S/a$n.jsonl" | head -1; tail -c 300 "$S/a$n.jsonl"; echo; cat "$S/a$n.md" 2>/dev/null
