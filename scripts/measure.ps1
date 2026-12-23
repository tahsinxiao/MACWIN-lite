<#
.SYNOPSIS
  Sample a process's working set, private memory and CPU time to CSV.
  Read-only: does not modify the system. Run on the Windows test machine.

.EXAMPLE
  .\scripts\measure.ps1 -ProcessName macwin-desktop -Samples 30 -IntervalSeconds 10
#>
param(
    [Parameter(Mandatory = $true)][string]$ProcessName,
    [int]$Samples = 30,
    [int]$IntervalSeconds = 10,
    [string]$OutFile = "measure-$ProcessName.csv"
)

"timestamp,process,pid,working_set_mb,private_mb,cpu_seconds" | Out-File $OutFile -Encoding utf8
for ($i = 0; $i -lt $Samples; $i++) {
    $procs = Get-Process -Name $ProcessName -ErrorAction SilentlyContinue
    if (-not $procs) {
        Write-Warning "Process '$ProcessName' not running (sample $i)"
    }
    foreach ($p in $procs) {
        $row = "{0},{1},{2},{3:N1},{4:N1},{5:N2}" -f `
            (Get-Date -Format o), $p.ProcessName, $p.Id, `
            ($p.WorkingSet64 / 1MB), ($p.PrivateMemorySize64 / 1MB), $p.CPU
        $row | Out-File $OutFile -Append -Encoding utf8
        Write-Host $row
    }
    if ($i -lt $Samples - 1) { Start-Sleep -Seconds $IntervalSeconds }
}
Write-Host "Wrote $OutFile"
