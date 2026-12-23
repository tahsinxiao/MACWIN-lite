<#
.SYNOPSIS
  Read-only field-validation capture for MACWIN Lite. No admin required.
  Collects OS/CPU/RAM/GPU/display/drive/battery/power-plan and MACWIN /
  WinRust process presence. No usernames, serials, GUIDs, network details
  or personal files. Missing values are reported as null, never invented.

.EXAMPLE
  .\scripts\capture-validation.ps1 -OutputDir .\validation -Label baseline
  .\scripts\capture-validation.ps1 -OutputDir .\validation -Label macwin-running
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][ValidateNotNullOrEmpty()][string]$OutputDir,
    [ValidatePattern('^[A-Za-z0-9][A-Za-z0-9._-]*$')][string]$Label = "capture"
)

function Safe($block) {
    try { & $block } catch { $null }
}

$os = Safe { Get-CimInstance Win32_OperatingSystem }
$cpu = Safe { Get-CimInstance Win32_Processor | Select-Object -First 1 }
$gpu = Safe { Get-CimInstance Win32_VideoController | Select-Object -First 1 }
$battery = Safe { Get-CimInstance Win32_Battery | Select-Object -First 1 }
$drive = Safe {
    $sys = $env:SystemDrive
    Get-CimInstance Win32_LogicalDisk -Filter "DeviceID='$sys'"
}
$powerPlan = Safe {
    (powercfg /getactivescheme) -replace '.*\((.*)\).*', '$1'
}

function ProcInfo($name) {
    $p = Get-Process -Name $name -ErrorAction SilentlyContinue | Select-Object -First 1
    if (-not $p) { return @{ present = $false } }
    @{
        present        = $true
        pid            = $p.Id
        working_set_mb = [math]::Round($p.WorkingSet64 / 1MB, 1)
        private_mb     = [math]::Round($p.PrivateMemorySize64 / 1MB, 1)
        cpu_seconds    = [math]::Round($p.CPU, 2)
    }
}

$result = [ordered]@{
    label               = $Label
    captured_at         = (Get-Date).ToString('o')
    windows_caption     = if ($os) { $os.Caption } else { $null }
    windows_version     = if ($os) { $os.Version } else { $null }
    windows_build       = if ($os) { $os.BuildNumber } else { $null }
    cpu                 = if ($cpu) { $cpu.Name.Trim() } else { $null }
    ram_total_mb        = if ($os) { [math]::Round($os.TotalVisibleMemorySize / 1024) } else { $null }
    ram_available_mb    = if ($os) { [math]::Round($os.FreePhysicalMemory / 1024) } else { $null }
    gpu                 = if ($gpu) { $gpu.Name } else { $null }
    gpu_driver          = if ($gpu) { $gpu.DriverVersion } else { $null }
    display_resolution  = if ($gpu -and $gpu.CurrentHorizontalResolution) {
        "$($gpu.CurrentHorizontalResolution)x$($gpu.CurrentVerticalResolution)"
    } else { $null }
    system_drive        = $env:SystemDrive
    drive_capacity_gb   = if ($drive) { [math]::Round($drive.Size / 1GB, 1) } else { $null }
    drive_free_gb       = if ($drive) { [math]::Round($drive.FreeSpace / 1GB, 1) } else { $null }
    battery_percent     = if ($battery) { $battery.EstimatedChargeRemaining } else { $null }
    power_plan          = $powerPlan
    macwin_desktop      = ProcInfo 'macwin-desktop'
    macwin_files        = ProcInfo 'macwin-files'
    winrust             = ProcInfo 'WinRust'
    explorer            = ProcInfo 'explorer'
}

if (-not (Test-Path $OutputDir)) {
    New-Item -ItemType Directory -Path $OutputDir | Out-Null
}
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$file = Join-Path $OutputDir "capture-$Label-$stamp.json"
$result | ConvertTo-Json -Depth 4 | Out-File -FilePath $file -Encoding utf8
Write-Host "Wrote $file"
$result | ConvertTo-Json -Depth 4
