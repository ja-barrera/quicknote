param([switch]$SkipInstall)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
function Run-Step($Name, [scriptblock]$Command) {
    Write-Host "`n=== $Name ===" -ForegroundColor Cyan
    & $Command
    if ($LASTEXITCODE -ne 0) { throw "$Name failed (exit $LASTEXITCODE)" }
}
try {
    if (-not $SkipInstall) { Run-Step 'Install locked frontend dependencies' { npm.cmd ci } }
    Run-Step 'Frontend build and type checking' { npm.cmd run build }
    Run-Step 'Image queue and capture draft regression tests' { node tests/run-foundation.cjs }
    Run-Step 'Rust compilation' { cargo check --locked --manifest-path src-tauri/Cargo.toml }
    Run-Step 'Rust unit tests' { cargo test --locked --manifest-path src-tauri/Cargo.toml }
    Write-Host "`nAll required automated checks passed." -ForegroundColor Green
    Write-Host 'Optional diagnostics: cargo fmt --manifest-path src-tauri/Cargo.toml -- --check; cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets'
} finally { Pop-Location }
