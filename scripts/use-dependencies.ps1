# Configure this PowerShell process only; do not change user/system environment.
$earthDependencyRoot = if ($env:CHATGPT_DEPENDENCE) {
    [IO.Path]::GetFullPath($env:CHATGPT_DEPENDENCE)
} else {
    'D:\ChatGPT\dependence'
}
$env:CARGO_HOME = Join-Path $earthDependencyRoot 'cache\rust\cargo'
# Cargo fingerprints and executable outputs are project-specific.
$env:CARGO_TARGET_DIR = Join-Path $earthDependencyRoot 'cache\projects\Earth\rust-target'
