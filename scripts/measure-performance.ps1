param([ValidateSet('auto','dx12','vulkan')][string]$Backend = 'auto')
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'use-dependencies.ps1')
$taskRoot = Split-Path $PSScriptRoot -Parent
Push-Location $taskRoot
$taskPreviousBackend = $env:WGPU_BACKEND
try {
    if ($Backend -ne 'auto') { $env:WGPU_BACKEND = $Backend }
    $taskExe = Join-Path $env:CARGO_TARGET_DIR 'release\stellar-frames.exe'
    if (-not (Test-Path -LiteralPath $taskExe)) { throw 'Run .\scripts\cargo.ps1 build --release --locked first.' }
    New-Item -ItemType Directory -Force -Path reports | Out-Null
    $taskProcess = Start-Process -FilePath $taskExe -ArgumentList '--benchmark' -WorkingDirectory $taskRoot -WindowStyle Hidden -PassThru -RedirectStandardError "reports\benchmark-$Backend-stderr.log" -RedirectStandardOutput "reports\benchmark-$Backend-stdout.log"
    $taskSamples = @()
    for ($taskIndex = 0; $taskIndex -lt 40; $taskIndex++) {
        $taskCurrent = Get-Process -Id $taskProcess.Id -ErrorAction SilentlyContinue
        if ($null -eq $taskCurrent) { break }
        $taskSamples += [pscustomobject]@{
            Sample = $taskIndex
            WorkingSetMiB = [math]::Round($taskCurrent.WorkingSet64 / 1MB,3)
            PrivateMiB = [math]::Round($taskCurrent.PrivateMemorySize64 / 1MB,3)
            CPUSeconds = $taskCurrent.CPU
        }
        $taskSamples | Export-Csv -LiteralPath "reports\memory-samples-$Backend.csv" -NoTypeInformation -Encoding utf8
        Start-Sleep -Seconds 2
    }
    if (Test-Path -LiteralPath 'reports\graphics-benchmark.md') {
        Copy-Item -LiteralPath 'reports\graphics-benchmark.md' -Destination "reports\graphics-benchmark-$Backend.md" -Force
    }
} finally {
    $env:WGPU_BACKEND = $taskPreviousBackend
    Pop-Location
}
