# Compila Nāda y su instalador.  Resultado: Nada-Instalador.exe, en la carpeta de encima.
$ErrorActionPreference = 'Stop'; $raiz = $PSScriptRoot; $obra = 'D:\Rust\obra\nada'; $paq = "$obra\paquete"
$env:CARGO_HOME = 'D:\Rust\cargo'; $env:RUSTUP_HOME = 'D:\Rust\rustup'; $cargo = 'D:\Rust\cargo\bin\cargo.exe'
function Invoke-Cargo { & $cargo @args; if ($LASTEXITCODE) { throw 'No compila.' } }
Push-Location "$raiz\..\Nada - codigo"; node construir.cjs; Pop-Location
Push-Location $raiz; Invoke-Cargo build --release --quiet; Pop-Location
Push-Location "$raiz\instalador"
$env:NADA_PAQUETE = $null; Invoke-Cargo build --release --quiet --bin Desinstalar
New-Item -ItemType Directory -Force $paq | Out-Null
$dll = Get-ChildItem 'D:\Rust\cargo\registry\src\*\webview2-com-sys-*\x64\WebView2Loader.dll' | Select-Object -Last 1
Copy-Item "$obra\release\nada.exe", "$obra\release\Desinstalar.exe", $dll.FullName, "$raiz\instalador\Licencias.txt" $paq -Force
$env:NADA_PAQUETE = $paq -replace '\\', '/'; Invoke-Cargo build --release --quiet --bin Nada-Instalador; Pop-Location
Copy-Item "$obra\release\Nada-Instalador.exe" "$raiz\.." -Force; Get-Item "$raiz\..\Nada-Instalador.exe"
