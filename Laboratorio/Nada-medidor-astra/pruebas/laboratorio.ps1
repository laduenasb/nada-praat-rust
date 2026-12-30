# Ejecutar desde Nada-medidor-astra con Windows PowerShell.
param([string]$Python="$HOME\.cache\codex-runtimes\codex-primary-runtime\dependencies\python\python.exe")
$ErrorActionPreference = "Stop"
$env:CARGO_HOME = 'D:\Rust\cargo'
$env:RUSTUP_HOME = 'D:\Rust\rustup'
$env:RUSTUP_TOOLCHAIN = "stable-x86_64-pc-windows-gnullvm"
$env:PATH = "$env:CARGO_HOME\bin;$env:PATH"
$env:NADA_LONG = $PWD.Path
$s = (New-Object -ComObject Scripting.FileSystemObject).GetFolder($PWD.Path).ShortPath
$env:NADA_SHORT = $s
$env:NADA_LD = "D:/Rust/rustup/toolchains/stable-x86_64-pc-windows-gnullvm/lib/rustlib/x86_64-pc-windows-gnullvm/bin/gcc-ld/ld.lld.exe"
$env:CARGO_TARGET_DIR = "$s\target"
$env:TEMP = "$s\tmp"
$env:TMP = $env:TEMP
New-Item -ItemType Directory -Force tmp | Out-Null
$env:NADA_SEG = "32,48,64,1250,0.84,0.25,0.006,5"
Push-Location "$s\cli"
try {
    rustc "-Clinker=$env:NADA_LD" -Clinker-flavor=ld -Clink-self-contained=yes link.rs
    if ($LASTEXITCODE) { throw "Falló el auxiliar de rutas" }
    cargo --config "../../../Nada - app/.cargo/config.toml" rustc --offline --release -j 1 -- "-Clinker=$s\cli\link.exe"
    if ($LASTEXITCODE) { throw "Falló la compilación del medidor" }
} finally { Pop-Location }
$env:NADA_BANCO = (Resolve-Path ../Nada-ragas/banco-sintetico).Path
$env:NADA_EXE = "$PWD\target\release\nada.exe"
$env:NADA_SALIDA = "$PWD\REPETICION"
& $Python -B -c "import runpy,concurrent.futures as f;T=f.ThreadPoolExecutor;f.ThreadPoolExecutor=lambda n:T(2);runpy.run_path('pruebas/banco_rs.py',run_name='__main__')"
if ($LASTEXITCODE) { throw "Falló el banco" }
& $Python -B pruebas/replay.py BASE ajuste valida
if ($LASTEXITCODE) { throw "Falló el análisis de curvas" }
& $Python -B pruebas/verifica_replay.py
if ($LASTEXITCODE) { throw "Falló el cotejo Rust" }
