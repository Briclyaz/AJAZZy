Set-StrictMode -Version Latest

$ScriptDir = $PSScriptRoot
$RepoRoot = Split-Path -Parent $ScriptDir
$DistDir = Join-Path $RepoRoot "dist"
$ReleaseDir = Join-Path $RepoRoot "release"
$SourceFile = Join-Path $ScriptDir "portable\Program.cs"
$OutputExe = Join-Path $ReleaseDir "AK820-WebDriver.exe"
$CscExe = "C:\Windows\Microsoft.NET\Framework64\v4.0.30319\csc.exe"

if (-not (Test-Path -LiteralPath $CscExe)) {
    Write-Error "C# compiler not found at: $CscExe"
    exit 1
}

if (-not (Test-Path -LiteralPath $SourceFile)) {
    Write-Error "Portable host source not found at: $SourceFile"
    exit 1
}

$IndexFile = Join-Path $DistDir "index.html"
if (-not (Test-Path -LiteralPath $IndexFile)) {
    Write-Error "dist/index.html not found. Run 'npm run build' first."
    exit 1
}

if (-not (Test-Path -LiteralPath $ReleaseDir)) {
    New-Item -ItemType Directory -Force -Path $ReleaseDir | Out-Null
}

$DistFiles = Get-ChildItem -LiteralPath $DistDir -Recurse -File
if ($DistFiles.Count -eq 0) {
    Write-Error "No files found in $DistDir"
    exit 1
}

$CscArgs = New-Object System.Collections.Generic.List[string]
$CscArgs.Add("/nologo")
$CscArgs.Add("/target:winexe")
$CscArgs.Add("/optimize+")
$CscArgs.Add("/out:$OutputExe")
$CscArgs.Add("/reference:System.dll")
$CscArgs.Add("/reference:System.Windows.Forms.dll")

$DistPrefixLen = $DistDir.TrimEnd('\', '/').Length + 1
foreach ($FileItem in $DistFiles) {
    $LogicalName = $FileItem.FullName.Substring($DistPrefixLen).Replace('\', '/')
    $CscArgs.Add("/resource:$($FileItem.FullName),$LogicalName")
}

$CscArgs.Add($SourceFile)

& $CscExe $CscArgs.ToArray()
if ($LASTEXITCODE -ne 0) {
    Write-Error "csc.exe failed with exit code $LASTEXITCODE"
    exit $LASTEXITCODE
}

$ExeInfo = Get-Item -LiteralPath $OutputExe
Write-Host ("Built {0} ({1:N0} bytes, {2} embedded assets)" -f $ExeInfo.FullName, $ExeInfo.Length, $DistFiles.Count)
