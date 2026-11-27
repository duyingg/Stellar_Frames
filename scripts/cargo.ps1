param([Parameter(ValueFromRemainingArguments = $true)][string[]]$CargoArguments)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'use-dependencies.ps1')
& (Get-Command cargo.exe -CommandType Application).Source @CargoArguments
exit $LASTEXITCODE
