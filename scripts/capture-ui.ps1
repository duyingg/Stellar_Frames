param(
    [string]$Executable,
    [string]$OutputDirectory
)

$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'use-dependencies.ps1')
$project = Split-Path $PSScriptRoot -Parent
if (-not $Executable) { $Executable = Join-Path $env:CARGO_TARGET_DIR 'release\stellar-frames.exe' }
if (-not $OutputDirectory) { $OutputDirectory = Join-Path $project 'reports\ui-v0.4.0' }
$exe = (Resolve-Path -LiteralPath $Executable).Path
$output = (New-Item -ItemType Directory -Path $OutputDirectory -Force).FullName
$cases = [ordered]@{
    '01-home' = ''
    '02-outer-orbits' = '--case=full-outer-orbits'
    '03-earth-mars' = '--case=mode-roundtrip'
    '04-live-tail' = '--case=short-tail-fast'
    '05-galaxy' = '--preview=2'
    '06-earth-closeup' = '--case=planet-detail'
    '07-moon-guide' = '--case=moon-frame'
    '08-low-sampling' = '--case=sampling-limit'
    '09-sun-guide' = '--case=earth-mars'
    '10-reference-menu' = '--case=reference-menu'
    '11-display-time' = '--case=display-time'
    '12-small-window' = '--case=small-window'
}
foreach ($name in $cases.Keys) {
    $image = Join-Path $output ($name + '.png')
    $log = Join-Path $output ($name + '.log')
    $arguments = @($cases[$name], ('"--screenshot=' + $image + '"')) | Where-Object { $_ }
    $started = Get-Date
    $app = Start-Process -FilePath $exe -ArgumentList $arguments -WorkingDirectory $project -WindowStyle Hidden -PassThru -RedirectStandardError $log
    if (-not $app.WaitForExit(30000)) {
        Stop-Process -Id $app.Id -ErrorAction SilentlyContinue
        throw "Capture timed out: $name"
    }
    if ($app.ExitCode -ne 0 -or -not (Test-Path -LiteralPath $image) -or
        (Get-Item -LiteralPath $image).LastWriteTime -lt $started) {
        throw "Capture failed: $name (see $log)"
    }
    Write-Output $image
}
