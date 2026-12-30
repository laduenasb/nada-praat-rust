export CARGO_HOME='D:\Rust\cargo' RUSTUP_HOME='D:\Rust\rustup' PATH="/d/Rust/cargo/bin:/d/Rust/rustup/toolchains/stable-x86_64-pc-windows-gnu/lib/rustlib/x86_64-pc-windows-gnu/bin/self-contained:$PATH"
# tope de memoria para este terminal y todo lo que lance (2,5 GB por programa, 4 GB en total)
_p=$BASHPID; command python 'C:\Users\Usuario\Documents\Codex\Indian Classic Music\Nada - app\praat-rust\tope.py' "$(cat /proc/$_p/winpid)" 2.5 4 || { echo 'SIN TOPE DE MEMORIA: no sigas'; exit 1; }
