param([Parameter(Mandatory = $true)][string]$Destination)
$ErrorActionPreference = 'Stop'

function Assert-X64Pe32Plus([string]$Path) {
    if (!(Test-Path -LiteralPath $Path) -or (Get-Item -LiteralPath $Path).Length -le 0) {
        throw "WebView2Loader.dll is missing or empty: $Path"
    }
    $stream = [System.IO.File]::OpenRead($Path)
    $reader = [System.IO.BinaryReader]::new($stream)
    try {
        if ($reader.ReadUInt16() -ne 0x5A4D) { throw 'WebView2Loader.dll has no MZ header.' }
        $stream.Position = 0x3C
        $peOffset = $reader.ReadUInt32()
        if ([long]$peOffset + 26 -gt $stream.Length) { throw 'WebView2Loader.dll has a truncated PE header.' }
        $stream.Position = [long]$peOffset
        if ($reader.ReadUInt32() -ne 0x00004550) { throw 'WebView2Loader.dll has no PE signature.' }
        $machine = $reader.ReadUInt16()
        $stream.Position = [long]$peOffset + 24
        $optionalMagic = $reader.ReadUInt16()
        if ($machine -ne 0x8664 -or $optionalMagic -ne 0x020B) {
            throw ('WebView2Loader.dll must be PE32+ x86-64 (machine=0x{0:X4}, optional=0x{1:X4}).' -f $machine, $optionalMagic)
        }
    } finally {
        $reader.Dispose()
    }
}

$versionPath = Join-Path $PSScriptRoot 'webview2-loader.version'
$version = (Get-Content -LiteralPath $versionPath -Raw).Trim()
if ($version -notmatch '^\d+\.\d+\.\d+\.\d+$') { throw "Invalid WebView2 NuGet version: $version" }
$packageName = "microsoft.web.webview2.$version.nupkg"
$packageUrl = "https://api.nuget.org/v3-flatcontainer/microsoft.web.webview2/$version/$packageName"
$tempRoot = Join-Path ([System.IO.Path]::GetTempPath()) ("M4Dash-WebView2Loader-" + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force -Path $tempRoot | Out-Null
try {
    $packagePath = Join-Path $tempRoot $packageName
    $sourcePath = Join-Path $tempRoot 'WebView2Loader.dll'
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
    Invoke-WebRequest -Uri $packageUrl -OutFile $packagePath -UseBasicParsing
    if (!(Test-Path -LiteralPath $packagePath) -or (Get-Item -LiteralPath $packagePath).Length -lt 10000) {
        throw 'Official Microsoft.Web.WebView2 NuGet package is missing or too small.'
    }

    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $archive = [System.IO.Compression.ZipFile]::OpenRead($packagePath)
    try {
        $entry = $archive.GetEntry('runtimes/win-x64/native/WebView2Loader.dll')
        if (!$entry -or $entry.Length -le 0) { throw 'Official NuGet package has no x64 WebView2Loader.dll.' }
        $inputStream = $entry.Open()
        $outputStream = [System.IO.File]::Create($sourcePath)
        try { $inputStream.CopyTo($outputStream) }
        finally { $outputStream.Dispose(); $inputStream.Dispose() }
    } finally { $archive.Dispose() }

    Assert-X64Pe32Plus $sourcePath
    $destinationPath = [System.IO.Path]::GetFullPath($Destination)
    $destinationDirectory = [System.IO.Path]::GetDirectoryName($destinationPath)
    if (!(Test-Path -LiteralPath $destinationDirectory)) { New-Item -ItemType Directory -Force -Path $destinationDirectory | Out-Null }
    Copy-Item -LiteralPath $sourcePath -Destination $destinationPath -Force
    Assert-X64Pe32Plus $destinationPath
} finally {
    Remove-Item -LiteralPath $tempRoot -Recurse -Force -ErrorAction SilentlyContinue
}
