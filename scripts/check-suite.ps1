$ErrorActionPreference = 'Stop'
$kitRoot = Split-Path -Parent $PSScriptRoot
$ghRoot = Split-Path -Parent $kitRoot

function Run-Step($label, $cwd, $cmd) {
    Write-Host "`n=== $label ===" -ForegroundColor Cyan
    Push-Location $cwd
    try {
        Invoke-Expression $cmd
        if ($LASTEXITCODE -ne 0) { throw "Failed: $label (exit $LASTEXITCODE)" }
    } finally {
        Pop-Location
    }
}

Run-Step "keep-suite-kit: build npm packages" $kitRoot "npm run build"
Run-Step "keep-suite-kit: cargo test" $kitRoot "cargo test"

Run-Step "KeepWise: frontend build + vitest" (Join-Path $ghRoot "KeepWise\apps\keepwise-tauri") "npm run build; if (`$LASTEXITCODE -eq 0) { npm run test:frontend }"
Run-Step "KeepWise: cargo test" (Join-Path $ghRoot "KeepWise\apps\keepwise-tauri") "cargo test --manifest-path src-tauri/Cargo.toml"

Run-Step "KeepDesk: frontend build" (Join-Path $ghRoot "KeepDesk") "npm run build"
Run-Step "KeepDesk: cargo test" (Join-Path $ghRoot "KeepDesk") "cargo test --manifest-path src-tauri/Cargo.toml"

Run-Step "KeepPace: frontend build + node tests" (Join-Path $ghRoot "KeepPace") "npm run build; if (`$LASTEXITCODE -eq 0) { npm test }"
Run-Step "KeepPace: cargo test" (Join-Path $ghRoot "KeepPace") "cargo test --manifest-path src-tauri/Cargo.toml"

Run-Step "KeepFlow: frontend build" (Join-Path $ghRoot "KeepFlow") "npm run build"
Run-Step "KeepFlow: cargo test" (Join-Path $ghRoot "KeepFlow") "cargo test --manifest-path src-tauri/Cargo.toml"

Write-Host "`nALL KEEP SUITE CHECKS PASSED!" -ForegroundColor Green
