# Compilación reproducible para el entorno local de desarrollo de Nāda.
param([switch]$SoloModulo)   # sin tocar Nada-Laboratorio.exe
$ErrorActionPreference='Stop'
$env:CARGO_HOME='D:\Rust\cargo'
$env:RUSTUP_HOME='D:\Rust\rustup'
$env:CARGO_TARGET_DIR='D:\Rust\obra\nada-praat'
$cargo='D:\Rust\cargo\bin\cargo.exe'
Push-Location $PSScriptRoot
try {
    & $cargo test --release --offline --lib
    if ($LASTEXITCODE) {throw 'Fallaron las pruebas de Rust'}
    & $cargo build --release --offline --bin nada-praat --examples
    if ($LASTEXITCODE) {throw 'Falló la compilación del módulo'}
    python pruebas/contraste.py
    if ($LASTEXITCODE) {throw 'Falló la comparación de intensidad'}
    python pruebas/espectro.py
    if ($LASTEXITCODE) {throw 'Falló la comparación del espectrograma'}
    python pruebas/jitter.py
    if ($LASTEXITCODE) {throw 'Falló la comparación de jitter'}
    foreach ($prueba in 'pulsos','pitchtier','shimmer','todo') {
        python "pruebas/$prueba.py"
        if ($LASTEXITCODE) {throw "Falló la comparación $prueba"}
    }
    foreach ($caja in 'melder','objetos') {
        Push-Location "crates/$caja"
        try {
            & $cargo test --release --offline --lib
            if ($LASTEXITCODE) {throw "Fallaron las pruebas de $caja"}
            & $cargo build --release --offline --examples
            if ($LASTEXITCODE) {throw "Falló la compilación de $caja"}
        } finally {Pop-Location}
    }
    $env:PYTHONUTF8='1'
    $temporal='D:\Rust\obra\muestras'
    python crates/melder/pruebas/numeros.py
    if ($LASTEXITCODE) {throw 'Falló la comparación de números'}
    foreach ($prueba in 'objetos','codificaciones') {
        python "crates/objetos/pruebas/$prueba.py" $temporal
        if ($LASTEXITCODE) {throw "Falló la comparación $prueba"}
    }
    python cobertura/cobertura.py
    if ($LASTEXITCODE) {throw 'Falló la cuenta de cobertura'}
    $portable=(Resolve-Path '../../Nada - Estudio').Path
    Copy-Item "$env:CARGO_TARGET_DIR/release/nada-praat.exe" "$portable/Nada-Praat.exe" -Force
    Copy-Item COPYING "$portable/COPYING-Praat-Rust.txt" -Force
    if ($SoloModulo) {return}
    Set-Location ..
    $env:CARGO_TARGET_DIR='D:\Rust\obra\nada-estudio'
    & $cargo build --release --offline
    if ($LASTEXITCODE) {throw 'Falló la compilación de la ventana anfitriona'}
    Copy-Item "$env:CARGO_TARGET_DIR/release/nada.exe" "$portable/Nada-Laboratorio.exe" -Force
} finally {Pop-Location}
