$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'scripts\use-dependencies.ps1')
Push-Location $PSScriptRoot
try {
    cargo test --locked
    if ($LASTEXITCODE -ne 0) { throw 'Tests failed' }
    cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { throw 'Build failed' }
    $taskMetadata = cargo metadata --no-deps --format-version 1 --locked | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) { throw 'Cargo metadata failed' }
    $taskVersion = ($taskMetadata.packages | Where-Object name -eq 'stellar-frames').version
    $taskPackage = Join-Path $PSScriptRoot "dist\StellarFrames-$taskVersion"
    New-Item -ItemType Directory -Force -Path $taskPackage | Out-Null
    $taskExecutable = Join-Path $env:CARGO_TARGET_DIR 'release\stellar-frames.exe'
    Copy-Item -LiteralPath $taskExecutable -Destination $taskPackage
    $taskExport = Start-Process -FilePath $taskExecutable -ArgumentList '--export-data' -WorkingDirectory $PSScriptRoot -WindowStyle Hidden -Wait -PassThru
    if ($taskExport.ExitCode -ne 0) { throw 'Data export failed' }
    foreach ($taskDoc in @('README.md','MODEL.md','LICENSE','THIRD_PARTY.md','TEXTURES.md','CHANGELOG.md','Start-Vulkan.cmd')) {
        Copy-Item -LiteralPath $taskDoc -Destination $taskPackage
    }
    foreach ($taskFolder in @('data','third-party-licenses','docs')) {
        Copy-Item -LiteralPath $taskFolder -Destination $taskPackage -Recurse -Force
    }
    Copy-Item -LiteralPath 'assets\branding\app.ico' -Destination (Join-Path $taskPackage 'stellar-frames.ico')
    $taskBranding = Join-Path $taskPackage 'assets\branding'
    New-Item -ItemType Directory -Force -Path $taskBranding | Out-Null
    Copy-Item -LiteralPath 'assets\branding\app.png' -Destination $taskBranding
    $taskArchive = Join-Path $PSScriptRoot "dist\StellarFrames-v$taskVersion-Windows-x64.zip"
    Compress-Archive -Path "$taskPackage\*" -DestinationPath $taskArchive -Force
    $taskHash = (Get-FileHash -LiteralPath $taskArchive -Algorithm SHA256).Hash
    Set-Content -LiteralPath (Join-Path $PSScriptRoot "dist\StellarFrames-v$taskVersion-SHA256SUMS.txt") -Value "$taskHash  $([IO.Path]::GetFileName($taskArchive))" -Encoding ASCII
    Write-Output $taskArchive
} finally { Pop-Location }
