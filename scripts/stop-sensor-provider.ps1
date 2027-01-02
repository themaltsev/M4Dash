# Stop only orphaned M4Dash sensor PowerShell processes before replacing the DLL.
$ErrorActionPreference = 'Stop'
$processes = @(Get-CimInstance Win32_Process -Filter "Name = 'powershell.exe' OR Name = 'pwsh.exe'")
foreach ($process in $processes) {
    $cmd = [string]$process.CommandLine
    if ($cmd -match '(?i)(^|[\\/\s"\x27])hardware-sensors\.ps1([\s"\x27]|$)' -and
        $cmd -match '(?i)M4Dash|M4 PC Monitor') {
        try {
            Stop-Process -Id $process.ProcessId -Force -ErrorAction Stop
            Write-Output "Stopped M4Dash sensor process $($process.ProcessId)"
        } catch {
            Write-Warning "Could not stop M4Dash sensor process $($process.ProcessId): $_"
        }
    }
}
