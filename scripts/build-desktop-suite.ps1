$ErrorActionPreference = 'Stop'
$kitRoot = Split-Path -Parent $PSScriptRoot
$ghRoot = Split-Path -Parent $kitRoot

function Run-BuildStep($label, $cwd, $cmd) {
    Write-Host "`n========================================" -ForegroundColor Cyan
    Write-Host "  $label" -ForegroundColor Cyan
    Write-Host "========================================" -ForegroundColor Cyan
    Push-Location $cwd
    try {
        Invoke-Expression $cmd
        if ($LASTEXITCODE -ne 0) { throw "Failed: $label (exit $LASTEXITCODE)" }
    } finally {
        Pop-Location
    }
}

Run-BuildStep "0/4 Build keep-suite-kit packages" $kitRoot "npm run build"

Run-BuildStep "1/4 Build KeepWise.exe" (Join-Path $ghRoot "KeepWise\apps\keepwise-tauri") `
    "& '.\scripts\build_keepwise_portable.ps1'"

Run-BuildStep "2/4 Build KeepDesk.exe" (Join-Path $ghRoot "KeepDesk") `
    "& '.\scripts\build-app.ps1'"

Run-BuildStep "3/4 Build KeepPace.exe" (Join-Path $ghRoot "KeepPace") `
    "& '.\scripts\build-app.ps1'"

Run-BuildStep "4/4 Build KeepFlow.exe" (Join-Path $ghRoot "KeepFlow") `
    "& '.\scripts\build-app.ps1'"

Write-Host "`n=== Desktop Release Artifacts ===" -ForegroundColor Green
@(
    (Join-Path $ghRoot "KeepWise\apps\keepwise-tauri\dist-portable\KeepWise.exe"),
    (Join-Path $ghRoot "KeepDesk\KeepDesk.exe"),
    (Join-Path $ghRoot "KeepPace\KeepPace.exe"),
    (Join-Path $ghRoot "KeepFlow\KeepFlow.exe")
) | ForEach-Object {
    if (Test-Path $_) {
        $f = Get-Item $_
        [PSCustomObject]@{
            App  = $f.Name
            MB   = [Math]::Round($f.Length / 1MB, 2)
            Path = $f.FullName
        }
    }
} | Format-Table -AutoSize
