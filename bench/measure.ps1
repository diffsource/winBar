<#
Samples a running winBar (C# or Rust build) and Explorer: memory and CPU time over a window.

  .\bench\measure.ps1 -Label csharp -Seconds 600
  .\bench\measure.ps1 -Label rust -Seconds 600 -Start ..\rust\target\x86_64-pc-windows-msvc\release\TaskbarTweaker.exe

-Start launches the given exe with --tray first (no other TaskbarTweaker may run) and records the
time until its message loop is idle. Each run appends one JSON line to bench\results.jsonl.
Leave the PC idle while it runs: CPU time includes whatever the taskbar has to react to.
#>
param(
    [Parameter(Mandatory)] [string] $Label,
    [int] $Seconds = 600,
    [string] $Start
)
$ErrorActionPreference = 'Stop'

$startupMs = $null
if ($Start) {
    if (Get-Process TaskbarTweaker -ErrorAction SilentlyContinue) { throw 'Another TaskbarTweaker is running. Stop it with --exit first.' }
    $watch = [Diagnostics.Stopwatch]::StartNew()
    $p = Start-Process (Resolve-Path $Start) -ArgumentList '--tray' -PassThru
    $null = $p.WaitForInputIdle(10000)
    $startupMs = $watch.ElapsedMilliseconds
    Start-Sleep -Seconds 5   # let injection and the first refresh settle before sampling
}

function Get-Sample($name) {
    $p = Get-Process $name -ErrorAction SilentlyContinue | Select-Object -First 1
    if (-not $p) { throw "$name is not running" }
    $p.Refresh()
    [pscustomobject]@{ Id = $p.Id; Cpu = $p.TotalProcessorTime.TotalMilliseconds; Private = $p.PrivateMemorySize64; WorkingSet = $p.WorkingSet64; Handles = $p.HandleCount; Threads = $p.Threads.Count; Version = $p.MainModule.FileVersionInfo.FileVersion }
}

$app0 = Get-Sample TaskbarTweaker
$exp0 = Get-Sample explorer
$peak = 0
for ($i = 0; $i -lt $Seconds; $i++) {
    Start-Sleep -Seconds 1
    $peak = [math]::Max($peak, (Get-Sample TaskbarTweaker).Private)
}
$app1 = Get-Sample TaskbarTweaker
$exp1 = Get-Sample explorer
if ($app0.Id -ne $app1.Id) { throw 'TaskbarTweaker restarted during the measurement' }

$result = [ordered]@{
    label           = $Label
    date            = (Get-Date).ToString('s')
    seconds         = $Seconds
    version         = $app1.Version
    startup_ms      = $startupMs
    private_mb      = [math]::Round($app1.Private / 1MB, 1)
    private_peak_mb = [math]::Round($peak / 1MB, 1)
    working_set_mb  = [math]::Round($app1.WorkingSet / 1MB, 1)
    handles         = $app1.Handles
    threads         = $app1.Threads
    cpu_ms          = [math]::Round($app1.Cpu - $app0.Cpu)
    explorer_cpu_ms = [math]::Round($exp1.Cpu - $exp0.Cpu)
    explorer_private_mb = [math]::Round($exp1.Private / 1MB, 1)
}
$result | ConvertTo-Json -Compress | Add-Content (Join-Path $PSScriptRoot 'results.jsonl') -Encoding utf8
[pscustomobject]$result
