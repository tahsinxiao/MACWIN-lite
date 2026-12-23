<#
.SYNOPSIS
  Validate Ultra Lite manifest invariants (CI-friendly, read-only).
#>
[CmdletBinding()]
param(
    [string]$Manifest = "$PSScriptRoot\..\image\manifests\ultra-lite-v0.1.json"
)
$m = Get-Content $Manifest -Raw | ConvertFrom-Json
if ($m.schema -ne 1) { throw "Unsupported schema $($m.schema)" }
$protected = @('defender','firewall','windows-update','uac','networking','drivers','store-dependencies','winre')
foreach ($id in $protected) {
    if ($m.keep.id -notcontains $id) { throw "Missing protected KEEP: $id" }
}
foreach ($app in $m.removeProvisionedApps) {
    if (-not $app.pattern -or -not $app.reason) { throw "Removal entry missing pattern/reason" }
}
foreach ($t in $m.registryTweaks) {
    if (-not $t.rollback) { throw "Tweak $($t.id) missing rollback" }
}
if ($m.services.Count -ne 0) { throw 'v0.1 must not disable services' }
Write-Host "Manifest OK: $($m.name) $($m.version)"
