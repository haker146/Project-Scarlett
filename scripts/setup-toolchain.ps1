param(
    [switch]$Install
)

$ErrorActionPreference = "Continue"

Write-Host "=== Project Scarlett Toolchain Check ===" -ForegroundColor Cyan

$missing = @()

function Check-Tool($Label, $CheckBlock) {
    $res = & $CheckBlock
    if ($res) {
        Write-Host ("[OK]      {0,-28} -> {1}" -f $Label, $res) -ForegroundColor Green
        return $true
    } else {
        Write-Host ("[MISSING] {0,-28}" -f $Label) -ForegroundColor Yellow
        return $false
    }
}

$hasRustup = Check-Tool "rustup" {
    $c = Get-Command rustup -ErrorAction SilentlyContinue
    if ($c) { (& rustup --version 2>$null | Select-Object -First 1) }
    elseif (Test-Path "$env:USERPROFILE\.cargo\bin\rustup.exe") { "$env:USERPROFILE\.cargo\bin\rustup.exe" }
    else { $null }
}
if (-not $hasRustup) { $missing += "Rustlang.Rustup" }

$hasRustc = Check-Tool "rustc (target 1.98.1)" {
    $c = Get-Command rustc -ErrorAction SilentlyContinue
    if ($c) { (& rustc --version 2>$null | Select-Object -First 1) }
    elseif (Test-Path "$env:USERPROFILE\.cargo\bin\rustc.exe") { "$env:USERPROFILE\.cargo\bin\rustc.exe" }
    else { $null }
}

$hasVs = Check-Tool "VS 2022 C++ Build Tools" {
    $vswhere = "C:\Program Files (x86)\Microsoft Visual Studio\Installer\vswhere.exe"
    if (Test-Path $vswhere) {
        & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath 2>$null
    } else {
        $null
    }
}
if (-not $hasVs) { $missing += "Microsoft.VisualStudio.2022.BuildTools" }

$hasLlvm = Check-Tool "LLVM / clang-cl" {
    $c = Get-Command clang-cl -ErrorAction SilentlyContinue
    if ($c) { $c.Source }
    elseif (Test-Path "C:\Program Files\LLVM\bin\clang-cl.exe") { "C:\Program Files\LLVM\bin\clang-cl.exe" }
    else { $null }
}
if (-not $hasLlvm) { $missing += "LLVM.LLVM" }

$null = Check-Tool "Node.js / npm" {
    $c = Get-Command node -ErrorAction SilentlyContinue
    if ($c) { (& node --version 2>$null | Select-Object -First 1) } else { $null }
}

Write-Host ""
if ($missing.Count -eq 0 -and $hasRustc) {
    Write-Host "All required build tools appear to be present." -ForegroundColor Green
    Write-Host "To verify engine toolchain: cd engine; rustup show"
    exit 0
}

Write-Host "Install commands (via winget):" -ForegroundColor Cyan
if ($missing -contains "Rustlang.Rustup") {
    Write-Host "  winget install --id Rustlang.Rustup -e --accept-package-agreements --accept-source-agreements"
}
if ($missing -contains "Microsoft.VisualStudio.2022.BuildTools") {
    Write-Host "  winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override `"--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended`""
}
if ($missing -contains "LLVM.LLVM") {
    Write-Host "  winget install --id LLVM.LLVM -e --accept-package-agreements --accept-source-agreements"
}
Write-Host "  rustup toolchain install 1.98.1"
Write-Host "  rustup target add x86_64-pc-windows-msvc --toolchain 1.98.1"

if ($Install) {
    Write-Host "`nRunning winget installations..." -ForegroundColor Yellow
    if ($missing -contains "Rustlang.Rustup") {
        winget install --id Rustlang.Rustup -e --accept-package-agreements --accept-source-agreements
    }
    if ($missing -contains "Microsoft.VisualStudio.2022.BuildTools") {
        winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
    }
    if ($missing -contains "LLVM.LLVM") {
        winget install --id LLVM.LLVM -e --accept-package-agreements --accept-source-agreements
    }
    $rustupExe = "$env:USERPROFILE\.cargo\bin\rustup.exe"
    if (Test-Path $rustupExe) {
        & $rustupExe toolchain install 1.98.1
        & $rustupExe target add x86_64-pc-windows-msvc --toolchain 1.98.1
    }
}
