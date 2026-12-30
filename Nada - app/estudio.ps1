# Builds the standalone study copy. Reuse an existing Datos folder without replacing its annotations.
$ErrorActionPreference='Stop'
$env:CARGO_HOME='D:\Rust\cargo'
$env:RUSTUP_HOME='D:\Rust\rustup'
$env:CARGO_TARGET_DIR='D:\Rust\obra\nada-estudio'
$bin="$env:CARGO_TARGET_DIR\release"
$root=(Resolve-Path "$PSScriptRoot\..").Path
$portable=Join-Path $root 'Nada - Estudio'
$pkg=Join-Path $env:CARGO_TARGET_DIR 'paquete'
function Invoke-EstudioCargo {
    & "$env:CARGO_HOME\bin\cargo.exe" build --release --offline @args
    if ($LASTEXITCODE) {throw 'No se pudo compilar'}
}
Push-Location $PSScriptRoot
try {
    Invoke-EstudioCargo
    Set-Location instalador
    $env:NADA_PAQUETE=$null
    Invoke-EstudioCargo --bin Desinstalar
    New-Item -ItemType Directory -Force -Path $portable,$pkg | Out-Null
    $dll=Get-ChildItem 'D:\Rust\cargo\registry\src\*\webview2-com-sys-*\x64\WebView2Loader.dll' | Select-Object -Last 1
    foreach ($f in @("$bin\nada.exe",$dll.FullName,"$PSScriptRoot\instalador\Licencias.txt")) {
        Copy-Item -LiteralPath $f -Destination $portable -Force
        Copy-Item -LiteralPath $f -Destination $pkg -Force
    }
    # Older copies shipped Praat; Nada no longer uses it.
    foreach ($d in $portable,$pkg) { Remove-Item -LiteralPath (Join-Path $d "Praat.exe") -ErrorAction SilentlyContinue }
    Set-Content -LiteralPath "$portable\estudio.portable" -Value "Local data in Datos"
    Copy-Item "$bin\Desinstalar.exe" $pkg -Force
    $env:NADA_PAQUETE=$pkg -replace '\\','/'
    Invoke-EstudioCargo --bin Nada-Instalador
    Copy-Item "$bin\Nada-Instalador.exe" "$root\Nada-Instalador-Estudio.exe" -Force
    Get-Item "$portable\nada.exe","$root\Nada-Instalador-Estudio.exe"
} finally { Pop-Location }
