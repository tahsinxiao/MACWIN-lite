<#
.SYNOPSIS
  Sample a process's working set, private memory and CPU time to CSV.
  Read-only: does not modify the system. Run on the Windows test machine.

.DESCRIPTION
  Output is culture-independent CSV (invariant decimal point) written via
  Export-Csv. Columns: timestamp (ISO 8601), process, pid, working_set_mb,
  private_mb, cpu_seconds. If the process is not running, a warning is
  printed per sample and no row is written for that sample; the script
  still completes. See docs/measurement-plan.md for interpretation.

.EXAMPLE
  .\scripts\measure.ps1 -ProcessName macwin-desktop -Samples 30 -IntervalSeconds 10
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [ValidateNotNullOrEmpty()]
    [string]$ProcessName,

    [ValidateRange(1, 10000)]
    [int]$Samples = 30,

    [ValidateRange(1, 3600)]
    [int]$IntervalSeconds = 10,

    [ValidateNotNullOrEmpty()]
    [string]$OutFile = "measure-$ProcessName.csv"
)

$invariant = [System.Globalization.CultureInfo]::InvariantCulture
$rows = [System.Collections.Generic.List[object]]::new()

for ($i = 0; $i -lt $Samples; $i++) {
    $procs = Get-Process -Name $ProcessName -ErrorAction SilentlyContinue
    if (-not $procs) {
        Write-Warning "Process '$ProcessName' not running (sample $($i + 1)/$Samples)"
    }
    foreach ($p in $procs) {
        $row = [pscustomobject]@{
            timestamp      = (Get-Date).ToString('o', $invariant)
            process        = $p.ProcessName
            pid            = $p.Id
            working_set_mb = [math]::Round($p.WorkingSet64 / 1MB, 1).ToString($invariant)
            private_mb     = [math]::Round($p.PrivateMemorySize64 / 1MB, 1).ToString($invariant)
            cpu_seconds    = [math]::Round($p.CPU, 2).ToString($invariant)
        }
        $rows.Add($row)
        Write-Host "$($row.timestamp) $($row.process) pid=$($row.pid) ws=$($row.working_set_mb)MB private=$($row.private_mb)MB cpu=$($row.cpu_seconds)s"
    }
    if ($i -lt $Samples - 1) { Start-Sleep -Seconds $IntervalSeconds }
}

if ($rows.Count -gt 0) {
    $rows | Export-Csv -Path $OutFile -NoTypeInformation -Encoding utf8
    Write-Host "Wrote $($rows.Count) row(s) to $OutFile"
} else {
    Write-Warning "No samples collected; '$OutFile' not written. Is '$ProcessName' running?"
}
