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

Run-BuildStep "0/3 Build keep-suite-kit packages" $kitRoot "npm run build"

Run-BuildStep "1/3 Build KeepWise.exe" (Join-Path $ghRoot "KeepWise\apps\keepwise-tauri") `
    "& '.\scripts\build_keepwise_portable.ps1'"

Run-BuildStep "2/3 Build KeepDesk.exe" (Join-Path $ghRoot "personal-dashboard") `
    "& '.\scripts\build-app.ps1'"

Run-BuildStep "3/3 Build KeepPace.exe" (Join-Path $ghRoot "PersonalHealth") `
    "& '.\scripts\build-app.ps1'"

Write-Host "`n=== Desktop Release Artifacts ===" -ForegroundColor Green
@(
    (Join-Path $ghRoot "KeepWise\apps\keepwise-tauri\dist-portable\KeepWise.exe"),
    (Join-Path $ghRoot "personal-dashboard\KeepDesk.exe"),
    (Join-Path $ghRoot "PersonalHealth\KeepPace.exe")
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
