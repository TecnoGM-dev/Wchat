# Compila Wchat, arma el instalador y lo publica en la carpeta de actualizaciones.
# Las copias instaladas revisan esa carpeta cada 10 minutos y se actualizan solas cuando están junto al reloj.
$env:PATH = "C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin;$env:USERPROFILE\.cargo\bin;$env:PATH"
$env:CARGO_TARGET_DIR = "C:\Wchat\target"
$log = "C:\Wchat\logs\build.log"
Set-Location C:\Wchat\src\Wchat
cargo tauri build --bundles nsis *> $log
$codigo = $LASTEXITCODE
"BUILD_EXIT=$codigo" | Out-File -Append -Encoding utf8 $log
if ($codigo -ne 0) { exit $codigo }

$version = (Select-String -Path Cargo.toml -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
$bundle = Join-Path $env:CARGO_TARGET_DIR "release\bundle\nsis"
$instalador = Get-ChildItem $bundle -Filter "*_${version}_x64-setup.exe" -ErrorAction SilentlyContinue | Sort-Object LastWriteTime -Descending | Select-Object -First 1
if (-not $instalador) { "PUBLICADO=no (no se encontró el instalador $version)" | Out-File -Append -Encoding utf8 $log; exit 2 }

$destino = "C:\Wchat\actualizaciones"
New-Item -ItemType Directory -Force $destino | Out-Null
$archivo = "Wchat_${version}_x64-setup.exe"
Copy-Item $instalador.FullName (Join-Path $destino $archivo) -Force
$sha = (Get-FileHash (Join-Path $destino $archivo) -Algorithm SHA256).Hash.ToLower()
$notas = ""
if (Test-Path NOTAS.txt) { $notas = [IO.File]::ReadAllText((Resolve-Path NOTAS.txt), [Text.Encoding]::UTF8).Trim() }
$manifiesto = [ordered]@{ version = $version; archivo = $archivo; sha256 = $sha; notas = $notas } | ConvertTo-Json
# version.json va al final y sin BOM: es lo que leen las copias instaladas.
$tmp = Join-Path $destino "version.json.tmp"
[IO.File]::WriteAllText($tmp, $manifiesto, (New-Object Text.UTF8Encoding $false))
Move-Item -Force $tmp (Join-Path $destino "version.json")
# Solo se guardan los dos últimos instaladores.
Get-ChildItem $destino -Filter "Wchat_*_x64-setup.exe" | Sort-Object LastWriteTime -Descending | Select-Object -Skip 2 | Remove-Item -Force
"PUBLICADO=$version $sha" | Out-File -Append -Encoding utf8 $log
