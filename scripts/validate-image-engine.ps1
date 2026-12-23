<#
.SYNOPSIS
  Parse-check the image engine (CI scans scripts/*.ps1; this brings
  scripts/image/Build-MacwinImage.ps1 under the same parser validation
  when run, and documents the exact CI change still needed).
#>
$engine = Join-Path $PSScriptRoot 'image\Build-MacwinImage.ps1'
$tokens = $null; $errors = $null
[System.Management.Automation.Language.Parser]::ParseFile($engine, [ref]$tokens, [ref]$errors) | Out-Null
if ($errors.Count -gt 0) {
    $errors | ForEach-Object { Write-Error $_.Message }
    throw "PowerShell syntax validation failed: $engine"
}
$bytes = [System.IO.File]::ReadAllBytes($engine)
if ($bytes | Where-Object { $_ -gt 127 }) {
    throw "Non-ASCII byte in $engine (Windows PowerShell 5.1 encoding safety)"
}
Write-Host "PowerShell syntax OK (ASCII-only): $engine"
