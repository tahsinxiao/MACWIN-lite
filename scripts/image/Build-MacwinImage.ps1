<#
.SYNOPSIS
  MACWIN Ultra Lite image customization engine (Phase 5, hardened).
  Operates ONLY on a user-supplied licensed Windows source copy.
  Never modifies install-base.wim. Dry-run by default; -Apply executes.
  -Apply -MakeIso stages install.wim into iso-source\sources (with backup
  of any existing file) and builds a BIOS+UEFI bootable ISO via ADK oscdimg.
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param(
    [string]$WorkDir = 'C:\MACWIN',
    [string]$Manifest = "$PSScriptRoot\..\..\image\manifests\ultra-lite-v0.1.json",
    [int]$Index = 1,
    [switch]$Apply,
    [switch]$MakeIso,
    [switch]$SelfTest
)

$ErrorActionPreference = 'Stop'

# --- Pure helpers (unit-tested via -SelfTest) ---
function Get-BootData([string]$Src) {
    # ADK oscdimg syntax: -bootdata:2#p0,e,b<etfsboot>#pEF,e,b<efisys>
    # Paths quoted individually for spaces; passed as ONE argument.
    '2#p0,e,b"{0}\boot\etfsboot.com"#pEF,e,b"{0}\efi\microsoft\boot\efisys.bin"' -f $Src
}
function Test-RemovalMatch([string]$PackageName, [string]$Pattern) {
    $PackageName -like "$Pattern*"
}
function Test-ProtectedManifest($m) {
    $protected = @('defender','firewall','windows-update','uac','networking','drivers','store-dependencies','winre')
    foreach ($id in $protected) {
        if ($m.keep.id -notcontains $id) { throw "Manifest missing protected KEEP: $id" }
    }
    if ($m.services.Count -ne 0) { throw 'Zero-service-disabling policy violated' }
    $true
}

if ($SelfTest) {
    $bd = Get-BootData 'C:\MACWIN\iso-source'
    if ($bd -ne '2#p0,e,b"C:\MACWIN\iso-source\boot\etfsboot.com"#pEF,e,b"C:\MACWIN\iso-source\efi\microsoft\boot\efisys.bin"') {
        throw "BootData mismatch: $bd"
    }
    $bdSpaces = Get-BootData 'C:\MACWIN Build\iso source'
    if ($bdSpaces -ne '2#p0,e,b"C:\MACWIN Build\iso source\boot\etfsboot.com"#pEF,e,b"C:\MACWIN Build\iso source\efi\microsoft\boot\efisys.bin"') {
        throw "BootData spaces mismatch: $bdSpaces"
    }
    if ($bd.Contains('\"')) { throw 'BootData contains literal backslash-quote' }
    if (-not (Test-RemovalMatch 'Microsoft.BingNews_1.0_x64__8wekyb3d8bbwe' 'Microsoft.BingNews')) { throw 'match failed' }
    if (Test-RemovalMatch 'Microsoft.WindowsStore_1.0' 'Microsoft.BingNews') { throw 'false match' }
    $m = Get-Content $Manifest -Raw | ConvertFrom-Json
    if ($m.schema -ne 1) { throw 'schema' }
    Test-ProtectedManifest $m | Out-Null
    Write-Host 'SelfTest OK'
    return
}

$logDir = Join-Path $WorkDir 'logs'
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
function Log($msg) {
    $line = "[{0}] {1}" -f (Get-Date -Format o), $msg
    Write-Host $line
    if ($Apply) {
        if (-not (Test-Path $logDir)) { New-Item -ItemType Directory -Path $logDir | Out-Null }
        Add-Content -Path (Join-Path $logDir "build-$stamp.log") -Value $line
    }
}

$baseWim = Join-Path $WorkDir 'install-base.wim'
$wim = Join-Path $WorkDir 'install.wim'
$mount = Join-Path $WorkDir 'mount'
$isoSrc = Join-Path $WorkDir 'iso-source'

# --- Preflight (strict; runs in dry-run too, modifies nothing) ---
foreach ($p in @($baseWim, $wim, $Manifest)) {
    if (-not (Test-Path $p)) { throw "Preflight: required path missing: $p" }
}
$m = Get-Content $Manifest -Raw | ConvertFrom-Json
if ($m.schema -ne 1) { throw "Unsupported manifest schema: $($m.schema)" }
Test-ProtectedManifest $m | Out-Null
if ($Apply) {
    $admin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
        ).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
    if (-not $admin) { throw 'Preflight: -Apply requires an elevated (Administrator) PowerShell.' }
    $free = (Get-PSDrive -Name (Split-Path $WorkDir -Qualifier).TrimEnd(':')).Free
    $need = (Get-Item $wim).Length * 4  # backup + mount scratch + staged copy + ISO
    if ($free -lt $need) { throw "Preflight: insufficient disk space (free $free, need ~$need)" }
    if ((Test-Path $mount) -and (Get-ChildItem $mount -Force | Select-Object -First 1)) {
        throw "Preflight: mount dir not empty (stale mount?): $mount -- inspect, then dism /Cleanup-Wim"
    }
}
if ($MakeIso) {
    foreach ($p in @($isoSrc,
            (Join-Path $isoSrc 'boot\etfsboot.com'),
            (Join-Path $isoSrc 'efi\microsoft\boot\efisys.bin'),
            (Join-Path $isoSrc 'sources'))) {
        if (-not (Test-Path $p)) { throw "Preflight: ISO source missing: $p" }
    }
    if (-not (Get-Command oscdimg.exe -ErrorAction SilentlyContinue)) {
        throw 'Preflight: oscdimg.exe not found. Install Windows ADK Deployment Tools.'
    }
}
Log "Preflight OK. Manifest $($m.name) $($m.version); keep=$($m.keep.Count) removeApps=$($m.removeProvisionedApps.Count) tweaks=$($m.registryTweaks.Count) services=0 Apply=$Apply MakeIso=$MakeIso"

function Invoke-Dism([string[]]$DismArgs) {
    Log ("dism " + ($DismArgs -join ' '))
    if (-not $Apply) { Log '  (dry-run)'; return }
    & dism.exe @DismArgs
    if ($LASTEXITCODE -ne 0) { throw "DISM failed ($LASTEXITCODE): $($DismArgs -join ' ')" }
}

$mounted = $false
$removed = @()
$wimBackup = $null
if ($Apply) {
    $wimBackup = "$wim.bak-$stamp"
    Log "Backing up working WIM -> $wimBackup (restore: Copy-Item '$wimBackup' '$wim' -Force)"
    Copy-Item $wim $wimBackup
}
try {
    if (-not $Apply) {
        Log 'PLAN: mount install.wim, inventory, deprovision:'
        $m.removeProvisionedApps | ForEach-Object { Log "  remove $($_.pattern) -- $($_.reason)" }
        $m.registryTweaks | ForEach-Object { Log "  tweak $($_.id) rollback: $($_.rollback)" }
        Log 'PLAN: commit, verify remount, stage to iso-source\sources (backup existing), oscdimg ISO.'
        Log 'Dry-run complete: nothing modified.'
        return
    }
    if (-not (Test-Path $mount)) { New-Item -ItemType Directory -Path $mount | Out-Null }
    Invoke-Dism @('/Mount-Wim', "/WimFile:$wim", "/Index:$Index", "/MountDir:$mount")
    $mounted = $true
    $before = Get-AppxProvisionedPackage -Path $mount
    $before | Select-Object PackageName |
        Export-Csv (Join-Path $logDir "apps-before-$stamp.csv") -NoTypeInformation
    foreach ($app in $m.removeProvisionedApps) {
        $pkgs = $before | Where-Object { Test-RemovalMatch $_.PackageName $app.pattern }
        foreach ($pkg in $pkgs) {
            Log "Removing provisioned: $($pkg.PackageName)"
            Remove-AppxProvisionedPackage -Path $mount -PackageName $pkg.PackageName | Out-Null
            $removed += $pkg.PackageName
        }
        if (-not $pkgs) { Log "  not present, skipped: $($app.pattern)" }
    }
    foreach ($t in $m.registryTweaks) {
        Log "Registry tweak $($t.id) rollback: $($t.rollback)"
        $hive = Join-Path $mount 'Users\Default\NTUSER.DAT'
        & reg.exe load 'HKLM\MACWIN_DEFAULT' $hive | Out-Null
        if ($LASTEXITCODE -ne 0) { throw "reg load failed for $($t.id)" }
        try {
            & reg.exe add "HKLM\MACWIN_DEFAULT\$($t.key)" /v $t.name /t REG_DWORD /d $t.value /f | Out-Null
            if ($LASTEXITCODE -ne 0) { throw "reg add failed for $($t.id)" }
        } finally {
            & reg.exe unload 'HKLM\MACWIN_DEFAULT' | Out-Null
        }
    }
    $after = Get-AppxProvisionedPackage -Path $mount
    $after | Select-Object PackageName |
        Export-Csv (Join-Path $logDir "apps-after-$stamp.csv") -NoTypeInformation
    Log "Removal summary: $($removed.Count) removed: $($removed -join ', ')"
    Invoke-Dism @('/Unmount-Wim', "/MountDir:$mount", '/Commit')
    $mounted = $false
    # Verify committed WIM reopens and is queryable.
    Invoke-Dism @('/Mount-Wim', "/WimFile:$wim", "/Index:$Index", "/MountDir:$mount", '/ReadOnly')
    $mounted = $true
    $verify = Get-AppxProvisionedPackage -Path $mount
    Log "Verify remount OK: $($verify.Count) provisioned apps remain."
    Invoke-Dism @('/Unmount-Wim', "/MountDir:$mount", '/Discard')
    $mounted = $false
} catch {
    Log "ERROR: $_"
    if ($wimBackup) { Log "Working-WIM backup preserved: $wimBackup (restore: Copy-Item '$wimBackup' '$wim' -Force)" }
    if ($mounted) {
        Log 'Rollback: discard-unmount; install-base.wim untouched.'
        & dism.exe /Unmount-Wim /MountDir:$mount /Discard
    }
    throw
}

if ($MakeIso) {
    $dest = Join-Path $isoSrc 'sources\install.wim'
    if (Test-Path $dest) {
        $backup = "$dest.bak-$stamp"
        Log "Backing up existing staged WIM -> $backup"
        Copy-Item $dest $backup
    }
    Log "Staging $wim -> $dest"
    Copy-Item $wim $dest -Force
    $iso = Join-Path $WorkDir 'MACWIN-UltraLite-v0.1.iso'
    $bootData = Get-BootData $isoSrc
    Log "oscdimg -bootdata:$bootData -> $iso"
    & oscdimg.exe -m -o -u2 -udfver102 "-bootdata:$bootData" $isoSrc $iso
    if ($LASTEXITCODE -ne 0) { throw "oscdimg failed ($LASTEXITCODE); staged WIM left in place, backups preserved: $wimBackup" }
    Log "ISO created: $iso (NOT boot-tested yet)"
}
Log 'Done.'
