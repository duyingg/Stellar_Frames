$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'use-dependencies.ps1')
$taskRoot = Split-Path $PSScriptRoot -Parent
Push-Location $taskRoot
try {
    $taskMetadata = cargo metadata --offline --locked --format-version 1 | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) { throw 'cargo metadata failed' }
    $taskText = [System.Text.StringBuilder]::new()
    [void]$taskText.AppendLine('# 第三方依赖与许可')
    [void]$taskText.AppendLine('')
    [void]$taskText.AppendLine('从锁定的 Cargo 元数据生成。包含目标平台以外的锁定依赖；各包许可原文复制于 third-party-licenses。微软雅黑/黑体来自用户 Windows 系统，不重新分发。')
    [void]$taskText.AppendLine('')
    [void]$taskText.AppendLine('| 包 | 版本 | SPDX 许可声明 |')
    [void]$taskText.AppendLine('|---|---|---|')
    foreach ($taskPkg in ($taskMetadata.packages | Sort-Object name)) {
        if ($taskPkg.name -eq 'stellar-frames') { continue }
        [void]$taskText.AppendLine("| $($taskPkg.name) | $($taskPkg.version) | $($taskPkg.license) |")
        $taskSource = Split-Path $taskPkg.manifest_path -Parent
        $taskDest = Join-Path $taskRoot "third-party-licenses\$($taskPkg.name)-$($taskPkg.version)"
        $taskFiles = Get-ChildItem -LiteralPath $taskSource -File -Recurse | Where-Object { $_.Name -match '^(LICENSE|LICENCE|COPYING|NOTICE|OFL|UFL)([._-]|$)|-license|^Hack-Regular\.txt$' }
        foreach ($taskLicense in $taskFiles) {
            $taskRelative = [System.IO.Path]::GetRelativePath($taskSource,$taskLicense.FullName)
            $taskOutput = Join-Path $taskDest $taskRelative
            New-Item -ItemType Directory -Path (Split-Path $taskOutput -Parent) -Force | Out-Null
            Copy-Item -LiteralPath $taskLicense.FullName -Destination $taskOutput
        }
    }
    Set-Content -LiteralPath 'THIRD_PARTY.md' -Value $taskText.ToString() -Encoding utf8
} finally { Pop-Location }

