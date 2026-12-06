$ScriptDir = $PSScriptRoot
Set-Location $ScriptDir

$CargoExe = Join-Path $env:USERPROFILE ".cargo\bin\cargo.exe"
$BinDir = Join-Path $env:USERPROFILE ".rustup\toolchains\stable-x86_64-pc-windows-gnu\lib\rustlib\x86_64-pc-windows-gnu\bin"
$LlvmAr = Join-Path $BinDir "llvm-ar.exe"
$LlvmDlltool = Join-Path $BinDir "llvm-dlltool.exe"

if ((Test-Path $LlvmAr) -and !(Test-Path $LlvmDlltool)) {
    New-Item -ItemType HardLink -Path $LlvmDlltool -Value $LlvmAr | Out-Null
}

if (Test-Path $BinDir) {
    $env:PATH = "$BinDir;$env:PATH"
    $env:RUSTFLAGS = "-C link-arg=-static -C link-arg=-static-libgcc -C dlltool=llvm-dlltool.exe"
}

& $CargoExe test --workspace
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

& $CargoExe build --release -p ak820-app
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$BuiltExe = Join-Path $ScriptDir "target\x86_64-pc-windows-gnu\release\AK820-Driver.exe"
$OutDir = Join-Path (Split-Path $ScriptDir -Parent) "release"
if (!(Test-Path $OutDir)) { New-Item -ItemType Directory -Path $OutDir | Out-Null }
$PortableExe = Join-Path $OutDir "AK820-Driver.exe"
Copy-Item $BuiltExe $PortableExe -Force -ErrorAction Stop

Write-Host "Built portable executable: $PortableExe"
Get-Item $PortableExe | Select-Object FullName, Length
