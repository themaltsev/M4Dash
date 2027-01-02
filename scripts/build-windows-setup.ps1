param([string]$Configuration = "release", [string]$TargetTriple = "x86_64-pc-windows-gnu")
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$version = (Select-String -Path (Join-Path $root 'Cargo.toml') -Pattern '^version\s*=\s*"([^"]+)"').Matches[0].Groups[1].Value
$portableBuilder = Join-Path $PSScriptRoot 'package-portable.ps1'
& $portableBuilder -Configuration $Configuration -TargetTriple $TargetTriple
$stage = Join-Path $root "artifacts\M4Dash-Portable-v$version-x64"
$webView2Loader = Join-Path $stage 'WebView2Loader.dll'
if (!(Test-Path -LiteralPath $webView2Loader) -or (Get-Item -LiteralPath $webView2Loader).Length -le 0) { throw 'Portable stage is missing WebView2Loader.dll; refusing to build Setup.' }
$makensisCommand = Get-Command 'makensis.exe' -ErrorAction SilentlyContinue
if (!$makensisCommand) { $makensisCommand = Get-Command 'makensis' -ErrorAction SilentlyContinue }
$makensisPath = if ($makensisCommand) { $makensisCommand.Source } else { $null }
if (!$makensisPath) {
  $knownPath = Join-Path ${env:ProgramFiles(x86)} 'NSIS\makensis.exe'
  if (Test-Path -LiteralPath $knownPath) { $makensisPath = $knownPath }
}
if (!$makensisPath) { throw 'NSIS 3 is required. Install it from https://nsis.sourceforge.io/Download and rerun this script.' }
Push-Location $root
try {
  & $makensisPath /INPUTCHARSET UTF8 /NOCD "/DAPP_VERSION=$version" 'installer\M4Dash.nsi'
  if ($LASTEXITCODE -ne 0) { throw "makensis failed with exit code $LASTEXITCODE" }
} finally { Pop-Location }
$setup = Join-Path $root "artifacts\M4Dash-Setup-$version-x64.exe"
if (!(Test-Path -LiteralPath $setup) -or (Get-Item -LiteralPath $setup).Length -le 0) { throw 'NSIS did not produce a non-empty Setup executable.' }
$hash = (Get-FileHash -LiteralPath $setup -Algorithm SHA256).Hash.ToLowerInvariant()
Set-Content -LiteralPath "$setup.sha256" -Value "$hash  $(Split-Path -Leaf $setup)" -Encoding ascii
Get-Item -LiteralPath $setup | Select-Object FullName, Length
Get-FileHash -LiteralPath $setup -Algorithm SHA256
