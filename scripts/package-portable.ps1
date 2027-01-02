param([string]$Configuration = "release", [string]$TargetTriple = "x86_64-pc-windows-gnu")
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$exe = Join-Path $root "target\$TargetTriple\$Configuration\M4Dash.exe"
$icon = Join-Path $root 'assets\M4Dash.ico'
$readme = Join-Path $root 'README_Portable.md'
$sensorScript = Join-Path $root 'assets\hardware-sensors.ps1'
$sensorLibrary = Join-Path $root 'assets\vendor\LibreHardwareMonitorLib.dll'
$sensorLicense = Join-Path $root 'assets\vendor\LICENSE-LibreHardwareMonitor.txt'
$out = Join-Path $root 'artifacts'
if (!(Test-Path -LiteralPath $exe)) { throw "Build output not found: $exe" }
if (!(Test-Path -LiteralPath $icon)) { throw "Portable icon not found: $icon" }
if (!(Test-Path -LiteralPath $readme)) { throw "Portable readme not found: $readme" }
foreach ($file in @($sensorScript, $sensorLibrary, $sensorLicense)) { if (!(Test-Path -LiteralPath $file)) { throw "Portable sensor dependency not found: $file" } }
$frontendDist = Join-Path $root 'assets\dist'
if (!(Test-Path -LiteralPath (Join-Path $frontendDist 'index.html'))) { throw 'Frontend output missing. Generate Nuxt with M4DASH_BASE_URL=/ and copy frontend/.output/public to assets/dist before packaging.' }
New-Item -ItemType Directory -Force -Path $out | Out-Null
$version = (Select-String -Path (Join-Path $root 'Cargo.toml') -Pattern '^version\s*=\s*"([^"]+)"').Matches[0].Groups[1].Value
$stage = Join-Path $out "M4Dash-Portable-v$version-x64"
New-Item -ItemType Directory -Force -Path $stage | Out-Null
$webView2Loader = Join-Path $stage 'WebView2Loader.dll'
& (Join-Path $PSScriptRoot 'download-webview2-loader.ps1') -Destination $webView2Loader
if (!(Test-Path -LiteralPath $webView2Loader) -or (Get-Item -LiteralPath $webView2Loader).Length -le 0) { throw 'Official x64 WebView2Loader.dll was not staged.' }
Copy-Item -LiteralPath $exe -Destination $stage
Copy-Item -LiteralPath $icon -Destination $stage
Copy-Item -LiteralPath $readme -Destination $stage
Copy-Item -LiteralPath $sensorScript -Destination $stage
Copy-Item -LiteralPath $sensorLibrary -Destination $stage
Copy-Item -LiteralPath $sensorLicense -Destination $stage
Copy-Item -LiteralPath (Join-Path $root 'assets\icons') -Destination (Join-Path $stage 'icons') -Recurse -Force
Copy-Item -LiteralPath $frontendDist -Destination (Join-Path $stage 'assets\dist') -Recurse -Force
$zip = Join-Path $out "M4Dash-Portable-v$version-x64.zip"
if (Test-Path $zip) { Remove-Item $zip -Force }
Compress-Archive -Path (Join-Path $stage '*') -DestinationPath $zip
Add-Type -AssemblyName System.IO.Compression.FileSystem
$archive = [System.IO.Compression.ZipFile]::OpenRead($zip)
try {
  $entry = $archive.GetEntry('WebView2Loader.dll')
  if (!$entry -or $entry.Length -ne (Get-Item -LiteralPath $webView2Loader).Length) { throw 'Portable ZIP is missing the staged WebView2Loader.dll.' }
  $entryStream = $entry.Open()
  $sha256 = [System.Security.Cryptography.SHA256]::Create()
  try { $entryHash = [BitConverter]::ToString($sha256.ComputeHash($entryStream)).Replace('-', '').ToLowerInvariant() }
  finally { $entryStream.Dispose(); $sha256.Dispose() }
  $sourceHash = (Get-FileHash -LiteralPath $webView2Loader -Algorithm SHA256).Hash.ToLowerInvariant()
  if ($entryHash -ne $sourceHash) { throw 'Portable ZIP WebView2Loader.dll differs from the validated source DLL.' }
} finally { $archive.Dispose() }
Get-FileHash -Algorithm SHA256 $zip
