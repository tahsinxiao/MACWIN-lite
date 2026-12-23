<#
.SYNOPSIS
  MACWIN Ultra Lite image customization engine (Phase 5).
  Operates ONLY on a user-supplied licensed Windows source copy.
  Never modifies install-base.wim (rollback image); works on install.wim.
  Default is -WhatIf dry-run planning; pass -Apply to execute DISM steps.

.EXAMPLE
  .\scripts\image\Build-MacwinImage.ps1 -WorkDir C:\MACWIN
  .\scripts\image\Build-MacwinImage.ps1 -WorkDir C:\MACWIN -Apply
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param(
    [Parameter(Mandatory = $true)][string]$WorkDir,
    [string]$Manifest = "$PSScriptRoot\..\..\image\manifests\ultra-lite-v0.1.json",
    [int]$Index = 1,
    [switch]$Apply,
    [switch]$MakeIso
)

$ErrorActionPreference = 'Stop'
$logDir = Join-Path $WorkDir 'logs'
if (-not (Test-Path $logDir)) { New-Item -ItemType Directory -Path $logDir | Out-Null }
$log = Join-Path $logDir ("build-{0}.log" -f (Get-Date -Format 'yyyyMMdd-HHmmss'))
function Log($msg) {
    $line = "[{0}] {1}" -f (Get-Date -Format o), $msg
    Write-Host $line
    Add-Content -Path $log -Value $line
}

$baseWim = Join-Path $WorkDir 'install-base.wim'
$wim = Join-Path $WorkDir 'install.wim'
$mount = Join-Path $WorkDir 'mount'
foreach ($p in @($baseWim, $wim, $Manifest)) {
    if (-not (Test-Path $p)) { throw "Required path missing: $p" }
}
$m = Get-Content $Manifest -Raw | ConvertFrom-Json
if ($m.schema -ne 1) { throw "Unsupported manifest schema: $($m.schema)" }
Log "Manifest $($m.name) $($m.version); keep=$($m.keep.Count) removeApps=$($m.removeProvisionedApps.Count) tweaks=$($m.registryTweaks.Count) services=$($m.services.Count)"

# Safety: protected ids must be in keep list, never in removal lists.
$protected = @('defender','firewall','windows-update','uac','networking','drivers','store-dependencies','winre')
foreach ($id in $protected) {
    if ($m.keep.id -notcontains $id) { throw "Manifest missing protected KEEP: $id" }
}

function Invoke-Dism([string[]]$DismArgs) {
    Log ("dism " + ($DismArgs -join ' '))
    if (-not $Apply) { Log '  (dry-run, not executed)'; return }
    & dism.exe @DismArgs
    if ($LASTEXITCODE -ne 0) { throw "DISM failed ($LASTEXITCODE): $($DismArgs -join ' ')" }
}

try {
    Invoke-Dism @('/Mount-Wim', "/WimFile:$wim", "/Index:$Index", "/MountDir:$mount")
    # Inventory before changes (dependency check evidence).
    Invoke-Dism @("/Image:$mount", '/Get-ProvisionedAppxPackages')
    foreach ($app in $m.removeProvisionedApps) {
        # Match exact provisioned package names at apply time on the Acer;
        # pattern is the package family prefix from the manifest.
        Log "Deprovision candidate: $($app.pattern) — $($app.reason)"
        if ($Apply) {
            $pkgs = Get-AppxProvisionedPackage -Path $mount |
                Where-Object { $_.PackageName -like "$($app.pattern)*" }
            foreach ($pkg in $pkgs) {
                Log "Removing provisioned: $($pkg.PackageName)"
                Remove-AppxProvisionedPackage -Path $mount -PackageName $pkg.PackageName | Out-Null
            }
            if (-not $pkgs) { Log "  not present, skipped: $($app.pattern)" }
        }
    }
    foreach ($t in $m.registryTweaks) {
        Log "Registry tweak $($t.id): $($t.key)\$($t.name)=$($t.value) rollback: $($t.rollback)"
        if ($Apply) {
            # Default-user hive inside mounted image.
            $hive = Join-Path $mount 'Users\Default\NTUSER.DAT'
            & reg.exe load 'HKLM\MACWIN_DEFAULT' $hive | Out-Null
            try {
                & reg.exe add "HKLM\MACWIN_DEFAULT\$($t.key)" /v $t.name /t REG_DWORD /d $t.value /f | Out-Null
            } finally {
                & reg.exe unload 'HKLM\MACWIN_DEFAULT' | Out-Null
            }
        }
    }
    Invoke-Dism @("/Image:$mount", '/Get-ProvisionedAppxPackages')
    if ($Apply) {
        Invoke-Dism @('/Unmount-Wim', "/MountDir:$mount", '/Commit')
    } else {
        Log 'Dry-run complete. Re-run with -Apply to execute. Mount was not committed.'
        Invoke-Dism @('/Unmount-Wim', "/MountDir:$mount", '/Discard')
    }
} catch {
    Log "ERROR: $_"
    Log 'Attempting discard-unmount for recovery; install-base.wim untouched.'
    if ($Apply) { & dism.exe /Unmount-Wim /MountDir:$mount /Discard }
    throw
}

if ($MakeIso) {
    # Requires Windows ADK Deployment Tools (oscdimg). Source tree must
    # contain boot\etfsboot.com and efi\microsoft\boot\efisys.bin from the
    # user's own extracted media; Setup/boot/WinRE files preserved as-is.
    $src = Join-Path $WorkDir 'iso-source'
    $iso = Join-Path $WorkDir 'MACWIN-UltraLite-v0.1.iso'
    $oscdimg = Get-Command oscdimg.exe -ErrorAction SilentlyContinue
    if (-not $oscdimg) { throw 'oscdimg.exe not found. Install Windows ADK Deployment Tools.' }
    $bootData = '2#p0,e,b"{0}\boot\etfsboot.com"#pEF,e,b"{0}\efi\microsoft\boot\efisys.bin"' -f $src
    Log "oscdimg -> $iso"
    if ($Apply) {
        & oscdimg.exe -m -o -u2 -udfver102 "-bootdata:$bootData" $src $iso
        if ($LASTEXITCODE -ne 0) { throw "oscdimg failed ($LASTEXITCODE)" }
    } else {
        Log '  (dry-run, ISO not created)'
    }
}
Log 'Done.'
