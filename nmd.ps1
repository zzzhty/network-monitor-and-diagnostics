#Requires -Version 5.1
# Source-checkout entry. The installed command is nmd.cmd beside nmd-entry.ps1.
# Default: an acceptable apps\nmd\target\{release,debug}\nmd.exe.
# No acceptable binary: Find-NmdPython and scripts\manager.py.
# Run: pwsh -NoProfile -ExecutionPolicy Bypass -File .\nmd.ps1 <command>
$ErrorActionPreference = 'Stop'
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
. (Join-Path $here 'scripts\nmd_windows.ps1')
if (Get-Variable -Name PSNativeCommandUseErrorActionPreference -Scope Global -ErrorAction SilentlyContinue) {
    $global:PSNativeCommandUseErrorActionPreference = $false
}
$binary = Find-NmdExecutable -Root $here
if ($binary) {
    # Delegation must not search PATH. A missing safe interpreter fails the
    # delegated command inside nmd.exe; native commands still run.
    $env:NMD_REQUIRE_SAFE_PYTHON = '1'
    $python = Find-NmdPython -Optional
    if ($python) {
        $env:NMD_PYTHON = $python
    } elseif (Test-Path Env:NMD_PYTHON) {
        Remove-Item Env:NMD_PYTHON
    }
    & $binary @args
    exit $LASTEXITCODE
}
if (Test-Path Env:NMD_REQUIRE_SAFE_PYTHON) { Remove-Item Env:NMD_REQUIRE_SAFE_PYTHON }
$python = Find-NmdPython
$env:NMD_PYTHON = $python
& $python (Join-Path $here 'scripts\manager.py') @args
exit $LASTEXITCODE
