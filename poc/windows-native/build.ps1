# [TAG: WINDOWS_BUILD]
# Provenance: branch-introduced toolchain path, informed by the Agentic Brain
# result "Windows toolchain resolved with bundled rust-lld" (mem-9ed6a083cedd045f)
# and the MSVC target verification (mem-4d2f885324180c1c).
param(
    [switch]$Test,
    [switch]$Release,
    [switch]$Msvc,
    [string]$MsvcSysroot = ""
)

$ErrorActionPreference = "Stop"
$target = if ($Msvc) { "x86_64-pc-windows-msvc" } else { "x86_64-pc-windows-gnullvm" }
$rustc = (Get-Command rustc).Source
$cargo = (Get-Command cargo).Source
$sysroot = (& $rustc --print sysroot).Trim()
$targetLib = if ($Msvc -and $MsvcSysroot) {
    Join-Path $MsvcSysroot "lib/rustlib/x86_64-pc-windows-msvc/lib"
} else {
    (& $rustc --print target-libdir --target $target).Trim()
}

if (-not (Test-Path $targetLib)) {
    throw "Rust standard library for $target is missing ($targetLib). Install that target or use the default gnullvm target."
}

if ($Msvc) {
    if ($MsvcSysroot) {
        $env:RUSTFLAGS = "--sysroot $MsvcSysroot"
        $env:RUSTDOCFLAGS = "--sysroot $MsvcSysroot"
    }
    if (-not (Get-Command link.exe -ErrorAction SilentlyContinue)) {
        throw "link.exe is not on PATH. Run this from a Visual Studio Developer PowerShell or call vcvars64.bat first."
    }
} else {
    $lld = Join-Path $sysroot "lib/rustlib/x86_64-pc-windows-gnullvm/bin/rust-lld.exe"
    if (-not (Test-Path $lld)) {
        throw "Bundled rust-lld not found at $lld"
    }
    $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER = $lld
}

$arguments = if ($Test) { @("test", "--target", $target) } else { @("build", "--target", $target) }
if ($Release) { $arguments += "--release" }

Push-Location $PSScriptRoot
try {
    Write-Host "toolchain=$target"
    Write-Host "cargo $($arguments -join ' ')"
    & $cargo @arguments
    if ($LASTEXITCODE -ne 0) {
        throw "cargo failed with exit code $LASTEXITCODE"
    }
} finally {
    Pop-Location
}
